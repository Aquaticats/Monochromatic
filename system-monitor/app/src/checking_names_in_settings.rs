//! What:
//!     Finds names in the settings file that contradict each other.
//! Why:
//!     A graph can only be in one place.
//!     Each value can be right by itself while two of them together are not.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const checkNames = ({ mentions, madeOf }: Args): void => ...;
//! ```

/// Whether a name is that of a merged graph.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMerged } from './names_of_graphs.ts';
/// ```
use crate::names_of_graphs::is_merged;
/// A sentence with a line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistake } from './reading_jsonc_values.ts';
/// ```
use crate::reading_jsonc_values::mistake;
/// What:
///     `HashMap` finds a value by its key and `HashSet` remembers which values it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map` and `Set`.
/// ```
use std::collections::{
    HashMap,
    HashSet,
};

/// A name with the line it is in.
pub type Mention = (String, usize);

/// What:
///     A merged graph:
///     its name,
///     and the names of the graphs in it.
pub type Merged = (Mention, Vec<Mention>);

/// Every merged graph that is named has to be described.
fn check_merged_graphs_exist<'a>(
    mentions: impl IntoIterator<Item = &'a Mention>,
    described: &HashSet<&String>,
) -> Result<(), String> {
    for (name, line) in mentions {
        if is_merged(name) && !described.contains(name) {
            return Err(mistake(
                *line,
                &format!("There is no \"{name}\" in \"graphs\"."),
            ));
        }
    }
    return Ok(());
}

/// What:
///     Follows each merged graph outwards to the one it is part of,
///     and so on.
///     One that comes back to where it began would be inside of itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkNoneIsInsideItself = ({ merged, wholeOf }: Args): void => ...;
/// ```
fn check_none_is_inside_itself(
    merged: &[Merged],
    whole_of: &HashMap<&String, &String>,
) -> Result<(), String> {
    // Graphs from which the way outwards has an end. No graph is walked through twice.
    let mut fine: HashSet<&String> = HashSet::new();
    for ((name, line), _parts) in merged {
        let mut way: HashSet<&String> = HashSet::new();
        let mut next: Option<&String> = Some(name);
        while let Some(current) = next {
            if fine.contains(current) {
                break;
            }
            if !way.insert(current) {
                return Err(mistake(*line, &format!("\"{name}\" is made of itself.")));
            }
            next = whole_of.get(current).copied();
        }
        fine.extend(way);
    }
    return Ok(());
}

/// What:
///     Checks all names together.
///     `mentions` are the names in the lists,
///     `merged` the merged graphs.
///     The error is a sentence for the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkNames = ({ mentions, merged }: Args): void => ...;
/// ```
pub fn check_names(
    mentions: &[Mention],
    merged: &[Merged],
) -> Result<(), String> {
    let mut described: HashSet<&String> = HashSet::new();
    for ((name, _line), _parts) in merged {
        described.insert(name);
    }
    check_merged_graphs_exist(mentions, &described)?;
    let mut whole_of: HashMap<&String, &String> = HashMap::new();
    for ((whole, _line), parts) in merged {
        check_merged_graphs_exist(parts, &described)?;
        for (part, line) in parts {
            if whole_of.insert(part, whole).is_some() {
                return Err(mistake(
                    *line,
                    &format!("\"{part}\" is in two merged graphs."),
                ));
            }
        }
    }
    return check_none_is_inside_itself(merged, &whole_of);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "checking_names_in_settings_tests.rs"]
mod tests;
