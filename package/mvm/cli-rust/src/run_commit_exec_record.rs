//! What:
//!     Reads this computer's provider record of one machine.
//!     Tells whether it names the account a `run-commit` command ran as.
//! Why:
//!     Today's TypeScript program starts `exec` in such a machine as that user,
//!     in the run-commit checkout.
//!     This program hands the call over before asking any provider.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/exec-context.ts: runCommitCommandContextOfName
//! ```

/// Import the JSON value type a record file parses into.
/// What:
///     `Value` is one JSON value of any shape.
///     Its sibling is a typed struct deriving `Deserialize`,
/// which would refuse every other shape with its own message.
/// Why:
///     Today's record reader checks the field by hand and ignores every other field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.parse(text).
/// ```
use serde_json::Value;

/// Import clap's parsed option values of the `exec` command.
/// What:
///     `ArgMatches` holds each option's value by its id.
///     Its sibling `Command` is the declaration that parsed the words.
/// Why:
///     The name word was validated by clap,
///     and is read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: the parsed arguments object returned by the parser.
/// ```
use clap::ArgMatches;

/// Import the filesystem call that reads one record file.
/// What:
///     `std::fs::read_to_string` reads a whole file as UTF-8 text.
///     Its sibling `read` returns raw bytes.
/// Why:
///     The record file's text is parsed as JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.readFileSync(path, 'utf8').
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `PathBuf` owns a path that can be joined.
///     Its sibling `Path` is a borrowed view that cannot.
/// Why:
///     One machine's record path is built from the record folder and its name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: path.join.
/// ```
use std::path::PathBuf;

/// Import the provider-record folder reader.
/// What:
///     `provider_records_dir` answers the trimmed `MVM_PROVIDER_RECORDS_DIR` override
///     or the folder under HOME where records stand.
///     Its sibling is the record reader that validates every field.
/// Why:
///     The record this program reads is the same one today's program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::reading_provider_records::provider_records_dir;

/// Import the provider-record path name validator.
/// What:
///     `valid_record_name` answers whether today's `providerRecordPath` accepts one name.
///     Its sibling is the refusal sentence that names the bad rule.
/// Why:
///     Today's record read validates the name before joining the path,
///     so an invalid name has no record to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { providerRecordPath } from './backend/provider-record-types.ts';
/// ```
use crate::destroy_checks::valid_record_name;

/// Answers a continue call,
/// or nothing to hand the exec to today's program.
pub(crate) fn no_run_commit_record(matches: &ArgMatches) -> Option<()> {
    let name = matches.get_one::<String>("name")?;
    if record_has_run_commit_account(name.as_str()) {
        return None;
    }
    return Some(());
}

/// Accounts a `run-commit` machine's command may have run as,
/// copied from `RUN_COMMIT_ROOT_ACCOUNT` and `RUN_COMMIT_NORMAL_ACCOUNT` in
/// `package/mvm/cli/src/backend/run-commit/exec-context.ts:28` and
/// `package/mvm/cli/src/backend/run-commit/normal-user.ts:16`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUN_COMMIT_ACCOUNTS = ['root', 'ubuntu'];
/// ```
const RUN_COMMIT_ACCOUNTS: [&str; 2] = ["root", "ubuntu"];

/// Whether one machine's record on this computer names a run-commit command account.
/// What:
///     `pub(crate) fn record_has_run_commit_account(name: &str) -> bool` reads `<records_dir>/<name>.json`,
///     parses it,
///     and answers whether its `commandUser` is `root` or `ubuntu`.
///     Its sibling is today's `runCommitCommandContextOfName`.
/// Why:
///     Today's program wraps such a machine's command as the same user in its checkout.
///     This program therefore hands the call over before any provider is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordHasRunCommitAccount(name: string): boolean { const dir = providerRecordsDir(); if (dir === undefined || !validRecordName(name)) return false; try { const value = JSON.parse(readFileSync(join(dir, `${name}.json`), 'utf8')); return typeof value.commandUser === 'string' && RUN_COMMIT_ACCOUNTS.includes(value.commandUser); } catch { return false; } }
/// ```
pub(crate) fn record_has_run_commit_account(name: &str) -> bool {
    // What: whether the name today's record path accepts.
    // Why:  an invalid name has no record to read and stays with this program.
    if !valid_record_name(name) {
        return false;
    }
    // What: the folder records stand in, or nothing when HOME names none.
    // Why:  without a folder there is no record to read.
    let Some(records_dir) = provider_records_dir() else {
        return false;
    };
    // What: the record file's path.
    // Why:  today's store keeps one `<name>.json` per machine name.
    let path: PathBuf = records_dir.join(format!("{name}.json"));
    // What: the record file's text, or no record when it cannot be read.
    // Why:  today's `read` turns every read failure into no record.
    let Ok(text) = fs::read_to_string(path.as_path()) else {
        return false;
    };
    // What: the parsed JSON value, or no record when it is not JSON.
    // Why:  today's `read` parses the text as JSON.
    let Ok(value) = serde_json::from_str::<Value>(text.as_str()) else {
        return false;
    };
    // What: the record object's `commandUser` text, or no account when absent.
    // Why:  only a record that names an account changes how `exec` runs.
    let Some(user) = value.get("commandUser").and_then(Value::as_str) else {
        return false;
    };
    // What: whether the named account is one a run-commit command uses.
    // Why:  any other value is not a run-commit command account.
    return RUN_COMMIT_ACCOUNTS.contains(&user);
}
