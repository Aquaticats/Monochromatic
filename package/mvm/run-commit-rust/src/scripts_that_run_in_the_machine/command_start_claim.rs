//! What:
//!     The exclusive one-step claim a guest command phase makes before it does anything a person would mind twice.
//! Why:
//!     Two arrived sendings run the command once and the other ends without a status the host takes as the command's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // command-start-claim.ts
//! ```

/// What:
///     Import the POSIX shell quoting rule.
/// Why:
///     The claim path and the sending token are quoted as single shell words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posixQuotedWord } from '../run-report/guest-metrics-shell.ts';
/// ```
use crate::scripts_that_run_in_the_machine::shell_words_and_guest_paths::posix_quoted_word;

/// What:
///     Import the claim statuses and token environment name.
/// Why:
///     The claim lines read the token variable and end with the not-started status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS, RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS } from './command-start-claim.ts';
/// ```
use crate::scripts_that_run_in_the_machine::fixed_guest_values::{
    RUN_COMMIT_CLAIM_TOKEN_ENV,
    RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS,
};

/// What:
///     The shell lines that claim one run's command phase start in one exclusive create.
/// Why:
///     The losing sending ends at the not-started status so the host saves nothing for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandStartClaimLines({ claimPath }): readonly string[] {
///   const path = posixQuotedWord(claimPath);
///   return [
///     `mvm_run_commit_claim_file=${path}`,
///     'mvm_run_commit_claim_token="${MVM_RUN_COMMIT_CLAIM_TOKEN:-claimed}"',
///     `if ( set -C; printf '%s\\n' "$mvm_run_commit_claim_token" > "$mvm_run_commit_claim_file" ) 2>/dev/null; then`,
///     '  :',
///     'else',
///     '  if [ -e "$mvm_run_commit_claim_file" ]; then',
///     `    exit ${RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS}`,
///     '  fi',
///     '  exit 1',
///     'fi',
///   ];
/// }
/// ```
pub(crate) fn command_start_claim_lines(claim_path: &str) -> Vec<String> {
    let path: String = posix_quoted_word(claim_path);
    return vec![
        format!("mvm_run_commit_claim_file={path}"),
        String::from(r#"mvm_run_commit_claim_token="${MVM_RUN_COMMIT_CLAIM_TOKEN:-claimed}""#),
        String::from(
            r#"if ( set -C; printf '%s\n' "$mvm_run_commit_claim_token" > "$mvm_run_commit_claim_file" ) 2>/dev/null; then"#,
        ),
        String::from("  :"),
        String::from("else"),
        String::from("  if [ -e \"$mvm_run_commit_claim_file\" ]; then"),
        format!("    exit {RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS}"),
        String::from("  fi"),
        String::from("  exit 1"),
        String::from("fi"),
    ];
}

/// What:
///     The lines that give one sending its claim token before the phase script.
/// Why:
///     The host sets this variable so the exclusive create records which connection won.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandPhaseWithClaimToken({ script, token }): string {
///   return `export ${RUN_COMMIT_CLAIM_TOKEN_ENV}=${posixQuotedWord(token)}\n${script}`;
/// }
/// ```
pub fn command_phase_with_claim_token(
    script: &str,
    token: &str,
) -> String {
    return format!(
        "export {}={}\n{}",
        RUN_COMMIT_CLAIM_TOKEN_ENV,
        posix_quoted_word(token),
        script
    );
}
