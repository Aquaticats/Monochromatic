//! What:
//! Works out the finished text of every string a rule uses.
//! Why:
//! Strings can use each other across files,
//! and a pattern can only be compiled from finished text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function joinString(form: WrittenText, strings: NamedStrings, mistakes: Mistake[]): string | undefined;
//! ```

/// Import the lookup table.
/// What:
/// `HashMap` is the standard table of Rust that finds a value by its key.
/// Unlike a TS `Map` it forgets in which order things were added;
/// its sibling `BTreeMap` keeps the keys sorted.
/// Why:
/// Strings use each other by name,
/// and the list of them only knows positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const positions = new Map<string, number>();
/// ```
use std::collections::HashMap;

/// Import the cell that can be changed while it is only lent.
/// What:
/// `RefCell` holds a value that may be changed through a loan that normally only allows looking.
/// It checks while the program runs that nobody looks at the value at the same moment.
/// Why:
/// The texts are worked out while rules are made ready,
/// and everything there only looks at the strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a TS object can always be changed.
/// ```
use std::cell::RefCell;

/// What:
/// Something wrong in a rule file,
/// and where.
/// Why:
/// A name that is taken or that nothing has is added to the mistakes of all files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mistake } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Mistake;

/// What:
/// A rule or string and the file it is in.
/// Why:
/// A text is joined for a rule or for another string,
/// and a missing name is reported there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Part } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::Part;

/// What:
/// A function that makes a mistake out of a place and a text.
/// Why:
/// Such a name is reported where it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mistakeIn } from '../reading_rule_files/mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::mistake_in;

/// What:
/// A string as a rule may write it:
/// plain,
/// by name,
/// or joined from pieces.
/// Why:
/// Joining a string means walking through this and collecting the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WrittenText } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::WrittenText;

/// What:
/// A text that is made from others.
/// Why:
/// Only such a text has to be looked into.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TextByParts } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::TextByParts;

/// What:
/// Import a shape that rule files use:
/// a text or an object.
/// Why:
/// A text in a rule is usually written out and only sometimes put together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsoncTextOr<T> = string | T;
/// ```
use monochromatic_jsonc_edit::JsoncTextOr;

/// What:
/// One named string as it was written.
/// Why:
/// The named strings of all files arrive as a list of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StringInFile } from '../reading_rule_files/rules_as_written.ts';
/// ```
use crate::reading_rule_files::rules_as_written::StringInFile;

/// What:
/// A function that adds a mistake to a list unless it is there already.
/// Why:
/// A string that several rules use is joined for each of them,
/// and what is wrong in it should be reported once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pushUnique } from './listing_mistakes_once.ts';
/// ```
use crate::preparing_rules::listing_mistakes_once::push_unique;

/// What:
/// Every named string of all files,
/// with a table to find one by its name.
/// Why:
/// The list and the table only make sense together,
/// so they are passed on as one thing.
pub(crate) struct NamedStrings {
    /// The strings as they were written.
    pub(crate) list: Vec<StringInFile>,
    /// Where each name is in the list.
    pub(crate) positions: HashMap<String, usize>,
    /// The finished text of each string that was asked for,
    /// by its position;
    /// `None` inside means that it has no usable text.
    finished: RefCell<HashMap<usize, Option<String>>>,
}

/// What:
/// Gives each name to the first string that has it and reports the others.
/// Why:
/// Strings that share a name would make every use of it unclear.
pub(crate) fn register_strings(
    strings: Vec<StringInFile>,
    mistakes: &mut Vec<Mistake>,
) -> NamedStrings {
    let mut named: NamedStrings = NamedStrings {
        list: Vec::new(),
        positions: HashMap::new(),
        finished: RefCell::new(HashMap::new()),
    };
    for definition in strings {
        if named.positions.contains_key(&definition.name) {
            push_unique(
                mistakes,
                mistake_in(
                    &definition.part,
                    format!("string name \"{}\" is already taken", definition.name),
                ),
            );
            continue;
        }
        // What:
        // `clone` copies the name,
        // and `push` then moves the whole string into the list.
        // Why:
        // The table and the list each own their text,
        // because neither may depend on the other staying as it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // named.positions.set(definition.name, named.list.length);
        // named.list.push(definition);
        // ```
        named
            .positions
            .insert(definition.name.clone(), named.list.len());
        named.list.push(definition);
    }
    return named;
}

/// What:
/// Gives the finished text of a string,
/// or `None` when a part of it cannot be had.
/// Why:
/// Strings in a circle were turned off before this is called,
/// so following names always comes to an end.
pub(crate) fn join_string(
    written: &WrittenText,
    part: &Part,
    strings: &NamedStrings,
    mistakes: &mut Vec<Mistake>,
) -> Option<String> {
    // What:
    // `match` picks the case for the way the text is written and takes out what it holds.
    // Why:
    // Each way has its own path to the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof written === 'string') return written;
    // if ('string' in written) return joinNamed(written);
    // return joinPieces(written.concat);
    // ```
    match written {
        JsoncTextOr::Text(text) => return Some(text.clone()),
        JsoncTextOr::Object(TextByParts::Name(name)) => {
            // What:
            // `let Some(...) = ... else` takes the position out when there is one,
            // and runs the block when there is none.
            // Why:
            // Nothing can stand in for a text that nobody wrote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const position = strings.positions.get(name);
            // if (position === undefined) { pushUnique(mistakes, /* ... */); return undefined; }
            // ```
            let Some(position) = strings.positions.get(name) else {
                push_unique(
                    mistakes,
                    mistake_in(part, format!("string \"{name}\" is not defined")),
                );
                return None;
            };
            let definition: &StringInFile = &strings.list[*position];
            // What:
            // `borrow()` looks into the cell,
            // and `cloned()` copies what is found,
            // so the cell is free again at once.
            // Why:
            // A string that others are joined from would be joined again for each of them,
            // and for each of those in turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (strings.finished.has(position)) return strings.finished.get(position);
            // ```
            let known: Option<Option<String>> = strings.finished.borrow().get(position).cloned();
            if let Some(text) = known {
                return text;
            }
            // What is wrong with a string that has no text was reported already.
            let text: Option<String> = match &definition.text {
                Some(used) => join_string(used, &definition.part, strings, mistakes),
                None => None,
            };
            strings
                .finished
                .borrow_mut()
                .insert(*position, text.clone());
            return text;
        }
        JsoncTextOr::Object(TextByParts::Pieces(pieces)) => {
            let mut joined: Option<String> = Some(String::new());
            for piece in pieces {
                let text: Option<String> = join_string(piece, part, strings, mistakes);
                // What:
                // `zip` gives a pair when both are there and `None` otherwise,
                // and `map` works on the pair.
                // Why:
                // One missing piece spoils the text,
                // but the pieces behind it are still looked at,
                // so all their mistakes are reported at once.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // joined = joined === undefined || text === undefined ? undefined : joined + text;
                // ```
                joined = joined
                    .zip(text)
                    .map(|(before, piece_text)| return before + &piece_text);
            }
            return joined;
        }
    }
}
