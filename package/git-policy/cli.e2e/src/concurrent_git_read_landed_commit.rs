//! What:
//!  Read of the commit an attempt landed,
//!  found by the bracketed token its message carries.
//! Why:
//!  Editor and kill scenarios ask real Git which local-branch commit holds a token,
//!  and the lookup keeps the TypeScript flags,
//!  fixed-string matching and JavaScript trimming.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { landedCommit } from './landed-commit-fixture.ts';
//! ```

/// Import the finished attempt record whose token is searched.
/// What:
///     `AttemptRecord` owns the `token` field this lookup brackets.
/// Why:
///     Reusing the ledger model keeps attempt data one type across the harness.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;

/// Import the Git read target and checked command helper.
/// What:
///     `GitReadTarget` names the worktree and real Git,
///     and `checked_stdout` runs a command that must exit zero.
/// Why:
///     The token lookup runs real Git by absolute path with the scenario environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './repository-fixture.ts';
/// ```
use crate::concurrent_git_read_target::{
    GitReadTarget,
    RunningRealGit,
    checked_stdout,
};

/// Import the shared JavaScript whitespace trimmer.
/// What:
///     `trim_javascript` removes the same leading and trailing whitespace that `String.prototype.trim` removes.
/// Why:
///     Git's log output ends in a newline and the TypeScript returns the trimmed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim()
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;

/// What:
///  Find the local-branch commits whose message carries an attempt's token.
/// Why:
///  A killed or landed commit is identified by the token written into its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landedCommit({ context, attempt }): Promise<string>
/// ```
pub async fn landed_commit<R>(
    runner: &R,
    target: &GitReadTarget,
    attempt: &AttemptRecord,
) -> Result<String, String>
where
    R: RunningRealGit + ?Sized,
{
    let args: Vec<String> = vec![
        String::from("log"),
        String::from("--branches"),
        String::from("--format=%H"),
        String::from("--fixed-strings"),
        format!("--grep=[{}]", attempt.token),
    ];
    let text: String =
        checked_stdout(runner, target, args.as_slice(), target.worktree.as_path()).await?;
    return Ok(String::from(trim_javascript(text.as_str())));
}
