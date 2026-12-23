//! Controls for deciding a netsh delete run from its exit code and not its language.

/// What:
///     `use super::*;` pulls every name of `netsh_result.rs` into this test module,
///     including the function `netsh_delete_result` and the type `AccessError` and any private helper.
/// Why:
///     The controls below hand finished netsh runs to the result function and read the error it builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as netshResult from './netsh_result.ts';
/// ```
use super::*;

/// A successful netsh run whose sentence is in German is accepted.
#[test]
fn german_success_sentence_is_accepted() {
    // What:     `Result<(), AccessError>` is either success (`Ok` holding the empty unit value `()`) or a failure (`Err`);
    //           `Some(0)` wraps the exit code in the `Option` the function takes.
    // Why:      The German sentence says rules were deleted, but only the exit code decides here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = netshDeleteResult(true, 0, '3 Regel(n) gelöscht.\r\n', '');
    // assert.deepEqual(result, undefined);
    // ```
    let result: Result<(), AccessError> =
        netsh_delete_result(true, Some(0), "3 Regel(n) gelöscht.\r\n", "");
    // `Ok(())` is the success value wrapping the empty unit value `()`, compared here against the call's result.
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
    // What:     `match result { ... }` picks the variant: `Ok(())` panics,
    //           `Err(error) => error` binds and yields the inner error value.
    // Why:      Only the failure branch is expected here;
    //           a success would make the rest of the test meaningless.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result.ok) throw new Error('a non-zero exit code must fail');
    // const error = result.error;
    // ```
    let error: AccessError = match result {
        Ok(()) => panic!("a non-zero exit code must fail"),
        Err(error) => error,
    };
    assert_eq!(error.operation(), "netsh advfirewall firewall delete rule");
    // `Some(1)` wraps the captured exit code for comparison with the `Option<i32>` accessor.
    assert_eq!(error.code(), Some(1));
    // `.contains(...)` checks the error message holds the German sentence fragment.
    assert!(error.message().contains("keine Regeln"));
}
