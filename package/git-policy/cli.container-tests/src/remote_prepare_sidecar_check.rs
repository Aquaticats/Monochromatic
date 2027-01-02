//! What:
//!  The fuzz sidecar compile lines the check action runs after its own cargo line.
//! Why:
//!  A trait or record moved in the wrapper leaves the sidecar uncompilable until the check action compiles it,
//!  and the snapshot must carry the sidecar's manifest,
//!  lock and sources.
//!  Captured from `native-rented-machine-command.ts` and `native-rented-machine-sidecar-check.unit.test.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // sidecarCheckLinesOf(), actionAfterCargoLines(action), SIDECAR_CHECK_WORDS, RENTED_SIDECAR_DIR
//! ```

/// What:
/// imports RENTED_SIDECAR_DIR,
/// SIDECAR_CHECK_WORDS.
/// Why:
/// the module keeps each helper it reads named at its boundary.
pub use git_policy_rented_try::remote_prepare_machine_constants::{
    RENTED_SIDECAR_DIR,
    SIDECAR_CHECK_WORDS,
};
/// What:
/// imports git_policy_rented_try::rented_commit_shell_quote::shell_quote.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use git_policy_rented_try::rented_commit_shell_quote::shell_quote;

/// What:
///  `RentedAction` names the four everyday actions a rented machine runs.
/// Why:
///  Only check compiles the sidecar beside the wrapper crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentedAction = 'check' | 'clippy' | 'test' | 'test-binary';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RentedAction {
    /// Check compiles the crate and the sidecar.
    Check,
    /// Clippy lints only the wrapper crate in its own container.
    Clippy,
    /// Test runs the library test target.
    Test,
    /// TestBinary runs the executable test target.
    TestBinary,
}

/// What:
///  `sidecar_check_lines_of` returns the sidecar folder change,
///  fetch and compile lines.
/// Why:
///  The check action runs these after the crate's own cargo line ends zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sidecarCheckLinesOf(): string[] { return [`cd ${shellQuote(RENTED_SIDECAR_DIR)}`, 'cargo fetch --locked', actionWordsLineOf({ words: SIDECAR_CHECK_WORDS })]; }
/// ```
pub fn sidecar_check_lines_of() -> Vec<String> {
    let mut quoted: Vec<String> = Vec::new();
    for word in SIDECAR_CHECK_WORDS {
        quoted.push(shell_quote(word));
    }
    return vec![
        format!("cd {}", shell_quote(RENTED_SIDECAR_DIR)),
        String::from("cargo fetch --locked"),
        quoted.join(" "),
    ];
}

/// What:
///  `action_after_cargo_lines_of` returns the sidecar lines for check and none for other actions.
/// Why:
///  Only the check action's script names the sidecar folder or runs its compile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterTheActionsWordsLinesOf({ action }) { return action === 'check' ? sidecarCheckLinesOf() : []; }
/// ```
pub fn action_after_cargo_lines_of(action: RentedAction) -> Vec<String> {
    if action == RentedAction::Check {
        return sidecar_check_lines_of();
    }
    return Vec::new();
}
