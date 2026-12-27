//! What:
//! The record of the folder lists a person allowed on this computer:
//! the file under the person's state folder,
//! one line per allowed list carrying the list's SHA-256 hash and the checkout's physical path,
//! and the reads and writes `chromapm install`,
//! `chromapm allow` and `chromapm forbid` use.
//! Why:
//! The shell hooks of another run read this file together with the list under a checkout:
//! a list is applied only when its hash and its checkout's place are recorded here.
//! A list that came with a downloaded project is never recorded by itself,
//! because only a person's command writes this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-lists-a-person-allowed.ts
//! export const ALLOWED_LISTS_RELATIVE_PATH = 'monochromatic-dev/allowed-lists'
//! export function allowedListsFile(env: EnvMap, home: string): string
//! export function allowList(env: EnvMap, home: string, checkout: string, hash: string): AllowWrite
//! export function forbidList(env: EnvMap, home: string, checkout: string): ForbidWrite
//! export function isListAllowed(env: EnvMap, home: string, checkout: string, hash: string): boolean
//! ```

/// Imports the file-system module the state file is read and written through.
use std::fs;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `ToolchainError` from `super::error`,
/// the one failure type every toolchain command answers with.
use super::error::ToolchainError;
/// Imports `EnvMap` from `super::scope`,
/// which names the person's state folder.
use super::scope::EnvMap;
/// Imports `write_atomically_with_mode` from `super::util`,
/// the temporary-beside-and-rename write that makes the record private and changes it in one step.
use super::util::write_atomically_with_mode;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The record file's path relative to the person's state folder.
/// Why:
/// The hooks and the README read one spelling,
/// and `${XDG_STATE_HOME:-$HOME/.local/state}` is the state folder the owner's tools use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALLOWED_LISTS_RELATIVE_PATH = 'monochromatic-dev/allowed-lists'
/// ```
pub const ALLOWED_LISTS_RELATIVE_PATH: &str = "monochromatic-dev/allowed-lists";

/// What:
/// The mode the record file gets from its creation:
/// readable and writable by the person alone.
/// Why:
/// The record lists checkouts of one account,
/// and no other account needs to read where they are or what their hashes are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRIVATE_FILE_MODE = 0o600
/// ```
const PRIVATE_FILE_MODE: u32 = 0o600;

/// What:
/// The character between a record's hash and its checkout path on one line.
/// Why:
/// A hash has no tab and a checkout path is refused when it holds one,
/// so the tab separates the two fields without a parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIELD_SEPARATOR = '\t'
/// ```
const FIELD_SEPARATOR: char = '\t';

/// What:
/// What one `chromapm allow` write did:
/// the record file's path and whether the file changed.
/// Why:
/// A command reports that the list is allowed,
/// and tests and callers can tell a new record from one already there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowWrite = { file: string; changed: boolean }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AllowWrite {
    /// The record file's path.
    pub file: PathBuf,
    /// Whether this call changed the record file.
    pub changed: bool,
}

/// What:
/// What one `chromapm forbid` write did:
/// the record file's path and how many records this checkout lost.
/// Why:
/// `forbid` takes back every record of this checkout,
/// and a checkout with none is told so rather than silently rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ForbidWrite = { file: string; removed: number }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForbidWrite {
    /// The record file's path.
    pub file: PathBuf,
    /// How many records naming this checkout were removed.
    pub removed: usize,
}

/// What:
/// `${XDG_STATE_HOME:-$HOME/.local/state}`.
/// Why:
/// The owner's state folder is where a person's own allowances live,
/// apart from the checkout they are about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateHome(env: EnvMap, home: string): string {
///   return env.XDG_STATE_HOME ?? join(home, '.local', 'state')
/// }
/// ```
fn state_home(
    env: &EnvMap,
    home: &Path,
) -> PathBuf {
    return match env.get("XDG_STATE_HOME") {
        Some(directory) => PathBuf::from(directory),
        None => home.join(".local").join("state"),
    };
}

/// What:
/// Answers the allowed-list record file's path under the person's state folder.
/// Why:
/// `install`,
/// `allow`,
/// `forbid` and the hooks all read one file,
/// computed from the injected environment so a test never writes this account's own state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function allowedListsFile(env: EnvMap, home: string): string {
///   return join(stateHome(env, home), ALLOWED_LISTS_RELATIVE_PATH)
/// }
/// ```
pub fn allowed_lists_file(
    env: &EnvMap,
    home: &Path,
) -> PathBuf {
    return state_home(env, home)
        .join("monochromatic-dev")
        .join("allowed-lists");
}

/// What:
/// One record's two fields,
/// the list hash and the checkout path as written.
/// Why:
/// Parsing once keeps every read and rewrite of the file using the same line shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowedRecord = { hash: string; checkout: string }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
struct AllowedRecord {
    /// The SHA-256 of the list bytes.
    hash: String,
    /// The checkout's physical path.
    checkout: String,
}

/// What:
/// Reads and checks the record file's lines.
/// Why:
/// A missing file allows nothing,
/// and a line that holds no tab is a state this tool cannot rewrite without losing what it said,
/// so it is refused by name instead of being dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecords(file: string): AllowedRecord[] {
///   let text = ''
///   try { text = readFileSync(file, 'utf8') } catch (error) { if (error.code === 'ENOENT') return []; throw error }
///   return text.split('\n').filter(Boolean).map((line) => {
///     const [hash, checkout] = line.split('\t')
///     if (!hash || !checkout) throw new Error(...)
///     return { hash, checkout }
///   })
/// }
/// ```
fn read_records(file: &Path) -> Result<Vec<AllowedRecord>, ToolchainError> {
    let text: String = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read the allowed-lists record {}: {error}",
                shown_in_a_sentence(file)
            )));
        }
    };
    let mut records: Vec<AllowedRecord> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        let Some((hash, checkout)) = line.split_once(FIELD_SEPARATOR) else {
            return Err(ToolchainError::failure(format!(
                "the allowed-lists record {} holds a line with no tab between its hash and its checkout: {line:?}",
                shown_in_a_sentence(file)
            )));
        };
        if hash.is_empty() || checkout.is_empty() {
            return Err(ToolchainError::failure(format!(
                "the allowed-lists record {} holds a line with an empty hash or checkout: {line:?}",
                shown_in_a_sentence(file)
            )));
        }
        records.push(AllowedRecord {
            hash: hash.to_string(),
            checkout: checkout.to_string(),
        });
    }
    return Ok(records);
}

/// What:
/// Turns records back into the file's exact text,
/// one record per line.
/// Why:
/// The write and the read must use the same line shape so a rewritten file keeps working with the hooks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderRecords(records: AllowedRecord[]): string {
///   return records.map((record) => `${record.hash}\t${record.checkout}\n`).join('')
/// }
/// ```
fn render_records(records: &[AllowedRecord]) -> String {
    let mut text: String = String::new();
    for record in records {
        text.push_str(&record.hash);
        text.push(FIELD_SEPARATOR);
        text.push_str(&record.checkout);
        text.push('\n');
    }
    return text;
}

/// What:
/// Answers a checkout's physical path as text the record file can hold.
/// Why:
/// The place of the checkout is the second key of a record,
/// and a path that cannot be written on one line or hold no tab cannot be recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutText(checkout: string): string {
///   const canonical = realpathSync(checkout)
///   if (!canonical) throw new Error(...)
///   if (/[\t\r\n]/.test(canonical)) throw new Error(...)
///   return canonical
/// }
/// ```
fn checkout_text(checkout: &Path) -> Result<String, ToolchainError> {
    let canonical: PathBuf = match fs::canonicalize(checkout) {
        Ok(path) => path,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot resolve the checkout {} to record its allowed list: {error}",
                shown_in_a_sentence(checkout)
            )));
        }
    };
    let Some(text) = canonical.to_str() else {
        return Err(ToolchainError::failure(format!(
            "the checkout {} is not valid text, so its allowed list cannot be recorded",
            shown_in_a_sentence(&canonical)
        )));
    };
    if text.contains('\t') || text.contains('\n') || text.contains('\r') {
        return Err(ToolchainError::failure(format!(
            "the checkout {} holds a tab or a line break, so its allowed list cannot be recorded on one line",
            shown_in_a_sentence(&canonical)
        )));
    }
    return Ok(text.to_string());
}

/// What:
/// Writes the record file through its private temporary and rename,
/// making the state folder if it does not exist yet.
/// Why:
/// One step keeps a hook reading the file from seeing half of a rewritten record,
/// and the private mode keeps the record to this account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecords(file: string, records: AllowedRecord[]): void {
///   mkdirSync(dirname(file), { recursive: true })
///   writeAtomicallyWithMode(file, renderRecords(records), 0o600)
/// }
/// ```
fn write_records(
    file: &Path,
    records: &[AllowedRecord],
) -> Result<(), ToolchainError> {
    if let Some(parent) = file.parent()
        && let Err(error) = fs::create_dir_all(parent)
    {
        return Err(ToolchainError::failure(format!(
            "cannot make the state folder {} for the allowed-lists record: {error}",
            shown_in_a_sentence(parent)
        )));
    }
    let text: String = render_records(records);
    return write_atomically_with_mode(file, text.as_bytes(), Some(PRIVATE_FILE_MODE));
}

/// What:
/// Whether the record file holds this checkout with exactly this list hash.
/// Why:
/// The shell hooks ask the same question of the same file,
/// and a test asks it here before and after `allow` and `forbid`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isListAllowed(env: EnvMap, home: string, checkout: string, hash: string): boolean {
///   const file = allowedListsFile(env, home)
///   const place = checkoutText(checkout)
///   return readRecords(file).some((record) => record.hash === hash && record.checkout === place)
/// }
/// ```
pub fn is_list_allowed(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
    hash: &str,
) -> Result<bool, ToolchainError> {
    let file: PathBuf = allowed_lists_file(env, home);
    let place: String = checkout_text(checkout)?;
    for record in read_records(&file)? {
        if record.hash == hash && record.checkout == place {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
/// Records that a person allows this list at this checkout,
/// replacing any earlier record for the same checkout.
/// Why:
/// The allowed list is keyed by the hash of the list together with the place of the checkout,
/// so a changed list is asked about again and an install that wrote its own list records that new hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function allowList(env: EnvMap, home: string, checkout: string, hash: string): AllowWrite {
///   const file = allowedListsFile(env, home)
///   const place = checkoutText(checkout)
///   const records = readRecords(file)
///   const kept = records.filter((record) => record.checkout !== place)
///   const alreadyExactly = kept.length === records.length && records.some((record) => record.hash === hash)
///   if (alreadyExactly && records.filter((record) => record.checkout === place).length === 1) return { file, changed: false }
///   kept.push({ hash, checkout: place })
///   writeRecords(file, kept)
///   return { file, changed: true }
/// }
/// ```
pub fn allow_list(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
    hash: &str,
) -> Result<AllowWrite, ToolchainError> {
    let file: PathBuf = allowed_lists_file(env, home);
    let place: String = checkout_text(checkout)?;
    let records: Vec<AllowedRecord> = read_records(&file)?;
    let already_exactly: bool = records.len() == 1
        && records[0].hash == hash
        && records[0].checkout == place;
    if already_exactly {
        return Ok(AllowWrite {
            file,
            changed: false,
        });
    }
    let mut kept: Vec<AllowedRecord> = Vec::new();
    for record in records {
        if record.checkout == place {
            continue;
        }
        kept.push(record);
    }
    kept.push(AllowedRecord {
        hash: hash.to_string(),
        checkout: place,
    });
    write_records(&file, &kept)?;
    return Ok(AllowWrite {
        file,
        changed: true,
    });
}

/// What:
/// Removes every allowed record of this checkout.
/// Why:
/// `chromapm forbid` takes the allowance back whatever hash the checkout's list had when it was recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forbidList(env: EnvMap, home: string, checkout: string): ForbidWrite {
///   const file = allowedListsFile(env, home)
///   const place = checkoutText(checkout)
///   const records = readRecords(file)
///   const kept = records.filter((record) => record.checkout !== place)
///   const removed = records.length - kept.length
///   if (removed > 0) writeRecords(file, kept)
///   return { file, removed }
/// }
/// ```
pub fn forbid_list(
    env: &EnvMap,
    home: &Path,
    checkout: &Path,
) -> Result<ForbidWrite, ToolchainError> {
    let file: PathBuf = allowed_lists_file(env, home);
    let place: String = checkout_text(checkout)?;
    let records: Vec<AllowedRecord> = read_records(&file)?;
    let mut kept: Vec<AllowedRecord> = Vec::new();
    let mut removed: usize = 0;
    for record in records {
        if record.checkout == place {
            removed += 1;
            continue;
        }
        kept.push(record);
    }
    if removed > 0 {
        write_records(&file, &kept)?;
    }
    return Ok(ForbidWrite {
        file,
        removed,
    });
}
