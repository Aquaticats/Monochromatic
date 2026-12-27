//! What:
//! Decides one project variable against the person's allowed entries.
//! Why:
//! One complete entry must fit the name,
//! one value and the real project folder,
//! and a sensitive name must be written letter by letter.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Decision = { kind: 'set'; entry: number } | { kind: 'not allowed'; reason: string };
//! ```

/// Import the allowed entry type.
/// What:
/// `AllowedEntry` holds the name,
/// value and folder patterns of one entry.
/// Why:
/// The decision only looks at those three lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AllowedEntry } from '../reading_the_texts/the_allowed_file';
/// ```
use crate::reading_the_texts::the_allowed_file::AllowedEntry;

/// Import the sensitive name checks.
/// What:
/// `what_it_is`,
/// `names_it_letter_by_letter` and `Door` say which names need a literal pattern.
/// Why:
/// Wildcards must not open a door that runs code or leads a connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Door, names_it_letter_by_letter, what_it_is } from '../names_with_extra_power';
/// ```
use crate::names_with_extra_power::{
    Door,
    is_a_shell_name,
    names_it_letter_by_letter,
    what_it_is,
};

/// What:
/// What the decision is about one variable.
/// Why:
/// Doctor words each kind differently and the hook only sets the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decision = { kind: 'set'; entry: number } | { kind: 'path' } | { kind: 'bad name' } | { kind: 'sensitive'; door: Door; what: string } | { kind: 'other folder'; entry: number } | { kind: 'not allowed' };
/// ```
#[derive(Clone, Debug)]
pub enum Decision {
    /// One entry fit the name,
    /// value and folder.
    Set {
        /// The entry's number,
        /// counted from 1.
        entry: usize,
    },
    /// PATH is never set;
    /// chromapm adds folders.
    Path,
    /// The name cannot be a shell variable.
    BadName,
    /// A sensitive name needs a literal name pattern,
    /// which no fitting entry had.
    Sensitive {
        /// Which door a wildcard would open.
        door: Door,
        /// What the name would do.
        what: &'static str,
    },
    /// An entry allows this value for this name,
    /// but only in other folders.
    OtherFolder {
        /// The entry that allows it elsewhere,
        /// counted from 1.
        entry: usize,
    },
    /// No entry allows this name and value here.
    NotAllowed,
}

/// What:
/// One entry that fits the name and the folder here,
/// with its value patterns.
/// Why:
/// Doctor shows which values a name may have here and which entry allows each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AllowedHere = { entry: number; values: string[] };
/// ```
#[derive(Clone, Debug)]
pub struct AllowedHere {
    /// The entry's number,
    /// counted from 1.
    pub entry: usize,
    /// The value patterns of the entry,
    /// as written.
    pub values: Vec<String>,
}

/// What:
/// The outcome of deciding one variable.
/// Why:
/// The hook needs the decision,
/// and doctor needs the entries that fit the name and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DecisionResult = { decision: Decision; allowedHere: AllowedHere[] };
/// ```
#[derive(Clone, Debug)]
pub struct DecisionResult {
    /// What the rules decide.
    pub decision: Decision,
    /// The entries that fit the name and the current folder.
    pub allowed_here: Vec<AllowedHere>,
}

/// What:
/// Decides one variable against all allowed entries.
/// Why:
/// Entries add up,
/// so the first complete fit sets the variable,
/// and all fits are kept for doctor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decideOne(name: string, value: string, allowed: AllowedEntry[], folder: string): DecisionResult
/// ```
pub fn decide_one(
    name: &str,
    value: &str,
    allowed: &[AllowedEntry],
    folder: &str,
) -> DecisionResult {
    if !is_a_shell_name(name) {
        return DecisionResult {
            decision: Decision::BadName,
            allowed_here: Vec::new(),
        };
    }
    if name == "PATH" {
        return DecisionResult {
            decision: Decision::Path,
            allowed_here: Vec::new(),
        };
    }
    let sensitive = what_it_is(name);
    let mut allowed_here: Vec<AllowedHere> = Vec::new();
    let mut set_entry: Option<usize> = None;
    let mut other_entry: Option<usize> = None;
    let mut wildcard_fit: bool = false;
    for entry in allowed {
        let raw_name_fits: bool = entry.names.iter().any(|pattern| return pattern.fits(name));
        let literal_name_fits: bool = entry
            .names
            .iter()
            .any(|pattern| return names_it_letter_by_letter(pattern, name));
        let name_fits: bool = match sensitive {
            Some(_) => literal_name_fits,
            None => raw_name_fits,
        };
        let value_fits: bool = entry
            .values
            .iter()
            .any(|pattern| return pattern.fits(value));
        let folder_fits: bool = entry
            .folders
            .iter()
            .any(|pattern| return pattern.fits(folder));
        if name_fits && folder_fits {
            allowed_here.push(AllowedHere {
                entry: entry.index,
                values: entry
                    .values
                    .iter()
                    .map(|pattern| return pattern.written().to_owned())
                    .collect(),
            });
        }
        if raw_name_fits && value_fits && folder_fits && !name_fits {
            wildcard_fit = true;
        }
        if name_fits && value_fits && folder_fits && set_entry.is_none() {
            set_entry = Some(entry.index);
        }
        if name_fits && value_fits && !folder_fits && other_entry.is_none() {
            other_entry = Some(entry.index);
        }
    }
    let decision: Decision = if let Some(entry) = set_entry {
        Decision::Set {
            entry,
        }
    } else if let Some((door, what)) = sensitive
        && wildcard_fit
    {
        Decision::Sensitive {
            door,
            what,
        }
    } else if let Some(entry) = other_entry {
        Decision::OtherFolder {
            entry,
        }
    } else {
        Decision::NotAllowed
    };
    return DecisionResult {
        decision,
        allowed_here,
    };
}
