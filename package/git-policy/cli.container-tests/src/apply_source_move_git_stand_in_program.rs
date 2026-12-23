//! What:
//!  The native stand-in Git program the apply-source-move command tests put first on `PATH`.
//! Why:
//!  A fixture must exercise the real Git command boundary without running real Git or touching a user's checkout,
//!  so this program records every argument array and answers the fixed fixture responses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A fixture Node program named `git` on PATH writes git.jsonl and answers rev-parse, status and ls-tree.
//! ```

/// Import formatting for writing one recorded call line.
use std::fmt::Write as _;
/// Import the write trait for appending one call line to its file.
use std::io::Write as _;
/// Import filesystem types for opening the call log.
use std::fs::OpenOptions;
/// Import path types for the call log and repository root check.
use std::path::{
    Path,
    PathBuf,
};
/// Import process exit status for the stand-in answer.
use std::process::ExitCode;
/// Import serialization for one recorded call line.
use serde::Serialize;

/// What:
///  The fixed forty-character lowercase hexadecimal hash the stand-in answers for `rev-parse HEAD`.
///  Its sibling a real Git object name would depend on repository state the fixture never creates.
/// Why:
///  Every captured case and the Rust replay must name one deterministic commit hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STAND_IN_HASH = '0123456789abcdef0123456789abcdef01234567';
/// ```
pub const STAND_IN_COMMIT_HASH: &str = "0123456789abcdef0123456789abcdef01234567";

/// What:
///  One recorded stand-in Git call with its argument words.
///  Its sibling a bare vector would not serialize with the `args` field name the fixtures record.
/// Why:
///  The call log is a JSON lines file whose lines each hold `{"args":[...]}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GitCall = { readonly args: readonly string[] };
/// ```
#[derive(Debug, Serialize)]
struct LoggedGitCall {
    /// The argument words the command received after the program name.
    args: Vec<String>,
}

/// What:
///  Append one recorded call line to the log named by `FIXTURE_GIT_LOG`,
///  when that variable is set.
///  Its sibling returning the text would duplicate the file-open work at every call site.
/// Why:
///  Every test case compares the exact Git command arrays the move passed to the stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env.FIXTURE_GIT_LOG) fs.appendFileSync(log, JSON.stringify({ args }) + '\n');
/// ```
fn record_call(args: &[String]) -> Result<(), String> {
    // What: The configured log path, when the fixture asks for recording.
    // Why: A test that does not set the variable needs no log file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const log = process.env.FIXTURE_GIT_LOG;
    // ```
    let log_path = match std::env::var_os("FIXTURE_GIT_LOG") {
        Some(found) => found,
        None => return Ok(()),
    };
    // What: The JSON line a recording call appends.
    // Why: The fixture reader parses each line as one object with an `args` array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = JSON.stringify({ args });
    // ```
    let line: String = serde_json::to_string(&LoggedGitCall {
        args: args.to_vec(),
    })
    .map_err(|error| return error.to_string())?;
    // What: The log file opened for appending.
    // Why: A run makes several Git calls in order and each appends one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = fs.openSync(log, 'a');
    // ```
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(Path::new(log_path.as_os_str()))
        .map_err(|error| return error.to_string())?;
    // What: The call line written with its newline.
    // Why: The fixture reads records one line at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.writeSync(file, line + '\n');
    // ```
    let mut block: String = String::new();
    writeln!(block, "{line}").map_err(|error| return error.to_string())?;
    return file
        .write_all(block.as_bytes())
        .map_err(|error| return error.to_string());
}

/// What:
///  The stand-in's whole answer:
///  record the call,
///  then reply to the Git words the move uses.
///  Its sibling a library function returning records would leave the binary exit status unowned.
/// Why:
///  Production code keeps a process `main` thin and tests share this typed behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv handling of the stand-in git Node program
/// ```
pub fn run_git_stand_in() -> ExitCode {
    // What: Every argument word after the stand-in's own program name.
    // Why: Git's first word chooses the query and the rest are pathspecs and options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(error) = record_call(args.as_slice()) {
        eprintln!("apply-source-move-git-stand-in: {error}");
        return ExitCode::from(1);
    }
    // What: Whether the fixture asks this stand-in to refuse calls made below the repository root.
    // Why: One captured case runs the command below the repository root and proves the guard runs Git at the root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env.FIXTURE_GIT_ONLY_AT_ROOT && process.cwd() !== process.env.FIXTURE_REPOSITORY_ROOT) { ... }
    // ```
    let only_at_root: bool = std::env::var_os("FIXTURE_GIT_ONLY_AT_ROOT")
        .is_some_and(|value| return !value.is_empty());
    if only_at_root {
        // What: The repository root the captured case names, when it names one.
        // Why: A call made in any other working folder is refused with the wrapper's finding line.
        let expected_root: Option<PathBuf> =
            std::env::var_os("FIXTURE_REPOSITORY_ROOT").map(PathBuf::from);
        // What: The working folder this stand-in process was started in.
        // Why: The stand-in mimics the wrapper's refusal when the command runs below the root.
        let actual_root: Option<PathBuf> = std::env::current_dir().ok();
        if expected_root.is_some() && actual_root != expected_root {
            let finding: &str = "{\"type\":\"finding\",\"policyId\":\"require-root\",\"code\":\"require-root/not-at-root\",\"message\":\"not at the root of the git repository\"}\n";
            if let Err(error) =
                std::io::Write::write_all(&mut std::io::stdout(), finding.as_bytes())
            {
                eprintln!("apply-source-move-git-stand-in: {error}");
                return ExitCode::from(1);
            }
            return ExitCode::from(1);
        }
    }
    // What: The first argument word, when one stands there.
    // Why: Each stand-in response is selected by Git's own subcommand word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = args[0];
    // ```
    let command: Option<&str> = args.first().map(String::as_str);
    if command == Some("rev-parse") {
        // What: The fixed hash line a start or finished commit query reads.
        // Why: The captured move reports name one deterministic commit hash.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write(`${STAND_IN_HASH}\n`);
        // ```
        let line: String = format!("{STAND_IN_COMMIT_HASH}\n");
        if let Err(error) = std::io::Write::write_all(&mut std::io::stdout(), line.as_bytes()) {
            eprintln!("apply-source-move-git-stand-in: {error}");
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }
    if command == Some("status") {
        // What: The status answer selected by whether the tree guard named both allow lists.
        // Why: The fixtures set one dirty answer for the tree guard and another for written paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = args.join(' ');
        // const variable = words.includes('layout-allow-list/file-rule.txt') ? 'FIXTURE_GIT_TREE_STATUS' : 'FIXTURE_GIT_STATUS';
        // ```
        let words: String = args.join(" ");
        let variable: &str = if words.contains("layout-allow-list/file-rule.txt") {
            "FIXTURE_GIT_TREE_STATUS"
        } else {
            "FIXTURE_GIT_STATUS"
        };
        // What: The configured porcelain text, when the case set a non-empty answer.
        // Why: A fixture that wants a clean status leaves the variable unset or empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (process.env[variable]) process.stdout.write(process.env[variable]);
        // ```
        if let Ok(text) = std::env::var(variable)
            && !text.is_empty()
            && let Err(error) =
                std::io::Write::write_all(&mut std::io::stdout(), text.as_bytes())
        {
            eprintln!("apply-source-move-git-stand-in: {error}");
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }
    if command == Some("ls-tree") {
        // What: The paths the starting commit holds, when a rollback case names them.
        // Why: A refused stage asks `ls-tree` for the starting commit paths to unstage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write(process.env.FIXTURE_GIT_LS_TREE ?? '');
        // ```
        if let Ok(text) = std::env::var("FIXTURE_GIT_LS_TREE")
            && let Err(error) =
                std::io::Write::write_all(&mut std::io::stdout(), text.as_bytes())
        {
            eprintln!("apply-source-move-git-stand-in: {error}");
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }
    // What: Whether this case asks add and commit to fail as a refusing index.
    // Why: One captured failure path checks that a failed stage rolls every write back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((command === 'add' || command === 'commit') && process.env.FIXTURE_GIT_REFUSE_INDEX) { process.stderr.write('fatal: the fixture refuses its index\n'); process.exit(128); }
    // ```
    let refuse_index: bool = matches!(command, Some("add") | Some("commit"))
        && std::env::var("FIXTURE_GIT_REFUSE_INDEX").is_ok_and(|text| return !text.is_empty());
    if refuse_index {
        let line: &str = "fatal: the fixture refuses its index\n";
        if let Err(error) = std::io::Write::write_all(&mut std::io::stderr(), line.as_bytes()) {
            eprintln!("apply-source-move-git-stand-in: {error}");
            return ExitCode::from(1);
        }
        return ExitCode::from(128);
    }
    return ExitCode::SUCCESS;
}
