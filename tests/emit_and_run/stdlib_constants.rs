//! Net::HTTP's client-error responses, `Process::WNOHANG`, `Socket::SHUT_RDWR`
//! and `URI::MailTo::EMAIL_REGEXP` resolve on the spinel target, used as values;
//! every other target, and every name whose use is a call, answers exactly as
//! before. The native half is `spinel_toolchain::stdlib_constants`.

use super::stdlib_constants_contract as contract;
use roundhouse::project::BuildTarget::{self, *};

#[test]
fn stdlib_constants_spinel_ships_emit_clean_on_spinel() {
    let (_tree, errors) = contract::overlay().emit(Spinel);
    assert!(errors.is_empty(), "{errors:#?}");
}

/// The expected values are CRuby's own: the probe and its checks as one plain program
/// (the model's class method under a plain base class; it reads no record).
#[test]
fn stdlib_constants_spinel_ships_match_cruby() {
    let program = format!("# encoding: utf-8\n{}\nclass ApplicationRecord\nend\n{}\n{}", contract::SOURCE, contract::MODEL, contract::ASSERTIONS);
    let output = super::emit_and_run::ruby()
        .args(["-e", &program])
        .output()
        .expect("run CRuby");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("stdlib constants spinel ships OK"));
}

/// An app whose only model returns `body` from a class method.
fn item(body: &str) -> super::emit_and_run::Overlay {
    super::emit_and_run::empty_app()
        .write("db/schema.rb", "ActiveRecord::Schema.define do\n  create_table :items do |t|\n    t.string :name\n  end\nend\n")
        .write("app/controllers/application_controller.rb", "class ApplicationController < ActionController::Base\nend\n")
        .write("config/routes.rb", "Rails.application.routes.draw do\nend\n")
        .write("app/models/application_record.rb", "class ApplicationRecord < ActiveRecord::Base\n  primary_abstract_class\nend\n")
        .write("app/models/item.rb", &format!("class Item < ApplicationRecord\n{body}\nend\n"))
}

/// Each error's message, without its span.
fn messages(target: BuildTarget, body: &str) -> Vec<String> {
    let (_tree, errors) = item(body).emit(target);
    errors.iter().map(|e| e.split_once("}: ").map_or(e.as_str(), |(_, message)| message).to_string()).collect()
}

/// Every other target, the ruby one Futamura lowers through included, refuses each name as main does (main's
/// messages, exactly); a review found Python emitting `Process.WNOHANG` as an undefined name.
#[test]
fn other_targets_answer_exactly_as_main_does() {
    for target in [Ruby, Jruby, Python, Typescript] {
        for (value, main) in [
            ("Process::WNOHANG", "constant not supported (all targets): Process::WNOHANG"),
            ("Socket::SHUT_RDWR", "constant not supported (all targets): Socket::SHUT_RDWR"),
            ("URI::MailTo::EMAIL_REGEXP", "constant not supported (all targets): URI::MailTo::EMAIL_REGEXP"),
            ("Net::HTTPNotFound", "constant not supported (all targets): Net::HTTPNotFound"),
        ] {
            assert_eq!(messages(target, &format!("  def self.value = {value}")), [main], "{target:?}: {value}");
        }
    }
}

/// A name whose use is a call keeps main's refusal on spinel too: spinel answers the call differently from CRuby
/// (a socket read, the URI decoder, an ASCII conversion, a glob with `base:`).
#[test]
fn calls_keep_main_s_refusal_on_spinel() {
    for (value, main) in [
        ("TCPServer.new(\"127.0.0.1\", 0)", "constant not supported (all targets): TCPServer"),
        ("UDPSocket.new", "constant not supported (all targets): UDPSocket"),
        ("URI.decode_www_form_component(\"a+b\")", "no known method `decode_www_form_component` on URI"),
        ("\"abc\".encode(Encoding::ASCII)", "constant not supported (all targets): Encoding::ASCII"),
        ("File::FNM_DOTMATCH", "constant not supported (all targets): File::FNM_DOTMATCH"),
    ] {
        assert_eq!(messages(Spinel, &format!("  def self.value = {value}")), [main], "{value}");
    }
}

/// Ruby looks a written name up in the reading class first: an app's own `Item::Process` has no `WNOHANG`, so Ruby
/// raises NameError and the spinel target refuses as main does; a rooted name still reads the global module.
#[test]
fn a_namespace_of_the_app_keeps_its_own_name() {
    assert_eq!(
        messages(Spinel, "  module Process\n  end\n\n  def self.value = Process::WNOHANG"),
        ["constant not supported (all targets): Process::WNOHANG"]
    );
    assert!(messages(Spinel, "  module Process\n  end\n\n  def self.value = ::Process::WNOHANG").is_empty());
}
