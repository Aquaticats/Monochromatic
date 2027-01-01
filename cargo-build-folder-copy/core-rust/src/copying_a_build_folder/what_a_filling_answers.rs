//! What:
//!  What the filling of one new worktree's build directory answers:
//!  whether the copy was published,
//!  how much was cloned,
//!  why it failed,
//!  and the words a person reads about a clean that stopped.
//! Why:
//!  The service and the add read these answers,
//!  and `package_repair_prewarm_job_filling.rs` holds only the steps that lead to them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Filled = 'published' | 'kept';
//! type FillFailure = { reason: string; sourceMissing: boolean };
//! ```

/// Import the lock file's name,
/// which tells a refused lock from every other reason.
use crate::copying_a_build_folder::cargo_lock_names::LOCK_FILE;
/// Import the command a person runs instead of the clean that stopped.
use crate::copying_a_build_folder::clean_arguments::manual_command;
/// Import how a tool ended.
use crate::copying_a_build_folder::tool_command_and_its_end::ToolEnd;
/// Import the native paths a workspace and a remedy name.
use std::path::Path;

/// What:
///  Why a tool ended as it did,
/// in the words a person reads.
/// Why:
///   A report names what stopped the clean,
/// and the tool's own last words name the manifest or lock it refused,
/// so a variant's name alone is not the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endReason = (end) => end.kind === 'failed' ? end.reason : end.kind === 'timedOut' ? 'it showed no sign of work for its quiet window and was stopped' : ceilingReason(Tool.cargo, end.ceiling);
/// ```
pub(super) fn end_reason(end: &ToolEnd) -> String {
    return match end {
        ToolEnd::Succeeded => String::from("it succeeded"),
        ToolEnd::Failed(reason) => reason.clone(),
        ToolEnd::TimedOut => {
            String::from("it showed no sign of work for its quiet window and was stopped")
        }
        ToolEnd::CeilingReached(ceiling) => {
            crate::copying_a_build_folder::a_tools_ceiling_reason::ceiling_reason(
                crate::copying_a_build_folder::a_tools_ceiling_reason::Tool::Cargo,
                *ceiling,
            )
        }
    };
}

/// What:
///  What a person does next when the filling's clean stopped,
/// in the words they read.
/// Why:
///   The one failure this job causes by itself is a lock Cargo would have had to change,
/// and its remedy is the lock's own command or the clean the add would have run;
/// any other reason is the tool's,
/// and the tool's own words name it.
/// A person is told where their bytes went either way,
/// so a stopped filling never leaves them guessing whether the worktree was written.
pub fn what_to_do_next(
    root: &Path,
    members: &[String],
    reason: &str,
) -> String {
    if !reason.contains(LOCK_FILE) {
        return String::from(
            "The reason above names what to fix, and the next add fills the copy.",
        );
    }
    return format!(
        "Update the lock in {} (for example `cargo update --offline --workspace` there) and the next add fills the copy, or clean the worktree's \
         own crates with `{}`, which may update the lock as your own clean would",
        root.display(),
        manual_command(root, members),
    );
}

/// What:
///  Why one workspace's filling failed,
///  and whether the failure is the source build directory being absent.
/// Why:
///  The service retries a filling whose source disappeared,
///  and decides that from the error kind found beside the source rather than from message text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FillFailure = { reason: string; sourceMissing: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FillFailure {
    /// The words the person reads.
    pub reason: String,
    /// Whether the source build directory was absent when its clone failed.
    pub source_missing: bool,
}

/// What:
///  `impl FillFailure` holds the one constructor this crate words a failure with.
/// Why:
///  Only a failed clone of an absent source build directory is a missing source,
///  so a failure worded from a reason alone is never one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const other = (reason: string): FillFailure => ({ reason, sourceMissing: false });
/// ```
impl FillFailure {
    /// A failure that is not a missing source.
    pub(super) fn other(reason: String) -> FillFailure {
        return FillFailure {
            reason,
            source_missing: false,
        };
    }
}

/// What:
///  `impl From<String> for FillFailure` turns a reason into a failure.
/// Why:
///  The steps of a filling return a reason as text,
///  and `?` then turns it into the failure the door answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failure: FillFailure = new FillFailure(reason);
/// ```
impl From<String> for FillFailure {
    /// What:
    ///  Turn the reason text into a failure that is not a missing source.
    /// Why:
    ///  `?` on a step that failed with a reason words that failure through this conversion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// from(reason: string): FillFailure { return other(reason); }
    /// ```
    fn from(reason: String) -> FillFailure {
        return FillFailure::other(reason);
    }
}

/// What a workspace's filling cloned,
/// when it cloned a source build directory.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FillingStats {
    /// The entries (directories,
    /// files and links) cloned into the staging copy.
    pub entries: u64,
    /// The bytes of the regular files cloned into the staging copy.
    pub bytes: u64,
}

/// What a workspace's filling came to.
#[derive(Debug, Eq, PartialEq)]
pub enum Filled {
    /// The copy was published under the workspace's build directory name.
    Published,
    /// The worktree already had a build directory,
    /// so nothing was published.
    Kept,
}
