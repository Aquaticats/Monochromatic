//! What:
//!  An inert native stand-in program for the settling-command fixture and CLI tests.
//! Why:
//!  The captured TypeScript fixtures replayed inert Node programs named `node`,
//!  `mvm` and `tar`;
//!  this binary records each call and replays scripted answers without starting Node,
//!  a shell,
//!  a guest or a network action.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
//! const answer = answers[Math.min(index, answers.length - 1)] ?? { status: 0 };
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the serde derive that reads the fixture answers.
use serde::Deserialize;
/// Import the sorted map that keeps the `mvm` answers in a fixed order.
use std::collections::BTreeMap;

/// Import the shared stand-in call recorder,
/// counter and stream writer.
use git_policy_cli_container_tests::stand_in_program_calls_and_answers::{
    OWNER_ONLY_MODE,
    case_directory,
    invoked_program_name,
    next_call_index,
    record_program_call,
    write_stream,
};
/// Import the filesystem calls the stand-in makes for its answers and copied file.
use std::fs::{
    OpenOptions,
    create_dir_all,
    read_to_string,
};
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
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `PathBuf` holds the joined state and log paths the stand-in returns.
/// Why:
///     the stand-in joins its folder with its file names and reads them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the function that ends the process with a status code.
///
/// What:
///     `exit` ends the whole process at once with the code it is given;
///     its sibling returning an `ExitCode` would only end the main function.
/// Why:
///     the stand-in answers a finished call as a program that exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(code);
/// ```
use std::process::exit;

/// The verbs the stand-in reads an `mvm` call's own verb from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MVM_VERBS = ['list', 'push', 'exec', 'create', 'destroy', 'pull'];
/// ```
const MVM_VERBS: [&str; 6] = ["list", "push", "exec", "create", "destroy", "pull"];

/// One scripted answer for one stand-in call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInAnswer = { status?: number; stdout?: string; stderr?: string; write_last?: string };
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
struct StandInAnswer {
    /// The status the stand-in exits with.
    status: Option<i32>,
    /// Text written to standard output.
    stdout: Option<String>,
    /// Text written to standard error.
    stderr: Option<String>,
    /// Text written to the call's last path argument.
    write_last: Option<String>,
}

/// All scripted answers for one case,
/// keyed by program and `mvm` verb.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInAnswers = { mvm: Record<string, StandInAnswer[]>; node: StandInAnswer[]; tar: StandInAnswer[] };
/// ```
#[derive(Debug, Default, Deserialize)]
struct StandInAnswers {
    /// Answers keyed by `mvm` verb.
    #[serde(default)]
    mvm: BTreeMap<String, Vec<StandInAnswer>>,
    /// Answers for `node`.
    #[serde(default)]
    node: Vec<StandInAnswer>,
    /// Answers for `tar`.
    #[serde(default)]
    tar: Vec<StandInAnswer>,
}

/// Read the case's answers file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path.join(caseDir, 'answers.json'), 'utf8'));
/// ```
fn read_answers(case_dir: &Path) -> StandInAnswers {
    // Read and parse the typed answers file.
    // Why: Both program answers and per-verb mvm queues come from one file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(readFileSync(...));
    // ```
    let text: String = match read_to_string(case_dir.join("answers.json")) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("check_guest_settling stand-in: answers could not be read: {error}");
            exit(2);
        }
    };
    return match serde_json::from_str::<StandInAnswers>(text.as_str()) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("check_guest_settling stand-in: answers are not valid: {error}");
            exit(2);
        }
    };
}

/// Pick the queue that answers one program or `mvm` verb.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queue = program === 'mvm' ? answers.mvm[verb] ?? [] : answers[program] ?? [];
/// ```
fn queue_of<'answers>(
    answers: &'answers StandInAnswers,
    program: &str,
    verb: Option<&str>,
) -> &'answers [StandInAnswer] {
    // Select the program's queue or the mvm verb's queue.
    // Why: The stand-in replays answers per program and per mvm verb.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queue = program === 'mvm' ? answers.mvm[verb] ?? [] : answers[program] ?? [];
    // ```
    return match program {
        "mvm" => match verb {
            Some(word) => match answers.mvm.get(word) {
                Some(queue) => queue.as_slice(),
                None => &[],
            },
            None => &[],
        },
        "node" => answers.node.as_slice(),
        "tar" => answers.tar.as_slice(),
        _ => &[],
    };
}

/// Choose the scripted answer for this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = queue.length > 0 ? queue[Math.min(index, queue.length - 1)] : { status: 0 };
/// ```
fn answer_of(
    queue: &[StandInAnswer],
    index: usize,
) -> StandInAnswer {
    // Take the answer at this index or the last one, and default to zero.
    // Why: A queue's last answer repeats; an absent queue succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return queue[Math.min(index, queue.length - 1)] ?? { status: 0 };
    // ```
    if queue.is_empty() {
        return StandInAnswer::default();
    }
    return match queue.get(index.min(queue.len().saturating_sub(1))) {
        Some(found) => found.clone(),
        None => StandInAnswer::default(),
    };
}

/// Write the optional pulled-file text to the call's last argument path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.mkdirSync(path.dirname(target), { recursive: true, mode: 0o700 });
/// fs.writeFileSync(target, answer.write_last, { mode: 0o600 });
/// ```
fn write_copied_file(
    answer: &StandInAnswer,
    argument_words: &[String],
) {
    // Write `write_last` to the last argument path with owner-only mode.
    // Why: The captured pull answers stand for files `mvm pull` copied out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer.write_last !== undefined) { ... }
    // ```
    let text: &str = match answer.write_last.as_deref() {
        Some(found) => found,
        None => return,
    };
    let target_text: &String = match argument_words.last() {
        Some(found) => found,
        None => return,
    };
    let target: &Path = Path::new(target_text.as_str());
    if let Some(parent) = target.parent() {
        let _created = create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(target)
    {
        let _written = file.write_all(text.as_bytes());
    }
}

/// Run one stand-in invocation and exit with its scripted status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordCall(...); const answer = nextAnswer(...); ...; process.exit(answer.status ?? 0);
/// ```
fn main() {
    // Read the invocation words and the program name it ran as.
    // Why: The same binary stands for node, mvm and tar through its link name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = path.basename(process.argv[1]);
    // const args = process.argv.slice(2);
    // ```
    let program: String = invoked_program_name();
    let argument_words: Vec<String> = std::env::args().skip(1).collect();
    let case_dir: PathBuf =
        case_directory("CHECK_GUEST_SETTLING_CASE", "check_guest_settling stand-in");
    // Record this invocation before replaying the answer.
    // Why: Order and exact argument words are what the fixtures compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
    // ```
    record_program_call(
        case_dir.as_path(),
        "calls.jsonl",
        program.as_str(),
        argument_words.as_slice(),
        Some(OWNER_ONLY_MODE),
    );
    // Read the scripted answers and determine this call's queue key.
    // Why: `mvm` answers are keyed by verb; other programs have one queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verb = program === 'mvm' ? args.find((word) => verbs.includes(word)) ?? '' : '';
    // ```
    let verb: Option<&str> = if program == "mvm" {
        argument_words
            .iter()
            .find(|word| return MVM_VERBS.contains(&word.as_str()))
            .map(|word| return word.as_str())
    } else {
        None
    };
    let key: String = if program == "mvm" {
        format!("mvm:{}", verb.unwrap_or(""))
    } else {
        program.clone()
    };
    let answers: StandInAnswers = read_answers(case_dir.as_path());
    let index: usize = next_call_index(case_dir.as_path(), "counters.json", key.as_str());
    let queue: &[StandInAnswer] = queue_of(&answers, program.as_str(), verb);
    let answer: StandInAnswer = answer_of(queue, index);
    // Replay the answer's file write and two streams.
    // Why: Pull answers write files and host answers print text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (answer.write_last) ...; if (answer.stdout) ...; if (answer.stderr) ...;
    // ```
    write_copied_file(&answer, argument_words.as_slice());
    write_stream(&mut std::io::stdout(), answer.stdout.as_deref());
    write_stream(&mut std::io::stderr(), answer.stderr.as_deref());
    // Exit with the scripted status, zero when none was given.
    // Why: The driver judges every status as its command's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(answer.status ?? 0);
    // ```
    exit(answer.status.unwrap_or(0));
}
