//! What:
//!  A native Cargo stand-in for the branch rented-task test.
//!  It records the working directory,
//!  arguments and resolved backend variable it was given,
//!  and ends zero without running Cargo.
//! Why:
//!  the branch's `rented_task` test proves the Cargo child receives the script action,
//!  backend words,
//!  machine name and `MVM_BACKEND` without starting a real rented-machine program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // writeFileSync(recordPath, JSON.stringify({ cwd, args, MVM_BACKEND }));
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import JSON serialization for the recorded invocation.
/// What:
///     `Serialize` writes the invocation record as one JSON object;
///     its sibling `Deserialize` is not needed by this writer.
/// Why:
///     the test reads the record back by field name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ cwd, args, MVM_BACKEND });
/// ```
use serde::Serialize;
/// Import file writing for the one record this stand-in leaves.
/// What:
///     `std::fs::write` writes the whole record text;
///     its sibling `OpenOptions` would be needed only for appending several calls.
/// Why:
///     each branch rented-task test makes one child call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the owned path type for the working directory.
/// What:
///     `PathBuf` owns a joined filesystem path;
///     its sibling `&Path` borrows one.
/// Why:
///     `current_dir` answers an owned path this program then converts to text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.cwd();
/// ```
use std::path::PathBuf;
/// Import the typed process exit status.
/// What:
///     `ExitCode` is a normal process exit status;
///     its sibling `std::process::exit` skips destructors.
/// Why:
///     the stand-in ends zero when the record is written and nonzero when it is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(0);
/// ```
use std::process::ExitCode;

/// The environment variable naming the record file to write.
const RECORD_PATH_VARIABLE: &str = "REMOTE_BRANCH_CARGO_STAND_IN_RECORD";

/// What:
///  `RecordedInvocation` is the invocation shape the test compares.
/// Why:
///  it holds the directory,
///  argument array and backend variable this child received.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedInvocation = { cwd: string; args: string[]; MVM_BACKEND?: string };
/// ```
#[derive(Serialize)]
struct RecordedInvocation {
    /// What:
    ///  `cwd` is the working directory text the child was given.
    /// Why:
    ///  the branch rented task must run inside its worktree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cwd: process.cwd();
    /// ```
    cwd: String,
    /// What:
    ///  `args` is the argument array after the program name.
    /// Why:
    ///  the test checks the action and words after Cargo's separator.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// args: process.argv.slice(2);
    /// ```
    args: Vec<String>,
    /// What:
    ///  `mvm_backend` is `MVM_BACKEND` when set,
    ///  serialized under its exact variable name.
    /// Why:
    ///  the test proves the resolved backend reaches the child.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// MVM_BACKEND: process.env.MVM_BACKEND;
    /// ```
    #[serde(rename = "MVM_BACKEND")]
    mvm_backend: Option<String>,
}

/// What:
///  `main` records one invocation and ends zero.
/// Why:
///  the branch command seam starts this helper in place of Cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // record the arguments and environment, then exit 0
/// ```
fn main() -> ExitCode {
    // What: `record_path` is the file named by the test's environment variable.
    // Why:  an absent variable means no fixture asked this helper to record anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordPath = process.env.REMOTE_BRANCH_CARGO_STAND_IN_RECORD;
    // ```
    let record_path: String = match std::env::var(RECORD_PATH_VARIABLE) {
        Ok(text) => text,
        Err(_) => return ExitCode::from(2),
    };
    // What: `cwd` is the working directory the seam set on the child.
    // Why:  the test asserts it is the branch worktree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cwd = process.cwd();
    // ```
    let cwd: PathBuf = match std::env::current_dir() {
        Ok(found) => found,
        Err(_) => return ExitCode::from(2),
    };
    // What: `arguments` are the words after this program's path.
    // Why:  Cargo's own words and the rented-machine words both appear here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    // What: `invocation` is the record the test compares.
    // Why:  it holds the directory, arguments and backend variable this child got.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const invocation = { cwd, args: arguments, MVM_BACKEND: process.env.MVM_BACKEND };
    // ```
    let invocation: RecordedInvocation = RecordedInvocation {
        cwd: cwd.to_string_lossy().into_owned(),
        args: arguments,
        mvm_backend: std::env::var("MVM_BACKEND").ok(),
    };
    // What: `text` is the compact JSON record.
    // Why:  the test parses it back with `serde_json`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = JSON.stringify(invocation);
    // ```
    let text: String = match serde_json::to_string(&invocation) {
        Ok(serialized) => serialized,
        Err(_) => return ExitCode::from(2),
    };
    if fs::write(record_path.as_str(), text.as_bytes()).is_err() {
        return ExitCode::from(2);
    }
    return ExitCode::SUCCESS;
}
