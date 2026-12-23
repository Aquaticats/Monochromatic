//! What:
//!  The campaign ledger:
//!  its key,
//!  identity record,
//!  attempt directories,
//!  scored list readers and resume seeds.
//! Why:
//!  A campaign's evidence directory is found and resumed from these exact files,
//!  and each refusal must match the captured TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import * as ledger from './campaign-ledger.ts';
//! ```

/// What:
///  `CampaignRecordError` is the shared failure returned by ledger operations.
/// Why:
///  Identity clashes and operating-system failures must keep their TypeScript class names and codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new CargoMutantsToolingError(message);
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  `JsObject`,
///  `JsValue`,
///  `evidence_json`,
///  `stringify_compact` and `stringify_pretty` are the ordered JSON helpers.
/// Why:
///  Identity files are compared and written with JavaScript key order and escaping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(record, null, 2) + '\n'
/// ```
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the evidence writer and compact stringifier.
use crate::campaign_record_json_write::{
    evidence_json,
    stringify_compact,
};
/// What:
///  `parse_json` reads an existing identity file into the ordered JSON tree.
/// Why:
///  The identity check compares parsed fields and reports torn JSON as a syntax error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(existing)
/// ```
use crate::campaign_record_json_parse::parse_json;
/// What:
///  `CampaignPasses` names the one-pass or two-pass mode an identity file records.
/// Why:
///  A directory started in one mode refuses a run in the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passes?: 2
/// ```
use crate::campaign_record_passes::CampaignPasses;
/// What:
///  `sha256_hex` computes the SHA-256 digest whose prefix names a campaign directory.
/// Why:
///  The crate has no hash dependency and the key must match the TypeScript key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // createHash('sha256').update(text).digest('hex')
/// ```
use crate::campaign_record_sha256::sha256_hex;
/// What:
///  The constants name the report directory,
///  seed file,
///  attempt prefix,
///  key length,
///  writable mode and identity record.
/// Why:
///  The ledger shares those fixed names with protocol,
///  report and resume code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { reportDirectoryName, campaignKeyLength, ... } from './constants.ts';
/// ```
use crate::campaign_record_constants::{
    ATTEMPT_DIGITS,
    ATTEMPT_PREFIX,
    CAMPAIGN_KEY_LENGTH,
    IDENTITY_FILE_NAME,
    REPORT_DIRECTORY_NAME,
    SCORED_LIST_NAMES,
    SEED_FILE_NAME,
    TWO_PASS_COUNT,
    WORLD_WRITABLE_MODE,
};
/// What:
///  `ScoredNames` is the typed set of four scored-name lists the ledger reads and seeds.
/// Why:
///  The ledger returns and consumes one record type for all outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { ScoredNames } from './campaign-ledger.ts';
/// ```
use crate::campaign_record_scored_names::ScoredNames;
/// What:
///  `HashSet` is a hash table that reports whether a name was already seen.
///  Its sibling `BTreeSet` sorts keys,
///  which first-seen list order does not need.
/// Why:
///  List unions keep each mutant name once in scored order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = new Set<string>();
/// ```
use std::collections::HashSet;
/// What:
///  `std::fs` supplies the filesystem calls that read lists,
///  list directories,
///  create attempt directories and write records.
/// Why:
///  The ledger is the place that touches persistent campaign evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { chmod, mkdir, readdir, readFile, writeFile } from 'node:fs/promises';
/// ```
use std::fs;
/// What:
///  `ErrorKind` classifies operating-system failures such as a missing file or stale entry.
/// Why:
///  Missing lists and identity files are optional while other failures propagate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // error.code === 'ENOENT'
/// ```
use std::io;
/// What:
///  `PermissionsExt` adds `from_mode` to `fs::Permissions` on Unix.
/// Why:
///  Attempt report directories must be world-writable for the container user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // chmod(path, 0o777)
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  `join_path` builds a record path from an evidence or attempt directory and a fixed name.
/// Why:
///  Every ledger path uses the same Node `path.join` behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { join } from 'node:path';
/// ```
use crate::campaign_record_path::join_path;

/// What:
///  `CreatedAttempt` is the number and path of a newly created attempt directory.
///       Its fields are public so callers read them directly;
///  the numbers use `usize` because Rust list lengths are `usize` (siblings `u32`,
///  `i64`).
/// Why:
///  `openAttempt` returns the attempt number and report directory to callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CreatedAttempt = { number: number; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CreatedAttempt {
    /// What:
    ///  `number: usize` is the attempt's count from one.
    /// Why:
    ///  Logs and exit records name which attempt ran.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// number: 1
    /// ```
    pub number: usize,
    /// What:
    ///  `path: String` owns the new attempt directory path.
    ///       `String` owns the joined path because callers keep it after the call (sibling `&str` would borrow a temporary).
    /// Why:
    ///  The container bind-mounts this directory as its report path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: '<root>/attempt-001'
    /// ```
    pub path: String,
}

/// What:
///  `read_scored_list(file: &str) -> Result<Vec<String>, CampaignRecordError>` reads one cargo-mutants list file.
///       `&str` borrows the path,
///  and `Result` carries the complete lines or a filesystem failure.
/// Why:
///  A final line without its newline was torn by a kill and must count as unscored,
///  while a missing list is empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readFile(file, 'utf8')).split('\n').slice(0, -1);
/// ```
pub fn read_scored_list(file: &str) -> Result<Vec<String>, CampaignRecordError> {
    // What: Read the list file text and keep its failure.
    // Why:  Only a missing file is treated as an empty list;
    //  other failures must propagate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = await readFile(file, 'utf8');
    // ```
    match fs::read_to_string(file) {
        Ok(text) => {
            // What: `split('\n').collect()` borrows every newline-separated part of the text.
            // Why:  The last part has no trailing newline and is dropped below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const parts = text.split('\n');
            // ```
            let mut parts: Vec<&str> = text.split('\n').collect();
            // What: `pop` removes the final part,
            //  which is either empty after a newline or the torn unterminated line.
            // Why:  A kill between a name and its newline leaves an incomplete line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // parts.pop();
            // ```
            parts.pop();
            // What: Create the owned list of complete line names.
            // Why:  The text buffer is dropped when this function returns.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const names = [];
            // ```
            let mut names: Vec<String> = Vec::new();
            // What: Walk each complete borrowed line.
            // Why:  Every complete line is one mutant name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const part of parts) names.push(part);
            // ```
            for part in parts {
                // What: `part.to_owned()` allocates an owned copy of the borrowed line.
                // Why:  The returned names outlive the read text buffer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // names.push(part);
                // ```
                names.push(part.to_owned());
            }
            // What: Return the complete names in order.
            // Why:  Callers keep scored order for seeds and reports.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return names;
            // ```
            return Ok(names);
        }
        Err(error) => {
            // What: Check whether the list file is simply absent.
            // Why:  An attempt that did not score an outcome has no list file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === 'ENOENT') return [];
            // ```
            if error.kind() == io::ErrorKind::NotFound {
                // What: `Ok(Vec::new())` wraps an empty list in the success variant.
                // Why:  Absence is normal for an outcome this campaign has not seen.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [];
                // ```
                return Ok(Vec::new());
            }
            // What: `Err(CampaignRecordError::Io(error))` wraps any other filesystem failure.
            // Why:  A directory or unreadable file must fail as a Node `Error` with its code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            return Err(CampaignRecordError::Io(error));
        }
    }
}

/// What:
///  `attempt_directories(evidence: &str) -> Result<Vec<String>, CampaignRecordError>` lists attempt directories in name order.
/// Why:
///  Attempts are numbered from one and replayed in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(evidence)).filter(isAttempt).toSorted().map((name) => join(evidence, name));
/// ```
pub fn attempt_directories(evidence: &str) -> Result<Vec<String>, CampaignRecordError> {
    // What: Read the evidence directory entries.
    // Why:  A missing or non-directory evidence path must reject with its Node code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = await readdir(evidence);
    // ```
    let entries = fs::read_dir(evidence)?;
    // What: Create the list of matching attempt directory names.
    // Why:  Non-attempt names are filtered out before ordering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = [];
    // ```
    let mut names: Vec<String> = Vec::new();
    // What: Walk every directory entry in filesystem order.
    // Why:  Each entry's name decides whether it is an attempt directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) { ... }
    // ```
    for entry_result in entries {
        // What: `?` unwraps one directory entry result or returns its error.
        // Why:  A failed directory read must propagate like the TypeScript call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = entryResult;
        // ```
        let entry = entry_result?;
        // What: `entry.file_name()` borrows the entry's name as an OS string.
        // Why:  The attempt name decides whether this entry belongs to the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rawName = entry.name;
        // ```
        let file_name = entry.file_name();
        // What: Convert the OS name into owned text, replacing invalid bytes.
        // Why:  Record fixture names are UTF-8 and path APIs work on text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = String(rawName);
        // ```
        let name = file_name.to_string_lossy().into_owned();
        // What: `strip_prefix` returns the digits part when the name starts with `attempt-`.
        // Why:  Only directories whose remaining characters are digits are attempts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!name.startsWith(attemptPrefix)) continue;
        // const digits = name.slice(attemptPrefix.length);
        // ```
        let Some(digits) = name.strip_prefix(ATTEMPT_PREFIX) else {
            continue;
        };
        // What: Check that the digits part is nonempty.
        // Why:  A bare `attempt-` has no attempt number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (digits === '') continue;
        // ```
        if digits.is_empty() {
            continue;
        }
        // What: Check that every byte of the digits is an ASCII digit.
        // Why:  A name with a trailing letter or non-ASCII character is not an attempt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (![...digits].every((character) => character >= '0' && character <= '9')) continue;
        // ```
        if !digits.bytes().all(|byte| return byte.is_ascii_digit()) {
            continue;
        }
        names.push(name);
    }
    // What: Sort the matching names in ascending text order.
    // Why:  `attempt-001` sorts before `attempt-002` and fixed-width digits give attempt order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // names.sort();
    // ```
    names.sort();
    // What: Create the list of joined attempt paths.
    // Why:  Callers read files below each returned path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names.map((name) => join(evidence, name));
    // ```
    let mut paths: Vec<String> = Vec::with_capacity(names.len());
    // What: Walk each sorted attempt name.
    // Why:  Each path keeps the sorted name order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of names) paths.push(join(evidence, name));
    // ```
    for name in &names {
        paths.push(join_path(evidence, name));
    }
    // What: Return the joined attempt paths in attempt order.
    // Why:  Every ledger reader walks attempts in this order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return paths;
    // ```
    return Ok(paths);
}

/// What:
///  `create_attempt_directory(evidence: &str) -> Result<CreatedAttempt, CampaignRecordError>` creates the next `attempt-NNN` directory.
/// Why:
///  Every campaign run has its own report directory,
///  writable by the container's user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const number = (await attemptDirectories(evidence)).length + 1;
/// await mkdir(path); await chmod(path, 0o777);
/// ```
pub fn create_attempt_directory(evidence: &str) -> Result<CreatedAttempt, CampaignRecordError> {
    // What: List existing attempt directories to choose the next number.
    // Why:  The next number is one past the count of existing attempts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const existing = await attemptDirectories(evidence);
    // ```
    let existing = attempt_directories(evidence)?;
    // What: Compute the next attempt number.
    // Why:  First attempt is numbered one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = existing.length + 1;
    // ```
    let number = existing.len() + 1;
    // What: Build the zero-padded attempt directory name.
    // Why:  Fixed-width digits keep lexicographic and attempt order aligned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = `attempt-${String(number).padStart(3, '0')}`;
    // ```
    let name = format!("{ATTEMPT_PREFIX}{number:0width$}", width = ATTEMPT_DIGITS);
    // What: Join the evidence directory and the new attempt name.
    // Why:  The caller receives the new attempt path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(evidence, name);
    // ```
    let path = join_path(evidence, &name);
    // What: Create exactly this directory, failing if it already exists.
    // Why:  Two attempts must never share a report directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(path);
    // ```
    fs::create_dir(&path)?;
    // What: Build permissions from the world-writable mode bits.
    // Why:  The container user must be able to write its report files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = 0o777;
    // ```
    let permissions = fs::Permissions::from_mode(WORLD_WRITABLE_MODE);
    // What: Apply those permission bits to the new attempt directory.
    // Why:  The host creates a directory the container's user may write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(path, 0o777);
    // ```
    fs::set_permissions(&path, permissions)?;
    // What: `Ok(CreatedAttempt { number, path })` wraps the attempt record in the success variant.
    // Why:  The caller needs both the attempt number and its report directory path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { number, path };
    // ```
    return Ok(CreatedAttempt {
        number,
        path,
    });
}

/// What:
///  `read_scored_names(evidence: &str) -> Result<ScoredNames, CampaignRecordError>` unions every attempt's scored lists by outcome.
/// Why:
///  A resumed attempt skips every mutant any earlier attempt already scored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // union of readScoredList over every attempt and scoredListNames
/// ```
pub fn read_scored_names(evidence: &str) -> Result<ScoredNames, CampaignRecordError> {
    // What: List attempts in attempt order.
    // Why:  Union order follows the order mutants were scored.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = await attemptDirectories(evidence);
    // ```
    let attempts = attempt_directories(evidence)?;
    // What: Read the four outcome lists over all attempts.
    // Why:  Each outcome becomes one deduplicated ordered list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [caught, missed, timeout, unviable] = await Promise.all(scoredListNames.map(unionOf));
    // ```
    let caught = read_outcome_names(&attempts, SCORED_LIST_NAMES[0])?;
    let missed = read_outcome_names(&attempts, SCORED_LIST_NAMES[1])?;
    let timeout = read_outcome_names(&attempts, SCORED_LIST_NAMES[2])?;
    let unviable = read_outcome_names(&attempts, SCORED_LIST_NAMES[3])?;
    // What: `Ok(ScoredNames { ... })` wraps the four lists as the typed scored record.
    // Why:  Callers count,
    //  seed and report these outcomes together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { caught, missed, timeout, unviable };
    // ```
    return Ok(ScoredNames {
        caught,
        missed,
        timeout,
        unviable,
    });
}

/// What:
///  `read_outcome_names(attempts: &[String], list_name: &str) -> Result<Vec<String>, CampaignRecordError>` unions one list over all attempts.
/// Why:
///  All four outcomes share the same first-seen union rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Array.from(new Set((await Promise.all(attempts.map((attempt) => readScoredList(join(attempt, reportDirectoryName, listName))))).flat()));
/// ```
fn read_outcome_names(
    attempts: &[String],
    list_name: &str,
) -> Result<Vec<String>, CampaignRecordError> {
    // What: Create the output list for this outcome.
    // Why:  Names are collected in first-seen scored order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = [];
    // ```
    let mut names: Vec<String> = Vec::new();
    // What: Remember names already added to the union.
    // Why:  Repeated names across attempts must appear only once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = new Set();
    // ```
    let mut seen: HashSet<String> = HashSet::new();
    // What: Walk attempts in attempt order.
    // Why:  First-seen order depends on attempt order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const attempt of attempts) { ... }
    // ```
    for attempt in attempts {
        // What: Build the list file path below this attempt's report directory.
        // Why:  cargo-mutants writes each outcome list inside `mutants.out`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = join(attempt, reportDirectoryName, listName);
        // ```
        let report_directory = join_path(attempt, REPORT_DIRECTORY_NAME);
        let file = join_path(&report_directory, list_name);
        // What: Read that list file and propagate any non-missing failure.
        // Why:  A stale attempt entry must reject the whole read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const list = await readScoredList(file);
        // ```
        let list = read_scored_list(&file)?;
        // What: Walk each listed mutant name in scored order.
        // Why:  First-seen order follows the append order of every list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const name of list) { ... }
        // ```
        for name in list {
            // What: `name.clone()` allocates the seen-set copy of the borrowed name.
            // Why:  The set keeps its own owned copy while the list keeps the original.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const copy = String(name);
            // ```
            let copy = name.clone();
            // What: `seen.insert(copy)` reports whether this name is new.
            // Why:  Only a first-seen name enters the output list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!seen.has(copy)) { seen.add(copy); names.push(name); }
            // ```
            if seen.insert(copy) {
                names.push(name);
            }
        }
    }
    // What: Return the deduplicated outcome list.
    // Why:  The caller stores it in the scored record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return names;
    // ```
    return Ok(names);
}

/// What:
///  `seed_scored_names(attempt_directory: &str, names: &ScoredNames) -> Result<(), CampaignRecordError>` writes every scored name into the new attempt's `previously_caught.txt`.
/// Why:
///  cargo-mutants `--iterate` reads that file and leaves out every named mutant,
///  whatever its outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(join(attemptDirectory, reportDirectoryName));
/// await writeFile(join(attemptDirectory, reportDirectoryName, seedFileName), lines);
/// ```
pub fn seed_scored_names(
    attempt_directory: &str,
    names: &ScoredNames,
) -> Result<(), CampaignRecordError> {
    // What: Join the attempt directory with the report directory name.
    // Why:  cargo-mutants reads the seed inside `mutants.out`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reportDirectory = join(attemptDirectory, reportDirectoryName);
    // ```
    let report_directory = join_path(attempt_directory, REPORT_DIRECTORY_NAME);
    // What: Create the report directory, failing when it already exists.
    // Why:  A fresh attempt must not share an older report directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(reportDirectory);
    // ```
    fs::create_dir(&report_directory)?;
    // What: Build world-writable permissions for the report directory.
    // Why:  The container user must be able to write its report files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mode = 0o777;
    // ```
    let permissions = fs::Permissions::from_mode(WORLD_WRITABLE_MODE);
    // What: Apply the permission bits to the report directory.
    // Why:  The container writes cargo-mutants output there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(reportDirectory, 0o777);
    // ```
    fs::set_permissions(&report_directory, permissions)?;
    // What: Create the text that lists every scored name with a trailing newline.
    // Why:  cargo-mutants reads one mutant name per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = [...names.caught, ...names.missed, ...names.timeout, ...names.unviable].map((name) => `${name}\n`).join('');
    // ```
    let mut text = String::new();
    // What: Walk all four lists in their report order.
    // Why:  Every scored outcome is left out on resume,
    //  not only caught and unviable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const list of [names.caught, names.missed, names.timeout, names.unviable]) { ... }
    // ```
    let lists: [&Vec<String>; 4] = [
        &names.caught,
        &names.missed,
        &names.timeout,
        &names.unviable,
    ];
    for list in lists {
        for name in list {
            text.push_str(name);
            text.push('\n');
        }
    }
    // What: Build the seed file path inside the report directory.
    // Why:  `--iterate` reads this exact file name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFile = join(reportDirectory, seedFileName);
    // ```
    let seed_file = join_path(&report_directory, SEED_FILE_NAME);
    // What: Write the seed text to disk.
    // Why:  The next container reads the seed before scoring.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(seedFile, text);
    // ```
    fs::write(seed_file, text)?;
    // What: `Ok(())` reports success with no value.
    // Why:  The caller only needs to know writing succeeded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  `campaign_key(base_image: &str, command: &[String], key_parts: &[String]) -> String` derives the evidence directory key.
///       `&str` and `&[String]` borrow the identity inputs,
///  and `String` owns the returned key text.
/// Why:
///  The same image,
///  command and product conditions always find the same campaign directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(JSON.stringify(keyParts.length === 0 ? [baseImage, command] : [baseImage, command, keyParts])).digest('hex').slice(0, 12);
/// ```
pub fn campaign_key(
    base_image: &str,
    command: &[String],
    key_parts: &[String],
) -> String {
    // What: Create the outer JSON array whose compact text is hashed.
    // Why:  The key binds the image,
    //  command and any product conditions in that exact shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = [];
    // ```
    let mut parts: Vec<JsValue> = Vec::new();
    // What: Add the image ID as the first array element.
    // Why:  Another tested image must produce another key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(baseImage);
    // ```
    parts.push(JsValue::string(base_image));
    // What: Add the complete campaign command as the second element.
    // Why:  Another command or argument order must produce another key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parts.push(command);
    // ```
    parts.push(JsValue::strings(command));
    // What: Check whether the product supplied further conditions.
    // Why:  A product with none keeps its earlier key unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (keyParts.length > 0) parts.push(keyParts);
    // ```
    if !key_parts.is_empty() {
        parts.push(JsValue::strings(key_parts));
    }
    // What: Wrap the array elements as one JSON value.
    // Why:  The compact JSON writer takes the ordered value tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = parts;
    // ```
    let value = JsValue::array(parts);
    // What: Render the value as compact JSON text.
    // Why:  The hash covers the exact JavaScript JSON.stringify spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = JSON.stringify(value);
    // ```
    let serialized = stringify_compact(&value);
    // What: Borrow the UTF-8 bytes of the serialized text for hashing.
    // Why:  SHA-256 hashes bytes and JSON.stringify returns UTF-8 text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new TextEncoder().encode(text);
    // ```
    let serialized_bytes = serialized.as_bytes();
    // What: Compute the full SHA-256 hexadecimal digest.
    // Why:  The campaign key is a prefix of this digest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digest = createHash('sha256').update(bytes).digest('hex');
    // ```
    let digest = sha256_hex(serialized_bytes);
    // What: Slice the first twelve characters of the hexadecimal digest.
    // Why:
    //  Directory names use a short prefix while the identity file holds the full identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = digest.slice(0, campaignKeyLength);
    // ```
    let key = &digest[..CAMPAIGN_KEY_LENGTH];
    // What: `key.to_owned()` allocates the returned key text.
    // Why:  The digest is dropped when this function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return key;
    // ```
    return key.to_owned();
}

/// What:
///  `record_campaign_identity` writes a campaign's identity file or refuses a directory belonging to another campaign.
///       `evidence`,
///  `base_image` and `command` borrow the caller's values,
///  `key_parts` borrows the product conditions and `passes` is an optional pass count.
/// Why:
///  Two campaigns whose shortened keys clash must not silently resume each other's outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordCampaignIdentity({ evidence, baseImage, command, keyParts, passes });
/// ```
pub fn record_campaign_identity(
    evidence: &str,
    base_image: &str,
    command: &[String],
    key_parts: &[String],
    passes: CampaignPasses,
) -> Result<(), CampaignRecordError> {
    // What: Create the ordered object that the identity file holds.
    // Why:  Field order and two-space pretty printing must match the captured file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = { baseImage, command };
    // ```
    let mut record = JsObject::new();
    // What: `"baseImage".to_string()` allocates the key text the object owns.
    // Why:  `JsObject::set` takes an owned key string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.baseImage = baseImage;
    // ```
    record.set("baseImage".to_string(), JsValue::string(base_image));
    // What: Store the command array under its JSON field name.
    // Why:  Replaying the same commands must find the same identity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // record.command = command;
    // ```
    record.set("command".to_string(), JsValue::strings(command));
    // What: Check whether product conditions are present.
    // Why:  A product without conditions keeps the older file shape without this field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (keyParts.length > 0) record.keyParts = keyParts;
    // ```
    if !key_parts.is_empty() {
        record.set("keyParts".to_string(), JsValue::strings(key_parts));
    }
    // What: Check whether this campaign records a two-pass mode.
    // Why:  A one-pass campaign writes no `passes` field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (passes !== undefined) record.passes = passes;
    // ```
    if let Some(pass_count) = passes.recorded_passes() {
        // What: Wrap the recorded number as a JSON integer.
        // Why:  JSON numbers in the ordered tree use signed integers for whole values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // record.passes = Number(pass_count);
        // ```
        let passes_value = JsValue::number_from_integer(pass_count);
        record.set("passes".to_string(), passes_value);
    }
    // What: Render the record as an evidence JSON file.
    // Why:  The identity file ends in one newline and uses two-space indentation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = JSON.stringify(record, null, 2) + '\n';
    // ```
    let wanted = evidence_json(&JsValue::object(record));
    // What: Build the identity file path below the evidence directory.
    // Why:  Every campaign directory keeps its identity in `campaign.json`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identityPath = join(evidence, 'campaign.json');
    // ```
    let identity_path = join_path(evidence, IDENTITY_FILE_NAME);
    // What: Try to read an existing identity file.
    // Why:  A missing file is written fresh;
    //  any other read failure must reject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [existing] = await readIdentity(identityPath);
    // ```
    let existing_result = match fs::read_to_string(&identity_path) {
        Ok(text) => Some(text),
        Err(error) => {
            // What: Check whether the file is absent.
            // Why:  A campaign directory that was just created has no identity file yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === 'ENOENT') return undefined;
            // ```
            if error.kind() == io::ErrorKind::NotFound {
                None
            } else {
                // What: `return Err(CampaignRecordError::Io(error))` propagates any other read failure.
                // Why:  A directory in place of the file must fail with its Node code.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw error;
                // ```
                return Err(CampaignRecordError::Io(error));
            }
        }
    };
    // What: Check whether an existing identity text was read.
    // Why:  No file means this campaign directory is new.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existing === undefined) { await writeFile(identityPath, wanted); return; }
    // ```
    let Some(existing) = existing_result else {
        // What: `?` writes the wanted text or returns its filesystem failure.
        // Why:  The identity file must exist before an attempt can start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await writeFile(identityPath, wanted);
        // ```
        fs::write(&identity_path, &wanted)?;
        // What: `Ok(())` reports the new identity was written.
        // Why:  The caller continues to open the attempt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    };
    // What: Check whether the file already holds the exact wanted text.
    // Why:  Repeating the same campaign must accept the directory unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (existing === wanted) return;
    // ```
    if existing == wanted {
        return Ok(());
    }
    // What: Parse the existing file text into an ordered JSON value.
    // Why:  Torn JSON must fail as `SyntaxError` and an object record is checked field by field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = JSON.parse(existing);
    // ```
    let parsed = parse_json(&existing)?;
    // What: Build the wanted command JSON value for compact comparison.
    // Why:  The TypeScript check compares `JSON.stringify(parsed.command)` with `JSON.stringify(command)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wantedCommand = JSON.stringify(command);
    // ```
    let wanted_command = JsValue::strings(command);
    // What: Build the wanted condition JSON value for compact comparison.
    // Why:  The TypeScript check compares `JSON.stringify(parsed.keyParts ?? [])` with `JSON.stringify(keyParts)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wantedKeyParts = JSON.stringify(keyParts);
    // ```
    let wanted_key_parts = JsValue::strings(key_parts);
    // What: Inspect the parsed value only when it is a JSON object.
    // Why:  `isRecord(parsed)` is false for arrays,
    //  primitives and null,
    //  which all fall into the other-campaign refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof parsed === 'object' && parsed !== null && !Array.isArray(parsed)) { ... }
    // ```
    if let JsValue::Object(object) = &parsed {
        // What: Check whether the stored image field is a string equal to the wanted image.
        // Why:  Another image belongs to another campaign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const imageMatches = parsed.baseImage === baseImage;
        // ```
        let image_matches = match object.get("baseImage") {
            Some(JsValue::String(text)) => text == base_image,
            _other => false,
        };
        // What: Compare the stored command's compact JSON with the wanted command's compact JSON.
        // Why:  Missing or non-list command fields must not match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const commandMatches = JSON.stringify(parsed.command) === wantedCommand;
        // ```
        let command_matches = match object.get("command") {
            Some(stored_command) => {
                stringify_compact(stored_command) == stringify_compact(&wanted_command)
            }
            None => false,
        };
        // What: Apply nullish coalescing to the stored keyParts field.
        // Why:  An absent or null keyParts counts as an empty list,
        //  as in `parsed.keyParts ?? []`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const storedKeyParts = parsed.keyParts ?? [];
        // ```
        let stored_key_parts = match object.get("keyParts") {
            None | Some(JsValue::Null) => JsValue::array(Vec::new()),
            Some(stored) => stored.clone(),
        };
        // What: Compare the stored conditions' compact JSON with the wanted conditions' compact JSON.
        // Why:  Conditions are part of a campaign's identity.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keyPartsMatch = JSON.stringify(storedKeyParts) === wantedKeyParts;
        // ```
        let key_parts_match = stringify_compact(&stored_key_parts)
            == stringify_compact(&wanted_key_parts);
        // What: Require image,
        //  command and conditions to all match the stored campaign.
        // Why:  A match with another pass mode is the mode refusal;
        //  any other difference is the other-campaign refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (imageMatches && commandMatches && keyPartsMatch) { ... }
        // ```
        if image_matches && command_matches && key_parts_match {
            // What: Read the stored directory's pass mode.
            // Why:  A directory started in one mode refuses the other.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const storedIsTwoPass = parsed.passes === 2;
            // ```
            let stored_passes = match object.get("passes") {
                Some(JsValue::Number(number)) => {
                    if number.equals_number(TWO_PASS_COUNT as f64) {
                        CampaignPasses::Two
                    } else {
                        CampaignPasses::One
                    }
                }
                _other => CampaignPasses::One,
            };
            // What: Borrow the stored mode word for the refusal sentence.
            // Why:  The message states which mode the directory holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const storedMode = storedIsTwoPass ? 'two-pass' : 'one-pass';
            // ```
            let stored_mode = stored_passes.label();
            // What: Borrow the requested mode word for the refusal sentence.
            // Why:  The message states which mode the caller requested.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const wantedMode = wantedIsTwoPass ? 'two-pass' : 'one-pass';
            // ```
            let wanted_mode = passes.label();
            // What: Build the exact message for a pass-mode refusal.
            // Why:  The captured case compares every character.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new CargoMutantsToolingError(`${evidence} holds a ${storedMode} run ...`);
            // ```
            let message = format!(
                "{evidence} holds a {stored_mode} run of this campaign, and running it as a {wanted_mode} one would score its mutants again. Run it the same way as before, or move {evidence} away to start this campaign afresh."
            );
            // What: `Err(CampaignRecordError::Tooling(message))` wraps the refusal as a tooling error.
            // Why:  Callers classify it as `CargoMutantsToolingError` and print the sentence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new CargoMutantsToolingError(message);
            // ```
            return Err(CampaignRecordError::Tooling(message));
        }
    }
    // What: Build the refusal message for a directory belonging to another campaign.
    // Why:  The message names the directory and the identity file to move away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new CargoMutantsToolingError(`${evidence} belongs to another image, command or set of product conditions (${identityPath}); move it away to start this campaign afresh.`);
    // ```
    let message = format!(
        "{evidence} belongs to another image, command or set of product conditions ({identity_path}); move it away to start this campaign afresh."
    );
    // What: `Err(CampaignRecordError::Tooling(message))` wraps the other-campaign refusal.
    // Why:  Callers stop before writing an attempt into someone else's directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new CargoMutantsToolingError(message);
    // ```
    return Err(CampaignRecordError::Tooling(message));
}
