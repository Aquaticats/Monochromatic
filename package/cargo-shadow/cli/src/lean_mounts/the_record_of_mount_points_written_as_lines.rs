//! What:
//! The text a pass writes into the record of mount points:
//! its header,
//! one line a folder with its comments,
//! and the line that says the record is whole,
//! with the reason a folder cannot stand on one line.
//! Why:
//! Writing the record is one job and reading it back is another,
//! and each is read on its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const whyNotOneLine = (point: string): string | undefined
//! export const recordText = (points: Set<string>, observations: Map<string, string>, pools: Map<string, string>): string
//! ```

/// Import the ordered map and set the record is written from.
///
/// What:
///     `BTreeSet` is a set and `BTreeMap` a map,
///     both kept in the order of their keys;
///     their siblings `HashSet` and `HashMap` keep no order.
/// Why:
///     The same mount points give the same text on every pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const points = new Set<string>(sorted)
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the borrowed and owned path types a mount point is.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     a `String` sibling would have to be valid UTF-8,
///     which a folder name need not be.
/// Why:
///     Each mount point is written as the file system spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the two line shapes and the closing line the reader shares.
///
/// What:
///     `super` is the module that declares this one,
///     the record itself,
///     which reads the same three texts back.
/// Why:
///     A line written with other words than the reader looks for would name nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MOUNT_LINE_PREFIX, POOL_LINE_PREFIX, RECORD_END } from './remembered_mount_points.ts'
/// ```
use super::{
    MOUNT_LINE_PREFIX,
    POOL_LINE_PREFIX,
    RECORD_END,
};

/// The first line of the record,
/// so a file of another shape is not read as this one.
const HEADER: &str =
    "# the mount points a pass of cargo-shadow has seen a file system mounted at, one to a line";

/// What:
/// `fn why_not_one_line(point: &Path) -> Option<&'static str>` is the reason a folder cannot stand on one line of the record,
/// and nothing when it can.
/// Why:
/// One mount point is one line,
/// and three shapes of a path break that:
/// a line feed ends the line the path is on,
/// so the reader keeps the part before it as another folder and drops the rest;
/// a carriage return before the line feed is what the reader of a line takes for the end of the line
/// (`str::lines`),
/// so a folder whose own last character is one loses it;
/// and a name that is not valid UTF-8 cannot be written into a file of text at all,
/// because a lossy copy would name a different folder.
/// None can be written as itself and read back,
/// and no escape is a folder `0.1.5-alpha.29` still reads:
/// that release reads an escaped line as a folder whose name holds the escape,
/// which is a folder no pass saw mounted.
/// So such a folder is left out of the record,
/// and the pass says so in one line,
/// with the path written so that the very character it cannot hold is not in that line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whyNotOneLine = (point: string): string | undefined => { if (point.includes('\n')) return 'holds a line feed'; if (point.endsWith('\r')) return 'ends with a carriage return'; return undefined }
/// ```
pub(super) fn why_not_one_line(point: &Path) -> Option<&'static str> {
    // What: `named` is the folder as text, and a name that is not valid UTF-8 answers its own reason here.
    // Why: a record of text cannot hold such a name,
    // and the writer that left it out without a word would drop a mount point no pass could be told about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = point as string; if (named === undefined) return 'is not valid UTF-8, so no line of text can hold it'
    // ```
    let Some(named): Option<&str> = point.to_str() else {
        return Some("is not valid UTF-8, so no line of text can hold it");
    };
    // What: `named.contains('\n')` is whether the path holds a line feed anywhere.
    // Why: that character is where the reader ends the line, whatever stands after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (named.includes('\n')) return 'holds a line feed'
    // ```
    if named.contains('\n') {
        return Some("holds a line feed");
    }
    // What: `named.ends_with('\r')` is whether the path's own last character is a carriage return.
    // Why: the reader of a text takes a carriage return before a line feed for part of the line's end, so that character is
    // lost from the folder it belongs to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (named.endsWith('\r')) return 'ends with a carriage return'
    // ```
    if named.ends_with('\r') {
        return Some("ends with a carriage return");
    }
    // What: `None` is the absent variant of `Option`, and the tail expression, so a folder that can be one line answers nothing.
    // Why: the caller writes every folder that answers nothing.
    return None;
}

/// What:
/// `fn record_text(points: &BTreeSet<PathBuf>) -> String` is the record's whole text for these mount points.
/// Why:
/// The header says what the file is,
/// one line holds one mount point,
/// the last line says every line above it was written in one pass,
/// and a path that is not valid UTF-8 is left out because a lossy copy would name a different folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordText = (points: Set<string>): string => [HEADER, ...[...points].sort().filter((p) => isWellFormed(p)).map((p) => `${MOUNT_LINE_PREFIX}${p}`), RECORD_END, ''].join('\n');
/// ```
pub(super) fn record_text(
    points: &BTreeSet<PathBuf>,
    observations: &BTreeMap<PathBuf, String>,
    pools: &BTreeMap<PathBuf, String>,
) -> String {
    // What: `text` is the file's text, opened with the header line.
    // Why: a person who opens the file reads what it is before the mount points.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = `${HEADER}\n`
    // ```
    let mut text: String = format!("{HEADER}\n");
    for point in points {
        // What: `why_not_one_line` is the reason this folder cannot stand on one line of the file, or nothing when it can.
        // Why: a line is a folder, and a folder the reader would cut is a folder no pass saw a file system mounted at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const why = whyNotOneLine(point)
        // ```
        if why_not_one_line(point).is_some() {
            continue;
        }
        if let Some(named) = point.to_str() {
            text.push_str(&format!("{MOUNT_LINE_PREFIX}{named}\n"));
            if let Some(observation) = observations.get(point) {
                text.push_str(&format!("# {observation}\n"));
            }
            // The pool comment comes after the observation, which its reader looks for directly below the mount line.
            if let Some(pool) = pools.get(point) {
                text.push_str(&format!("{POOL_LINE_PREFIX}{pool}\n"));
            }
        }
    }
    // What: `RECORD_END` is the line a reader of this version requires at the end of the file.
    // Why: a write that stops inside or between the lines above leaves a text that does not end with it, and a record
    // an older release wrote carries no such line, so the one place the two differ is here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text += `${RECORD_END}\n`
    // ```
    text.push_str(&format!("{RECORD_END}\n"));
    return text;
}
