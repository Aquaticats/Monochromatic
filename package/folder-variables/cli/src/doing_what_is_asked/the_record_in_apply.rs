//! What:
//! Reads the record from the environment and works out the lines that bring a shell to its new state.
//! Why:
//! Apply takes the old project's values back and sets the new project's values in one difference.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readRecord(): { record: Record; problem: string | undefined }
//! function linesForChanges(shell: Shell, old: Record, next: Record, after: Map<string, string | undefined>): string
//! ```

/// Import the environment lookup.
/// What:
/// `std::env::var` reads one named variable.
/// Why:
/// The record and the variables to change come from the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env[name]
/// ```
use std::env;

/// Import the ordered map and set.
/// What:
/// `BTreeMap` keeps variables in name order and `BTreeSet` gathers the names to compare.
/// Why:
/// The printed lines stay in one order so a test and a person can read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map() and new Set()
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// Import the record types and helpers.
/// What:
/// `Record`,
/// `RECORD_NAME`,
/// `parse_record` and `record_as_json` read,
/// take back and write the record.
/// Why:
/// Apply owns the difference between the old and new record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Record, RECORD_NAME, parse_record, record_as_json } from '../record_of_managed_variables';
/// ```
use crate::record_of_managed_variables::{
    RECORD_NAME,
    Record,
    parse_record,
    record_as_json,
};

/// Import the shell line writers.
/// What:
/// `Shell`,
/// `export_variable_line` and `unset_variable_line` write plain shell lines.
/// Why:
/// The shell evaluates only those lines and needs no helper functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Shell, export_variable_line, unset_variable_line } from '../shells';
/// ```
use crate::shells::{
    Shell,
    export_variable_line,
    unset_variable_line,
};

/// What:
/// The old record and the message when the record could not be read.
/// Why:
/// An unreadable record counts as empty,
/// and the terminal says so once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadRecord = { record: Record; problem: string | undefined };
/// ```
pub struct ReadRecord {
    /// The record,
    /// empty when there is none or it cannot be read.
    pub record: Record,
    /// Why the record text could not be read.
    pub problem: Option<String>,
}

/// What:
/// Reads the record from `FOLDER_VARIABLES_RECORD`.
/// Why:
/// Both apply and doctor need the values from before the project.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read_record(): ReadRecord
/// ```
pub fn read_record() -> ReadRecord {
    let text: String = match env::var(RECORD_NAME) {
        Ok(text) => text,
        Err(env::VarError::NotPresent) => {
            return ReadRecord {
                record: Record::default(),
                problem: None,
            };
        }
        Err(env::VarError::NotUnicode(_)) => {
            return ReadRecord {
                record: Record::default(),
                problem: Some(format!(
                    "{RECORD_NAME} is not text, so it is treated as empty"
                )),
            };
        }
    };
    if text.is_empty() {
        return ReadRecord {
            record: Record::default(),
            problem: Some(format!(
                "{RECORD_NAME} is empty, so it is treated as empty"
            )),
        };
    }
    return match parse_record(&text) {
        Ok(record) => ReadRecord {
            record,
            problem: None,
        },
        Err(problem) => ReadRecord {
            record: Record::default(),
            problem: Some(format!(
                "{RECORD_NAME} cannot be read ({problem}), so it is treated as empty"
            )),
        },
    };
}

/// What:
/// Takes every old record entry back from the environment.
/// Why:
/// The result is what the environment holds once the old project is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function take_back(record: Record): Map<string, string | undefined> {
///   const values = new Map();
///   for (const entry of record.entries) values.set(entry.name, Record.takeBackEntry(entry, process.env[entry.name]));
///   return values;
/// }
/// ```
pub fn take_back_values(record: &Record) -> BTreeMap<String, Option<String>> {
    let mut values: BTreeMap<String, Option<String>> = BTreeMap::new();
    for entry in &record.entries {
        values.insert(
            entry.name.clone(),
            Record::take_back_entry(entry, env::var(&entry.name).ok()),
        );
    }
    return values;
}

/// What:
/// The value a name held before the project for an insertion.
/// Why:
/// `${NAME}` uses the record's before value rather than what the previous project left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function value_before_project(record: Record, name: string): string | undefined {
///   const known = record.beforeOf(name);
///   return known && known.known ? known.value : process.env[name];
/// }
/// ```
pub fn value_before_project(
    record: &Record,
    name: &str,
) -> Option<String> {
    return match record.before_of(name) {
        Some(before) => before,
        None => env::var(name).ok(),
    };
}

/// What:
/// The shell lines that change the environment from what it is now to the new values.
/// Why:
/// Apply prints no line for a variable that already holds the value it should.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lines_for_changes(shell: Shell, oldRecord: Record, nextRecord: Record, after: Map<string, string | undefined>): string {
///   const names = new Set([...oldRecord.entries.map(e => e.name), ...nextRecord.entries.map(e => e.name)]);
///   let script = '';
///   for (const name of [...names].sort()) {
///     const now = process.env[name];
///     const wanted = after.get(name);
///     if (now !== wanted) script += wanted === undefined ? unsetVariableLine(shell, name) : exportVariableLine(shell, name, wanted);
///   }
///   const oldText = process.env.FOLDER_VARIABLES_RECORD;
///   const nextText = nextRecord.entries.length === 0 ? undefined : record_as_json(nextRecord);
///   if (oldText !== nextText) script += nextText === undefined ? unsetVariableLine(shell, RECORD_NAME) : exportVariableLine(shell, RECORD_NAME, nextText);
///   return script;
/// }
/// ```
pub fn lines_for_changes(
    shell: Shell,
    old_record: &Record,
    next_record: &Record,
    after_values: &BTreeMap<String, Option<String>>,
) -> String {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for entry in &old_record.entries {
        names.insert(entry.name.clone());
    }
    for entry in &next_record.entries {
        names.insert(entry.name.clone());
    }
    let mut script: String = String::new();
    for name in names {
        let now: Option<String> = env::var(&name).ok();
        let wanted: Option<String> = after_values.get(&name).cloned().flatten();
        if now != wanted {
            match wanted {
                Some(value) => script.push_str(&export_variable_line(shell, &name, &value)),
                None => script.push_str(&unset_variable_line(shell, &name)),
            }
        }
    }
    let old_text: Option<String> = env::var(RECORD_NAME).ok();
    let next_text: Option<String> = if next_record.entries.is_empty() {
        None
    } else {
        Some(record_as_json(next_record))
    };
    if old_text != next_text {
        match next_text {
            Some(text) => script.push_str(&export_variable_line(shell, RECORD_NAME, &text)),
            None => script.push_str(&unset_variable_line(shell, RECORD_NAME)),
        }
    }
    return script;
}
