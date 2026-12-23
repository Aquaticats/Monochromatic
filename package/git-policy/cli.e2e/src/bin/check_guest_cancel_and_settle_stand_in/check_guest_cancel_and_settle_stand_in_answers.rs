//! What:
//!  Scripted answer parsing,
//!  call recording and rule selection for the inert guest cancel-and-settle stand-in program.
//! Why:
//!  The captured fixtures replay ordered stand-in answers and record every call.
//!  Keeping these helpers beside the stand-in keeps its main program small and
//!  avoids starting Node or shell programs in Rust tests.
/// Import the serde derive that reads the scripted answer file.
///
/// What:
///     `Deserialize` derives the JSON reader for a record type;
///     its sibling `Serialize` writes JSON,
///     which the reader does not need.
/// Why:
///     the stand-in reads its scripted rules and counters from JSON files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(answersPath, 'utf8'));
/// ```
use serde::Deserialize;
/// Import the serde derive that writes the stand-in's recorded calls as JSON.
///
/// What:
///     `Serialize` derives the JSON writer for a record type;
///     its sibling `Deserialize` reads JSON,
///     which the writer does not need.
/// Why:
///     each recorded call and counter file is written as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(call);
/// ```
use serde::Serialize;
/// Import the sorted map that keeps the call counters in a fixed order.
///
/// What:
///     `BTreeMap` is a sorted map of owned keys to values;
///     its sibling `HashMap` keeps no order and would make the counter file unstable.
/// Why:
///     the counters the stand-in writes and reads back are keyed by rule name in sorted order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const counters = new Map<string, number>();
/// ```
use std::collections::BTreeMap;
/// Import the filesystem calls the stand-in makes for its rules and shared files.
///
/// What:
///     `OpenOptions` opens a file with chosen create and append flags,
///     `read_to_string` reads a whole text file,
///     `set_permissions` sets a file's permission bits,
///     and `write` writes a whole new file;
///     their sibling `fs::write` would append nothing to the call log.
/// Why:
///     the stand-in appends its call log,
///     reads its rules and writes its shared files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appendFileSync, chmodSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs::{
    OpenOptions,
    read_to_string,
    set_permissions,
    write,
};
/// Import the `Write` trait that gives a file handle its writing methods.
///
/// What:
///     `Write` is the trait with the writing methods of a byte sink;
///     its sibling `BufWriter` would buffer the lines instead of writing each at once.
/// Why:
///     each recorded call is written to the call log as one whole line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(callsPath, `${line}\n`);
/// ```
use std::io::Write;
/// Import the `PermissionsExt` trait that exposes permission bits as a number.
///
/// What:
///     `PermissionsExt` adds `from_mode` to a file's permissions on Unix;
///     its sibling the plain permissions type would take only the read-only flag.
/// Why:
///     a shared-folder file the rule names is written owner-readable the way the stand-in sets it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(file, 0o644);
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `PathBuf` holds the joined state and shared file paths the reader returns.
/// Why:
///     the reader joins folders with file names and reads them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// One recorded stand-in invocation line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CallRecord = { program: string; args: string[] };
/// ```
#[derive(Serialize)]
struct CallRecord<'args> {
    /// The role name the stand-in was invoked under.
    program: &'args str,
    /// Its complete argument array.
    args: &'args [String],
}

/// One scripted answer rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Rule = { when?: { subcommand?: string; contains?: string }; status?: number; stdout?: string; stderr?: string; writeShared?: { name: string; text: string }[] };
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
pub struct StandInRule {
    /// The optional match condition for this rule.
    #[serde(default)]
    when: Option<StandInWhen>,
    /// The exit status to replay.
    #[serde(default)]
    pub status: Option<i32>,
    /// Text to print on standard output.
    #[serde(default)]
    pub stdout: Option<String>,
    /// Text to print on standard error.
    #[serde(default)]
    pub stderr: Option<String>,
    /// Files written into the stand-in's shared folder.
    #[serde(default, rename = "writeShared")]
    pub write_shared: Vec<StandInSharedEntry>,
}

/// The match condition of one scripted answer rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type When = { subcommand?: string; contains?: string };
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
struct StandInWhen {
    /// An `mvm` subcommand that must appear in the argument array.
    #[serde(default)]
    subcommand: Option<String>,
    /// Text that must appear in the space-joined argument array.
    #[serde(default)]
    contains: Option<String>,
}

/// One shared-folder file a rule writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriteShared = { name: string; text: string };
/// ```
#[derive(Clone, Debug, Deserialize)]
pub struct StandInSharedEntry {
    /// The file's basename inside the shared folder.
    pub name: String,
    /// The file's exact text.
    pub text: String,
}

/// The scripted answers keyed by program role.
type StandInAnswers = BTreeMap<String, Vec<StandInRule>>;

/// The consumed rule indexes keyed by program role.
type StandInCounters = BTreeMap<String, Vec<usize>>;

/// Return the first `mvm` subcommand word in an argument array,
/// or empty text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const word of words) if (word === 'push' || word === 'pull' || word === 'exec') return word;
/// return '';
/// ```
fn subcommand_of(words: &[String]) -> &str {
    // Find the first recognized subcommand word.
    for word in words {
        if word == "push" || word == "pull" || word == "exec" {
            return word.as_str();
        }
    }
    return "";
}

/// Whether one rule's optional condition matches this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return (!when?.subcommand || when.subcommand === subcommandOf(args)) && (!when?.contains || args.join(' ').includes(when.contains));
/// ```
fn when_matches(
    when: &Option<StandInWhen>,
    args: &[String],
) -> bool {
    // A missing condition matches every call.
    let Some(condition) = when else {
        return true;
    };
    // Check the optional subcommand condition.
    if let Some(expected) = condition.subcommand.as_deref()
        && subcommand_of(args) != expected
    {
        return false;
    }
    // Check the optional contains condition against the space-joined words.
    if let Some(needle) = condition.contains.as_deref() {
        let joined: String = args.join(" ");
        if !joined.contains(needle) {
            return false;
        }
    }
    return true;
}

/// Read the scripted answers file,
/// treating absence or malformed JSON as empty answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return JSON.parse(readFileSync(answersPath, 'utf8')); } catch { return {}; }
/// ```
pub fn read_answers(case_dir: &Path) -> StandInAnswers {
    // Parse the optional answers JSON file.
    let answers_path: PathBuf = case_dir.join("answers.json");
    let Ok(text) = read_to_string(answers_path.as_path()) else {
        return StandInAnswers::new();
    };
    return serde_json::from_str::<StandInAnswers>(text.as_str()).unwrap_or_default();
}

/// Read the consumed-rule counters,
/// treating absence or malformed JSON as empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return JSON.parse(readFileSync(countersPath, 'utf8')); } catch { return {}; }
/// ```
pub fn read_counters(case_dir: &Path) -> StandInCounters {
    // Parse the optional counters JSON file.
    let counters_path: PathBuf = case_dir.join("counters.json");
    let Ok(text) = read_to_string(counters_path.as_path()) else {
        return StandInCounters::new();
    };
    return serde_json::from_str::<StandInCounters>(text.as_str()).unwrap_or_default();
}

/// Persist the consumed-rule counters for the next invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(countersPath, JSON.stringify(counters));
/// ```
pub fn write_counters(
    case_dir: &Path,
    counters: &StandInCounters,
) {
    // Ignore a counter write failure as the capture stand-in did.
    let counters_path: PathBuf = case_dir.join("counters.json");
    if let Ok(text) = serde_json::to_string(counters) {
        let _written: Result<(), std::io::Error> = write(counters_path.as_path(), text);
    }
}

/// Choose one rule according to the capture stand-in's consumption order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (role === 'mvm') return firstUnusedMatchingRule;
/// return rules[consumed.length] ?? {};
/// ```
pub fn choose_rule(
    answers: &StandInAnswers,
    counters: &mut StandInCounters,
    role: &str,
    args: &[String],
) -> StandInRule {
    // Look up the role's rule list or answer with the default rule.
    let Some(rules) = answers.get(role) else {
        return StandInRule::default();
    };
    // Borrow this role's consumed indexes.
    let used: &mut Vec<usize> = counters.entry(role.to_owned()).or_default();
    let mut chosen: Option<usize> = None;
    if role == "mvm" {
        // mvm rules consume the first unused rule whose condition matches.
        for (index, rule) in rules.iter().enumerate() {
            if used.contains(&index) {
                continue;
            }
            if when_matches(&rule.when, args) {
                chosen = Some(index);
                break;
            }
        }
    } else {
        // Other roles consume their rules in order.
        for index in 0..rules.len() {
            if !used.contains(&index) {
                chosen = Some(index);
                break;
            }
        }
    }
    if let Some(index) = chosen {
        used.push(index);
        if let Some(rule) = rules.get(index) {
            return rule.clone();
        }
    }
    return StandInRule::default();
}

/// Append one call record line to the case's calls file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// appendFileSync(callsPath, JSON.stringify({ program, args }) + '\n');
/// ```
pub fn record_call(
    case_dir: &Path,
    role: &str,
    args: &[String],
) -> Result<(), String> {
    // Open the calls file for append and write one JSON line.
    let calls_path: PathBuf = case_dir.join("calls.jsonl");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(calls_path.as_path())
        .map_err(|error| return error.to_string())?;
    let record = CallRecord {
        program: role,
        args,
    };
    let line: String = serde_json::to_string(&record).map_err(|error| return error.to_string())?;
    file.write_all(format!("{line}\n").as_bytes())
        .map_err(|error| return error.to_string())?;
    return Ok(());
}

/// Write one stand-in-created file with the captured `0644` mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.writeFileSync(path, text);
/// ```
pub fn write_readable_file(
    path: &Path,
    text: &str,
) -> Result<(), String> {
    // Write the exact bytes and state the stand-in's mode explicitly.
    write(path, text.as_bytes()).map_err(|error| return error.to_string())?;
    set_permissions(path, std::fs::Permissions::from_mode(0o644))
        .map_err(|error| return error.to_string())?;
    return Ok(());
}
