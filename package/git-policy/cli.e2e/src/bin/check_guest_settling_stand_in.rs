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

/// Import serde derives for the fixture records.
/// What:
///     `Serialize` writes call records and counters;
/// `Deserialize` reads answers and counters.
/// Why:
///     The fixture JSON shapes are the stand-in's whole input and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answersPath, 'utf8'));
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// Import filesystem and stream helpers.
/// What:
///     `OpenOptions`,
/// `read_to_string` and `write` record calls and counters;
///     `Write` writes exact output bytes.
/// Why:
///     The stand-in records every invocation and replays each answer once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(...); process.stdout.write(...);
/// ```
use std::collections::BTreeMap;
/// Import the filesystem calls the stand-in makes for its state and answers.
///
/// What:
///     `OpenOptions` opens a file with create and append flags,
///     `create_dir_all` makes a folder and its parents,
///     `read_to_string` reads a whole text file,
///     and `write` writes a whole new file;
///     their sibling `fs::write` would overwrite the call log on every call.
/// Why:
///     the stand-in appends its call log,
///     reads its answers and writes its state files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    create_dir_all,
    read_to_string,
    write,
};
/// Import the standard streams and the `Write` trait that gives them their writing methods.
///
/// What:
///     `std::io` holds the standard output and error handles,
///     and `Write` is the trait with a byte sink's writing methods;
///     their sibling `print!` would panic on a closed standard output.
/// Why:
///     the stand-in writes the scripted standard output and error text of an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::{
    self,
    Write,
};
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

/// One recorded invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { program, args }
/// ```
#[derive(Serialize)]
struct CallRecord<'call> {
    /// The program name the call ran as.
    program: &'call str,
    /// The complete argument array.
    args: &'call [String],
}

/// Read the mandatory case folder variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const caseDir = process.env.CHECK_GUEST_SETTLING_CASE;
/// ```
fn case_directory() -> PathBuf {
    // Require the case folder and fail loudly when it is absent.
    // Why: A stand-in with no case folder has no answers or call log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!caseDir) { console.error(...); process.exit(2); }
    // ```
    return match std::env::var("CHECK_GUEST_SETTLING_CASE") {
        Ok(value) => PathBuf::from(value),
        Err(_) => {
            eprintln!("check_guest_settling stand-in: CHECK_GUEST_SETTLING_CASE is missing");
            exit(2);
        }
    };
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

/// Read and advance one call's counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = counters[key] ?? 0; counters[key] = index + 1; writeFileSync(countersPath, JSON.stringify(counters));
/// ```
fn next_index(
    case_dir: &Path,
    key: &str,
) -> usize {
    // Read the counters map, take this call's index and write the next one.
    // Why: A queue's answers are consumed in call order and its last repeats.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let counters = {}; try { counters = JSON.parse(...); } catch {}
    // const index = counters[key] ?? 0; counters[key] = index + 1; ...
    // ```
    let counters_path: PathBuf = case_dir.join("counters.json");
    let mut counters: BTreeMap<String, usize> = match read_to_string(counters_path.as_path()) {
        Ok(text) => {
            serde_json::from_str::<BTreeMap<String, usize>>(text.as_str()).unwrap_or_default()
        }
        Err(_) => BTreeMap::new(),
    };
    let index: usize = counters.get(key).copied().unwrap_or(0);
    counters.insert(key.to_owned(), index.saturating_add(1));
    if let Ok(text) = serde_json::to_string(&counters) {
        let _written = write(counters_path.as_path(), text);
    }
    return index;
}

/// Record one call in the case's JSONL call file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
/// ```
fn record_call(
    case_dir: &Path,
    program: &str,
    argument_words: &[String],
) {
    // Append one call object and newline.
    // Why: Tests compare the exact ordered invocation list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
    // ```
    let record: CallRecord<'_> = CallRecord {
        program,
        args: argument_words,
    };
    let text: String = match serde_json::to_string(&record) {
        Ok(serialized) => serialized,
        Err(_) => return,
    };
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .mode(0o600)
        .open(case_dir.join("calls.jsonl"))
    {
        let _written = file.write_all(format!("{text}\n").as_bytes());
    }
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

/// Write one optional stream text and flush it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
fn write_stream<Writer: Write>(
    writer: &mut Writer,
    text: Option<&str>,
) {
    // Write the answer's text when present and flush the stream.
    // Why: The captured stand-in answers may write either stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof text === 'string') process.stdout.write(text);
    // ```
    if let Some(found) = text {
        let _written = writer.write_all(found.as_bytes());
        let _flushed = writer.flush();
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
    let argv: Vec<String> = std::env::args().collect();
    let program: String = match argv
        .first()
        .and_then(|word| return Path::new(word).file_name())
        .and_then(|name| return name.to_str())
    {
        Some(name) => name.to_owned(),
        None => String::from("stand-in"),
    };
    let argument_words: Vec<String> = argv.into_iter().skip(1).collect();
    let case_dir: PathBuf = case_directory();
    // Record this invocation before replaying the answer.
    // Why: Order and exact argument words are what the fixtures compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fs.appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
    // ```
    record_call(
        case_dir.as_path(),
        program.as_str(),
        argument_words.as_slice(),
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
    let index: usize = next_index(case_dir.as_path(), key.as_str());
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
    write_stream(&mut io::stdout(), answer.stdout.as_deref());
    write_stream(&mut io::stderr(), answer.stderr.as_deref());
    // Exit with the scripted status, zero when none was given.
    // Why: The driver judges every status as its command's answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(answer.status ?? 0);
    // ```
    exit(answer.status.unwrap_or(0));
}
