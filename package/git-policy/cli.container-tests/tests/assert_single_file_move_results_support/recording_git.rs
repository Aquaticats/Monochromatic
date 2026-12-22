//! What:
//!  An in-process Git stand-in that records every command's argument words.
//! Why:
//!  The TypeScript fixture wrote a Node-shebang stand-in and searched PATH for it,
//!  while the Rust move takes a Git backend trait,
//!  so no Node search path or executable file is needed here.

/// Import shared cell for recording calls through a shared reference.
use std::cell::RefCell;
/// Import the Git backend trait and its request record.
use git_policy_cli_container_tests::source_move_apply_git_command::{
    GitBackend,
    GitRequest,
};
/// Import the process failure record.
use git_policy_cli_container_tests::source_move_apply_process_error::ProcessFailure;

/// What:
///  `RecordingGit` records each Git argument array and answers the stand-in hash.
/// Why:
///  A move test compares every recorded commit word and stages no real repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = { calls: [] as string[][], run: (args) => { calls.push(args); return args[0] === 'rev-parse' ? HASH : ''; } };
/// ```
pub struct RecordingGit {
    /// Every argument array passed to the backend,
    /// in call order.
    calls: RefCell<Vec<Vec<String>>>,
    /// The fixed hash the stand-in answers to `rev-parse`.
    hash: String,
}

/// Record one call and answer the stand-in output.
impl GitBackend for RecordingGit {
    /// Push the request's words and answer the stand-in output.
    fn run(
        &self,
        request: &GitRequest,
    ) -> Result<String, ProcessFailure> {
        self.calls.borrow_mut().push(request.args.clone());
        if request.args.first().map(String::as_str) == Some("rev-parse") {
            return Ok(format!("{}\n", self.hash));
        }
        return Ok(String::new());
    }
}

/// Helpers on the recording stand-in.
impl RecordingGit {
    /// Build a stand-in that answers one fixed hash.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RecordingGit(hash);
    /// ```
    pub fn new(hash: String) -> Self {
        return Self {
            calls: RefCell::new(Vec::new()),
            hash,
        };
    }

    /// Every recorded argument array,
    /// copied for JSON comparison.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// standIn.calls.map((args) => [...args]);
    /// ```
    pub fn calls(&self) -> Vec<Vec<String>> {
        return self.calls.borrow().clone();
    }
}
