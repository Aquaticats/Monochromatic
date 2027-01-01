//! What:
//!  A native stand-in `git` that records the session places and search path it was given,
//!  then forwards the same arguments to the standing Git.
//! Why:
//!  the throwaway checkout fixture must prove its Git children carry no bus address,
//!  use the fixture runtime directory and find the standing Git rather than the wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // appendFileSync(log, JSON.stringify({ args, cwd, bus, runtime, searchPath }));
//! // spawnSync('git', args, { stdio: 'inherit' });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import JSON serialization for one recorded Git call.
/// What:
///     `Serialize` writes one JSON line per call;
///     its sibling `Deserialize` is not needed by this writer.
/// Why:
///     the test reads the recorded calls in call order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ args, cwd, bus, runtime, searchPath });
/// ```
use serde::Serialize;
/// Import file opening for appending one JSON line per call.
/// What:
///     `OpenOptions` opens the record file in append mode;
///     its sibling `std::fs::write` would replace the earlier calls.
/// Why:
///     one checkout makes several Git calls and every call must be recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;
/// Import the write trait for the recording file.
/// What:
///     `Write` provides `write_all` on an open file;
///     its sibling `write!` would need formatting.
/// Why:
///     the stand-in appends one already-serialized JSON line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(log, line + '\n');
/// ```
use std::io::Write;
/// Import the owned path type for the working directory.
/// What:
///     `PathBuf` owns a joined filesystem path;
///     its sibling `&Path` borrows one.
/// Why:
///     `current_dir` answers an owned path this program converts to text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.cwd();
/// ```
use std::path::PathBuf;
/// Import the process builder and exit status type.
/// What:
///     `Command` starts the standing Git and `ExitCode` returns the child's status;
///     their sibling `std::process::exit` skips destructors.
/// Why:
///     the fixture still makes its real commits through this stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    ExitCode,
};

/// The environment variable naming the record file to append to.
const RECORD_PATH_VARIABLE: &str = "GATE_SCOPE_RECORDING_GIT_LOG";
/// The environment variable holding the search path that finds the standing Git.
const STANDING_SEARCH_PATH_VARIABLE: &str = "GATE_SCOPE_RECORDING_GIT_STANDING_PATH";

/// What:
///  `RecordedCall` is the environment and argument shape one Git call left.
/// Why:
///  the test asserts no bus address reached Git and the fixture runtime directory did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordedCall = { args: string[]; cwd: string; bus: string | null; runtime: string | null; searchPath: string | null };
/// ```
#[derive(Serialize)]
struct RecordedCall {
    /// What:
    ///  `args` is the argument array after the program name.
    /// Why:
    ///  the test checks that the fixture's own Git calls really reached this stand-in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// args: process.argv.slice(2);
    /// ```
    args: Vec<String>,
    /// What:
    ///  `cwd` is the working directory text Git ran in.
    /// Why:
    ///  the fixture's calls name the disposable checkout and worktree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cwd: process.cwd();
    /// ```
    cwd: String,
    /// What:
    ///  `bus` is `DBUS_SESSION_BUS_ADDRESS` when set,
    ///  null when the variable did not reach Git.
    /// Why:
    ///  a bus address could route a commit to this session's commit service.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bus: process.env.DBUS_SESSION_BUS_ADDRESS ?? null;
    /// ```
    bus: Option<String>,
    /// What:
    ///  `runtime` is `XDG_RUNTIME_DIR` when set,
    ///  null when the variable did not reach Git.
    /// Why:
    ///  every call must carry the fixture's own runtime directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// runtime: process.env.XDG_RUNTIME_DIR ?? null;
    /// ```
    runtime: Option<String>,
    /// What:
    ///  `search_path` is `PATH` when set,
    ///  serialized as `searchPath`.
    /// Why:
    ///  the test reads which directories the fixture's Git child searched.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// searchPath: process.env.PATH ?? null;
    /// ```
    #[serde(rename = "searchPath")]
    search_path: Option<String>,
}

/// What:
///  `main` records one Git call and then runs the standing Git with the same arguments.
/// Why:
///  the throwaway checkout fixture must keep making its real commits while the test reads its environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // record the call, then spawnSync standing git and exit with its status
/// ```
fn main() -> ExitCode {
    // What: `record_path` is the file named by the test's environment variable.
    // Why:  without it the control could not read what reached this child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recordPath = process.env.GATE_SCOPE_RECORDING_GIT_LOG;
    // ```
    let record_path: String = match std::env::var(RECORD_PATH_VARIABLE) {
        Ok(text) => text,
        Err(_) => return ExitCode::from(2),
    };
    // What: `standing_search_path` finds the real Git instead of this stand-in.
    // Why:  forwarding with the fixture's own search path would call this program again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standingSearchPath = process.env.GATE_SCOPE_RECORDING_GIT_STANDING_PATH;
    // ```
    let standing_search_path: String = match std::env::var(STANDING_SEARCH_PATH_VARIABLE) {
        Ok(text) => text,
        Err(_) => return ExitCode::from(2),
    };
    // What: `cwd` is the working directory the fixture's Git call set.
    // Why:  the test records it beside the environment facts.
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
    // Why:  the same words are recorded and forwarded to the standing Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arguments = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    // What: `call` is the environment and argument record for this one call.
    // Why:  the test reads it back to assert the session places the fixture handed Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const call = { args: arguments, cwd, bus, runtime, searchPath };
    // ```
    let call: RecordedCall = RecordedCall {
        args: arguments.clone(),
        cwd: cwd.to_string_lossy().into_owned(),
        bus: std::env::var("DBUS_SESSION_BUS_ADDRESS").ok(),
        runtime: std::env::var("XDG_RUNTIME_DIR").ok(),
        search_path: std::env::var("PATH").ok(),
    };
    // What: `line` is the one-line JSON record.
    // Why:  the test splits the log by newline and parses each call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = JSON.stringify(call) + '\n';
    // ```
    let line: String = match serde_json::to_string(&call) {
        Ok(serialized) => serialized + "\n",
        Err(_) => return ExitCode::from(2),
    };
    // What: `opened` is the log file opened for appending.
    // Why:  several fixture Git calls append one record each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = fs.openSync(recordPath, 'a');
    // ```
    let opened = OpenOptions::new()
        .create(true)
        .append(true)
        .open(record_path.as_str());
    let mut file = match opened {
        Ok(found) => found,
        Err(_) => return ExitCode::from(2),
    };
    if file.write_all(line.as_bytes()).is_err() {
        return ExitCode::from(2);
    }
    // What: `forwarded` runs plain `git` with the standing search path.
    // Why:  the fixture still creates its repository and commits through the real Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const done = spawnSync('git', arguments, { stdio: 'inherit' });
    // ```
    let mut forward: Command = Command::new("git");
    forward.args(arguments.as_slice());
    forward.env("PATH", standing_search_path.as_str());
    let forwarded = forward.status();
    let status = match forwarded {
        Ok(found) => found,
        Err(_) => return ExitCode::from(2),
    };
    // What: `code` is the standing Git's exit code, or one when a signal ended it.
    // Why:  the fixture treats any nonzero Git command as a fixture failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(done.status ?? 1);
    // ```
    let ending: ExitCode = match status.code() {
        Some(code) => match u8::try_from(code) {
            Ok(fitted) => ExitCode::from(fitted),
            Err(_) => ExitCode::from(1),
        },
        None => ExitCode::from(1),
    };
    return ending;
}
