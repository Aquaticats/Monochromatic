//! The command tests and full source moves use the same native Git stand-in.
//! The disposable directory holds only the program under test and its recorded calls.

/// Import deserialization for one recorded stand-in call line.
use serde::Deserialize;
/// Import filesystem operations for the tool folder.
use std::fs;
/// Import owner execute permission for the copied `git` stand-in.
use std::os::unix::fs::PermissionsExt;
/// Import owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  One recorded stand-in Git call parsed from the fixture log.
///  Its sibling a bare vector would not carry the `args` field name the log writes.
/// Why:
///  The test compares each recorded argument array with the captured expected arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedCall = { readonly args: readonly string[] };
/// ```
#[derive(Debug, Deserialize)]
struct RecordedGitCall {
    /// The argument words the move passed to the stand-in Git program.
    args: Vec<String>,
}

/// What:
///  Copy the native stand-in program into a disposable tools directory as `git`.
///  Its sibling invoking it under its own name would not be found by `PATH` as Git.
/// Why:
///  The move starts the plain word `git`,
///  so the stand-in must answer that program name first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyFileSync(env.CARGO_BIN_EXE_apply_source_move_git_stand_in, join(tools, 'git'));
/// chmodSync(join(tools, 'git'), 0o755);
/// ```
pub fn install_stand_in_git(tools: &Path) {
    // What: The destination path named `git` inside the tools folder.
    // Why: Program search by the move finds this name before any real Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = join(tools, 'git');
    // ```
    let target: PathBuf = tools.join("git");
    fs::copy(
        env!("CARGO_BIN_EXE_apply_source_move_git_stand_in"),
        target.as_path(),
    )
    .expect("stand-in git binary is copied");
    fs::set_permissions(target.as_path(), fs::Permissions::from_mode(0o755))
        .expect("stand-in git mode is set");
}

/// What:
///  Read the JSON lines file the stand-in Git wrote.
///  Its sibling returning an error on an absent log would fail cases with no Git call.
/// Why:
///  Every case compares the exact Git call arrays,
///  and a rejected parser case makes no Git call at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = existsSync(log) ? readFileSync(log, 'utf8').split('\n').filter(Boolean).map(JSON.parse).map((entry) => entry.args) : [];
/// ```
pub fn read_git_calls(log_path: &Path) -> Vec<Vec<String>> {
    if !log_path.exists() {
        return Vec::new();
    }
    // What: The log file's whole text.
    // Why: Each non-empty line is one recorded call object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = readFileSync(logPath, 'utf8');
    // ```
    let text: String = fs::read_to_string(log_path).expect("stand-in git log is readable");
    // What: Every argument array the stand-in recorded in order.
    // Why: The test compares this list with the captured expected calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const calls: string[][] = [];
    // ```
    let mut calls: Vec<Vec<String>> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        // What: One recorded call parsed from its JSON line.
        // Why: Its `args` array is the command boundary the move crossed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const call = JSON.parse(line);
        // ```
        let call: RecordedGitCall =
            serde_json::from_str(line).expect("stand-in git log line is valid JSON");
        calls.push(call.args);
    }
    return calls;
}
