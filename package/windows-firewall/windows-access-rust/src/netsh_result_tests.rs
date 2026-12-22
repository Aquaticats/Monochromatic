//! Controls for deciding a netsh delete run from its exit code and not its language.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// A successful netsh run whose sentence is in German is accepted.
#[test]
fn german_success_sentence_is_accepted() {
    let result: Result<(), AccessError> =
        netsh_delete_result(true, Some(0), "3 Regel(n) gelöscht.\r\n", "");
    assert_eq!(result, Ok(()));
}

/// A successful netsh run whose sentence is in English is accepted the same way.
#[test]
fn english_success_sentence_is_accepted() {
    let result: Result<(), AccessError> =
        netsh_delete_result(true, Some(0), "Deleted 2 rule(s).\r\n", "");
    assert_eq!(result, Ok(()));
}

/// A failed netsh run keeps its exit code and its printed sentence.
#[test]
fn failed_run_returns_code_and_output() {
    let result: Result<(), AccessError> = netsh_delete_result(
        false,
        Some(1),
        "Es wurden keine Regeln mit den angegebenen Kriterien gefunden.\r\n",
        "",
    );
    let error: AccessError = match result {
        Ok(()) => panic!("a non-zero exit code must fail"),
        Err(error) => error,
    };
    assert_eq!(error.operation(), "netsh advfirewall firewall delete rule");
    assert_eq!(error.code(), Some(1));
    assert!(error.message().contains("keine Regeln"));
}
