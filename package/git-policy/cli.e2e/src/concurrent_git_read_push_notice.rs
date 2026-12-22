//! What:
//!  Show the service's push failure notices to the harness's own wrapped command.
//! Why:
//!  The service pushes after the commit returned and leaves a notice for the next wrapped command,
//!  so observation runs `status --short` only when a notice exists.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { showPushNotices } from './push-notice-fixture.ts';
//! ```

/// Import the settled process outcome returned by the supplied wrapper command runner.
/// What:
///     `ProcessOutcome` is the shared ledger process result record.
/// Why:
///     The wrapper callback returns the same outcome type the concurrent ledger stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ProcessOutcome } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;

/// Import the future trait for the callback boundary.
/// What:
///     `Future` is the awaitable result of running one wrapped command.
/// Why:
///     The wrapper runner is supplied by the caller and runs independently of this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Promise<ProcessOutcome>
/// ```
use std::future::Future;

/// Import the production notice directory path.
/// What:
///     `notice_directory` returns the directory under a Git directory that holds push failure notices.
/// Why:
///     Using the production path keeps the harness notice lookup aligned with the wrapper's writers and readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTICE_SEGMENTS = ['monochromatic-git-policy-cli', 'notices'];
/// ```
use git_policy_cli::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory;

/// Import standard filesystem,
/// input-output error and path types.
/// What:
///     `fs::read_dir` lists notice entries,
///     `io::ErrorKind` names absent and refused listings,
///     and `Path` borrows the Git directory.
/// Why:
///     The module reads only the notice directory beneath the supplied Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readdir } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::{
    fs,
    io,
    path::Path,
};

/// What:
///  The wrapped command boundary `showPushNotices` calls when notices exist.
/// Why:
///  Another module owns the wrapper process and ledger,
///  so the caller supplies this typed callback instead of a concurrent sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runWrapper({ ...actors, label: 'show push notices', args: ['status', '--short'], mustSucceed: true })
/// ```
pub trait RunningWrapperCommand {
    /// What:
    ///  Run one wrapped command with its label,
    ///  arguments and required-success flag.
    /// Why:
    ///  The harness records the command under the same label and mustSucceed field as the TypeScript.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(label, args, mustSucceed): Promise<ProcessOutcome>
    /// ```
    fn run<'a>(
        &'a self,
        label: &'a str,
        args: &'a [String],
        must_succeed: bool,
    ) -> impl Future<Output = Result<ProcessOutcome, String>> + Send + 'a;
}

/// What:
///  Read the notice directory and run `status --short` when at least one notice entry exists.
/// Why:
///  A repository whose pushes all worked runs nothing extra,
///  while a refused push's notice reaches the person on the next wrapped command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// showPushNotices({ repository, ledger }): Promise<void>
/// ```
pub async fn show_push_notices<W>(
    git_dir: &Path,
    wrapper: &W,
) -> Result<(), String>
where
    W: RunningWrapperCommand + ?Sized,
{
    let directory = notice_directory(git_dir);
    let listing = match fs::read_dir(directory.as_path()) {
        Ok(found) => found,
        Err(error) => {
            if error.kind() == io::ErrorKind::NotFound {
                return Ok(());
            }
            return Err(notice_read_error(directory.as_path(), &error));
        }
    };
    let mut count: usize = 0;
    for entry in listing {
        match entry {
            Ok(_found) => count += 1,
            Err(error) => {
                if error.kind() == io::ErrorKind::NotFound {
                    return Ok(());
                }
                return Err(notice_read_error(directory.as_path(), &error));
            }
        }
    }
    if count == 0 {
        return Ok(());
    }
    let args: Vec<String> = vec![String::from("status"), String::from("--short")];
    let _outcome: ProcessOutcome = wrapper
        .run("show push notices", args.as_slice(), true)
        .await?;
    return Ok(());
}

/// What:
///  Format a notice directory read failure as Node's `readdir` error text.
/// Why:
///  The captured rejection pins the ENOTDIR message with the notice directory path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message // "ENOTDIR: not a directory, scandir '<path>'"
/// ```
fn notice_read_error(
    directory: &Path,
    error: &io::Error,
) -> String {
    let path: String = directory.to_string_lossy().into_owned();
    if error.kind() == io::ErrorKind::NotADirectory {
        return format!("ENOTDIR: not a directory, scandir '{path}'");
    }
    if error.kind() == io::ErrorKind::PermissionDenied {
        return format!("EACCES: permission denied, scandir '{path}'");
    }
    return format!("{error}: scandir '{path}'");
}

/// What:
///  Captured-fixture controls for showing push failure notices.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_git_read_push_notice_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_git_read_push_notice_tests.rs"]
mod tests;
