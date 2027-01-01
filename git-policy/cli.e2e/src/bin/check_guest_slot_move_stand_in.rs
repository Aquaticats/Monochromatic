//! What:
//!  The inert native stand-in program the slot-state guest tests put on a fixed PATH as `mvm`,
//!  `node` and `tar`.
//! Why:
//!  It records every invocation and replays one scripted answer from its disposable case directory,
//!  without Node or shell fixture programs and without any guest,
//!  VM,
//!  container or real tool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync('standin-calls.jsonl', JSON.stringify({ program, args }) + '\n');
//! const answer = answers[Math.min(index, answers.length - 1)] ?? {};
//! if (answer.stdout) process.stdout.write(answer.stdout);
//! process.exit(answer.status ?? 0);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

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
/// Import the open options the stand-in uses for a copied file.
use std::fs::OpenOptions;
/// Import the byte writer the copied file uses.
use std::io::Write;
/// Import the trait that sets a file's mode when opening it.
///
/// What:
///     `OpenOptionsExt` adds `mode` to the open options on Unix;
///     its sibling `set_permissions` would set the mode only after the file exists.
/// Why:
///     the stand-in's log and state files are created owner-only the way the captures show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(path, text, { mode: 0o600 });
/// ```
use std::os::unix::fs::OpenOptionsExt;
/// Import the owned case folder path type.
use std::path::PathBuf;

/// Replay one scripted answer and exit with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (answer.stdout) process.stdout.write(answer.stdout);
/// if (answer.copy_to_last) writeFileSync(last, answer.copy_to_last, { mode: 0o600 });
/// process.exit(answer.status ?? 0);
/// ```
fn main() {
    let program: String = invoked_program_name();
    let argument_words: Vec<String> = std::env::args().skip(1).collect();
    let case_dir: PathBuf = case_directory(
        "CHECK_GUEST_SLOT_MOVE_STANDIN_DIR",
        "check_guest_slot_move_stand_in",
    );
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
        && let Ok(mut file) = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(last_path.as_str())
    {
        let _written = file.write_all(copy_text.as_bytes());
    }
    let status: i32 = answer
        .get("status")
        .and_then(Value::as_i64)
        .and_then(|code| return i32::try_from(code).ok())
        .unwrap_or(0);
    std::process::exit(status);
}
