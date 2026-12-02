//! Standard-library names spinel answers as CRuby does, used as values the way
//! an app uses them: a `Net::HTTP` response class in `when` and `is_a?`, an
//! integer flag passed on to a call, a pattern passed to `match?`. Only the
//! spinel target admits them (`App::spinel_stdlib`); every other target refuses
//! them as before. Shared by the emission checks and the native lane; the
//! expected values are what plain Ruby answers (`emit_and_run::stdlib_constants`
//! runs them on CRuby as well).

pub const SOURCE: &str = r#"require "net/http"
require "socket"
require "uri"

class StdlibConstantsProbe
  def self.reason(response)
    case response
    when Net::HTTPUnauthorized then :unauthorized
    when Net::HTTPForbidden then :forbidden
    when Net::HTTPNotFound then :not_found
    else :unavailable
    end
  end

  def self.state(response)
    return "missing" if response.is_a?(Net::HTTPNotFound)
    return "conflict" if response.is_a?(Net::HTTPConflict)
    return "denied" if response.is_a?(Net::HTTPUnauthorized) || response.is_a?(Net::HTTPForbidden)
    return "gone #{response.code}" if response.is_a?(Net::HTTPGone)
    return "failed" unless response.is_a?(Net::HTTPCreated) || response.is_a?(Net::HTTPSuccess)
    "ok"
  end

  def self.client_error?(response)
    response.is_a?(Net::HTTPClientError)
  end

  def self.reap(pid)
    waited = Process.waitpid2(pid, Process::WNOHANG)
    waited ? waited.last.exitstatus : -1
  end

  def self.shut(socket)
    socket.shutdown(Socket::SHUT_RDWR)
  end

  def self.email?(email)
    email.match?(URI::MailTo::EMAIL_REGEXP)
  end
end

class StdlibSpellingsProbe
  GONE = ::Net::HTTPGone

  def self.gone?(response)
    response.is_a?(GONE)
  end

  def self.missing?(response)
    case response
    when ::Net::HTTPNotFound then true
    else false
    end
  end

  def self.values
    [::Process::WNOHANG, ::Socket::SHUT_RDWR]
  end

  def self.email?(text)
    ::URI::MailTo::EMAIL_REGEXP.match?(text)
  end
end
"#;

/// The same response classes in a model, where every call is typed: a response
/// narrowed by `when` keeps `Net::HTTPResponse`'s readers.
pub const MODEL: &str = r#"class Item < ApplicationRecord
  def self.reason(response)
    case response
    when Net::HTTPNotFound then "missing #{response.code}"
    when Net::HTTPClientError then "client #{response.message}"
    else "other"
    end
  end
end
"#;

/// Everything above, asserted with the values CRuby answers.
pub const ASSERTIONS: &str = r#"
require "socket"
probe = StdlibConstantsProbe
ok = Net::HTTPOK.new("1.1", "200", "OK")
created = Net::HTTPCreated.new("1.1", "201", "Created")
unauthorized = Net::HTTPUnauthorized.new("1.1", "401", "Unauthorized")
forbidden = Net::HTTPForbidden.new("1.1", "403", "Forbidden")
not_found = Net::HTTPNotFound.new("1.1", "404", "Not Found")
conflict = Net::HTTPConflict.new("1.1", "409", "Conflict")
gone = Net::HTTPGone.new("1.1", "410", "Gone")
found = Net::HTTPFound.new("1.1", "302", "Found")
reasons = [probe.reason(unauthorized), probe.reason(forbidden), probe.reason(not_found), probe.reason(gone), probe.reason(ok)]
raise "reasons #{reasons.inspect}" unless reasons == [:unauthorized, :forbidden, :not_found, :unavailable, :unavailable]
states = [probe.state(ok), probe.state(created), probe.state(unauthorized), probe.state(forbidden),
          probe.state(not_found), probe.state(conflict), probe.state(gone), probe.state(found)]
raise "states #{states.inspect}" unless states == ["ok", "ok", "denied", "denied", "missing", "conflict", "gone 410", "failed"]
families = [probe.client_error?(gone), probe.client_error?(conflict), probe.client_error?(created), probe.client_error?(found)]
raise "families #{families.inspect}" unless families == [true, true, false, false]
pid = Process.spawn("sleep", "60")
begin
  raise "running child reaped" unless probe.reap(pid) == -1
ensure
  Process.kill("TERM", pid)
  Process.wait(pid)
end
server = TCPServer.new("127.0.0.1", 0)
client = TCPSocket.new("127.0.0.1", server.local_address.ip_port)
raise "shutdown" unless probe.shut(client) == 0
client.close
server.close
raise "email" unless [probe.email?("ann@example.com"), probe.email?("ann@"), probe.email?("a b@example.com")] == [true, false, false]
spell = StdlibSpellingsProbe
raise "alias" unless spell.gone?(gone) && !spell.gone?(not_found)
raise "rooted when" unless spell.missing?(not_found) && !spell.missing?(gone)
raise "values #{spell.values.inspect}" unless spell.values == [1, 2]
raise "rooted email" unless spell.email?("ann@example.com") && !spell.email?("nope")
reasons = [Item.reason(not_found), Item.reason(gone), Item.reason(ok)]
raise "model reasons #{reasons.inspect}" unless reasons == ["missing 404", "client Gone", "other"]
puts "stdlib constants spinel ships OK"
"#;

pub fn overlay() -> super::emit_and_run::Overlay {
    super::emit_and_run::empty_app()
        .write("db/schema.rb", "ActiveRecord::Schema.define do\n  create_table :items do |t|\n    t.string :name\n  end\nend\n")
        .write("app/controllers/application_controller.rb", "class ApplicationController < ActionController::Base\nend\n")
        .write("config/routes.rb", "Rails.application.routes.draw do\nend\n")
        .write("app/services/stdlib_constants_probe.rb", SOURCE)
        .write("app/models/application_record.rb", "class ApplicationRecord < ActiveRecord::Base\n  primary_abstract_class\nend\n")
        .write("app/models/item.rb", MODEL)
}
