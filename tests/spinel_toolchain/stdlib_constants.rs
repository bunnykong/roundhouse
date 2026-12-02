//! The native half of `emit_and_run::stdlib_constants`: the same classes and
//! constants compile with Spinel and answer what plain Ruby answers.

use super::stdlib_constants_contract as contract;

#[test]
#[ignore = "requires the Spinel toolchain, run in its CI lane"]
fn stdlib_constants_spinel_ships_execute_natively() {
    let run = contract::overlay().run_spinel(contract::ASSERTIONS);
    run.assert_passes();
    assert!(run.stdout.contains("stdlib constants spinel ships OK"), "{}", run.stdout);
}
