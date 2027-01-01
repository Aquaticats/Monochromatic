//! What:
//!  An inert native stand-in program for the managed-Git-lock guest driver's tests.
//! Why:
//!  The captured TypeScript cases used Node stand-ins for `mvm`,
//!  `tar` and `node`;
//!  a native helper records the same calls and replays the same answers without Node or shell programs,
//!  and starts no guest,
//!  VM,
//!  container or network action.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! process.exit(answer.status ?? 0);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the file open options,
/// permissions and writes the stand-in uses for a copied file.
use std::fs::{
    OpenOptions,
    Permissions,
    set_permissions,
};
/// Import the two Unix file traits that set modes from numbers.
///
/// What:
///     `OpenOptionsExt` sets a file's mode as it is opened,
///     and `PermissionsExt` sets it after the file exists;
///     their sibling the plain permissions type would take only the read-only flag.
/// Why:
///     the stand-in writes its state files owner-only the way the captures show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, text, { mode: 0o600 });
/// ```
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
};

/// What:
///  The byte writer for the call record and standard streams.
///  `Write` is the standard trait for writing bytes (sibling `fmt::Write`
///  writes formatted text and cannot write arbitrary bytes).
/// Why:
///  The stand-in appends one JSON call line and writes its scripted streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(answer.stdout);
/// ```
use std::io::Write;

/// Import the owned case folder path type.
use std::path::PathBuf;

/// What:
///  The process exit call and exit code type.
///  `exit` ends with the scripted status (sibling returning from `main`
///  cannot express an arbitrary nonzero code without a Result).
/// Why:
///  Each scripted answer names the status the child exits with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(Number(answer.status ?? 0));
/// ```
use std::process::exit;

/// Import the shared stand-in call recorder,
/// answer reader and stream writer.
use git_policy_cli_container_tests::stand_in_program_calls_and_answers::{
    case_directory,
    invoked_program_name,
    next_answer_of,
    record_program_call,
    text_field,
    write_stream,
};
/// Import the parsed JSON value the scripted answers are read into.
///
/// What:
///     `Value` is a parsed JSON value of any shape;
///     its sibling a typed struct would refuse an answers file with another shape.
/// Why:
///     the stand-in reads its scripted answers without one fixed schema.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answersPath, 'utf8'));
/// ```
use serde_json::Value;

/// Record this invocation and replay its scripted answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordCall(...); const answer = nextAnswer(...); ... process.exit(answer.status ?? 0);
/// ```
fn main() {
    let program: String = invoked_program_name();
    let argument_words: Vec<String> = std::env::args().skip(1).collect();
    let case_dir: PathBuf = case_directory("GUEST_LOCK_STANDIN_DIR", "guest lock stand-in");
    record_program_call(
        case_dir.as_path(),
        "standin-calls.jsonl",
        program.as_str(),
        argument_words.as_slice(),
        None,
    );
    let answer: Value = next_answer_of(case_dir.as_path(), program.as_str());
    write_stream(&mut std::io::stdout(), text_field(&answer, "stdout"));
    write_stream(&mut std::io::stderr(), text_field(&answer, "stderr"));
    if let Some(copy_text) = text_field(&answer, "copy_to_last")
        && let Some(last_path) = argument_words.last()
        && let Ok(mut copied) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o644)
            .open(last_path)
    {
        let _written = copied.write_all(copy_text.as_bytes());
        let _permissions = set_permissions(last_path, Permissions::from_mode(0o644));
    }
    let status: i32 = answer
        .get("status")
        .and_then(Value::as_i64)
        .and_then(|code| return i32::try_from(code).ok())
        .unwrap_or(0);
    exit(status);
}
