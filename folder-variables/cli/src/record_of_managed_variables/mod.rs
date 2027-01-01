//! What:
//! The record that travels in `FOLDER_VARIABLES_RECORD` between a shell and its children.
//! Why:
//! A shell inside another one inherits the variables of the project and this record,
//! so the program can take the project's values back there too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Record = { entries: RecordEntry[] };
//! type RecordEntry = { name: string; hadBefore: boolean; before: string; mode: RecordMode };
//! ```

/// The module that reads and writes the record as JSON.
pub mod encoding_and_decoding;

/// The module that removes what a project appended from a value.
pub mod taking_an_append_back;

/// Import the record entry type.
/// What:
/// `RecordEntry` is one variable the project set or appended to.
/// Why:
/// Apply takes the old entries back and writes the new ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RecordEntry } from './record_of_managed_variables';
/// ```
pub use self::encoding_and_decoding::{
    parse_record,
    record_as_json,
};

/// The name of the exported variable that holds the record.
pub const RECORD_NAME: &str = "FOLDER_VARIABLES_RECORD";

/// What:
/// What kind of change a project made to one variable.
/// Why:
/// A set value is restored only when the person did not change it,
/// and an appended text is taken out of the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordMode = { kind: 'set'; value: string } | { kind: 'append'; text: string; separator: string; value: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecordMode {
    /// The project set the variable to this value.
    Set {
        /// The value the project set.
        value: String,
    },
    /// The project put this text behind what was there.
    Append {
        /// The text the project appended,
        /// after inserting variables.
        text: String,
        /// The separator between the old value and the text.
        separator: String,
        /// The whole value the project made of it.
        value: String,
    },
}

/// What:
/// One variable the previous project changed.
/// Why:
/// The before value lets the program restore it and lets `${NAME}` mean what it was before the project.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordEntry = { name: string; hadBefore: boolean; before: string; mode: RecordMode };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordEntry {
    /// The variable name.
    pub name: String,
    /// Whether the variable was set before the project.
    pub had_before: bool,
    /// What the variable held before the project,
    /// when it was set.
    pub before: String,
    /// What the project did to it.
    pub mode: RecordMode,
}

/// What:
/// The record of everything one project changed.
/// Why:
/// Apply reads it from the environment and answers with the new record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Record = { entries: RecordEntry[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Record {
    /// The variables the project manages.
    pub entries: Vec<RecordEntry>,
}

/// What:
/// Helpers that answer from the record what a name held before and what it holds after taking back.
/// Why:
/// Apply and doctor read the record through these helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Record { beforeOf(name: string): { known: boolean; value?: string } | undefined; static takeBackEntry(entry: RecordEntry, current?: string): string | undefined }
/// ```
impl Record {
    /// What:
    /// What a name held before the project,
    /// when the record knows the name.
    /// Why:
    /// A value that inserts `${NAME}` uses the value from before the project,
    /// not the value the previous project left in the environment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function beforeOf(record: Record, name: string): { known: boolean; value: string | undefined }
    /// ```
    pub fn before_of(
        &self,
        name: &str,
    ) -> Option<Option<String>> {
        for entry in &self.entries {
            if entry.name == name {
                if entry.had_before {
                    return Some(Some(entry.before.clone()));
                }
                return Some(None);
            }
        }
        return None;
    }

    /// What:
    /// The value a name has after the old project is taken back.
    /// Why:
    /// A variable the person changed meanwhile keeps the person's value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function takeBack(entry: RecordEntry, current: string | undefined): string | undefined
    /// ```
    pub fn take_back_entry(
        entry: &RecordEntry,
        current: Option<String>,
    ) -> Option<String> {
        return match &entry.mode {
            RecordMode::Set {
                value,
            } => {
                if current.as_deref() == Some(value.as_str()) {
                    if entry.had_before {
                        Some(entry.before.clone())
                    } else {
                        None
                    }
                } else {
                    current
                }
            }
            RecordMode::Append {
                text,
                separator,
                value,
            } => {
                // What: nobody touched the variable since the project appended to it.
                // Why: then what was there before is known letter by letter,
                //  and nothing has to be looked for.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (current === entry.value) return entry.hadBefore ? entry.before : undefined;
                // ```
                if current.as_deref() == Some(value.as_str()) {
                    return entry.had_before.then(|| return entry.before.clone());
                }
                let current_text: String = current?;
                let outcome: Option<String> =
                    taking_an_append_back::remove_appended_text(&current_text, text, separator);
                let Some(rest) = outcome else {
                    return Some(current_text);
                };
                if rest.is_empty() {
                    if entry.had_before {
                        Some(entry.before.clone())
                    } else {
                        None
                    }
                } else {
                    Some(rest)
                }
            }
        };
    }
}
