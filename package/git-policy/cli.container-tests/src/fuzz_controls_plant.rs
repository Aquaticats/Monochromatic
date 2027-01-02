//! What:
//!  Planted defect records and the exact text-edit rules the planted controls apply.
//! Why:
//!  A plant names one crate and one module file and edits text that must occur exactly once,
//!  so a stale needle refuses instead of editing the wrong place or nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { type Plant, plants } from './planted-table.ts';
//! // planted({ plant, file, original });
//! ```

/// What:
///  `Serialize` lets the captured and ported plant records compare as the same JSON values and
///  lets planted observations write their result artifact with field order kept.
///  Its sibling `Deserialize` is not needed because the fixture readers use `serde_json::Value`.
/// Why:
///  The results document records each plant's edits in the captured field order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(record)
/// ```
use serde::Serialize;
/// What:
///  `fmt` supplies `Display` and `Formatter` for the refusal sentence.
/// Why:
///  The TypeScript error message names the plant,
///  match count and file text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
use std::fmt;

/// What:
///  `WRAPPER_CRATE` is the package folder of `package/git-policy/cli`,
///  the crate most planted defects edit.
///  Its sibling `DEPENDENT_VERSION_CRATE` names the other planted crate.
/// Why:
///  The table,
///  markdown and dependent-version modules all name this same package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRAPPER_CRATE = 'package/git-policy/cli';
/// ```
pub const WRAPPER_CRATE: &str = "package/git-policy/cli";
/// What:
///  `DEPENDENT_VERSION_CRATE` is the package folder of the dependent-version planner crate.
/// Why:
///  The three dependent-version plants edit files declared by that crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEPENDENT_VERSION_CRATE = 'package/dependent-version-bump-check/core-rust';
/// ```
pub const DEPENDENT_VERSION_CRATE: &str = "package/dependent-version-bump-check/core-rust";
/// What:
///  `STARTING_AND_WATCHING_PROGRAMS_CRATE` is the package folder of the crate
///  that reads when a process started.
/// Why:
///  The wrapper uses these readers but no longer holds them,
///  so the two plants about a start time edit this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARTING_AND_WATCHING_PROGRAMS_CRATE = 'package/starting-and-watching-programs/core-rust';
/// ```
pub const STARTING_AND_WATCHING_PROGRAMS_CRATE: &str =
    "package/starting-and-watching-programs/core-rust";
/// What:
///  `WAITS_LOGS_AND_CHECKSUMS_CRATE` is the package folder of the crate
///  that holds the waits,
///  logs,
///  names and checksums.
/// Why:
///  The wrapper uses its readers but no longer holds them,
///  so the plant about a worktree copy owner edits this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAITS_LOGS_AND_CHECKSUMS_CRATE = 'package/waits-logs-and-checksums/core-rust';
/// ```
pub const WAITS_LOGS_AND_CHECKSUMS_CRATE: &str = "package/waits-logs-and-checksums/core-rust";

/// What:
///  `PlantEdit` holds one source text to find and the replacement text.
///  Both fields are `&'static str`,
///  borrowed from the static table instead of an owned `String`,
///  because every table row lives for the whole program.
/// Why:
///  The table stays a constant and a failed match still reports the same text in its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantEdit = { readonly from: string; readonly to: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct PlantEdit {
    /// The exact text that must occur once.
    pub from: &'static str,
    /// The text that replaces that one occurrence.
    pub to: &'static str,
}

/// What:
///  `Plant` holds one defect's name,
///  the crate folder that declares its file,
///  the module's file name without `.rs` and its ordered edits.
///  Its crate field uses `crate_name` because `crate` is a Rust keyword,
///  and serde renames it back to the captured JSON key `crate`.
/// Why:
///  The planted runner finds the one source file by crate and module and applies edits in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Plant = {
///   readonly name: string;
///   readonly crate: string;
///   readonly module: string;
///   readonly edits: readonly PlantEdit[];
/// };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Plant {
    /// The defect name printed in observations and errors.
    pub name: &'static str,
    /// The package folder that declares the edited file.
    #[serde(rename = "crate")]
    pub crate_name: &'static str,
    /// The source file's own name without `.rs`.
    pub module: &'static str,
    /// The ordered edits,
    /// each of which must match exactly once.
    pub edits: &'static [PlantEdit],
}

/// What:
///  `PlantedEditError` is the typed refusal when a plant edit matches zero,
///  several or a negative split count of occurrences.
///  The count is `i64` because JavaScript's split of an empty separator on empty text gives `-1`,
///  while a small `u64` cannot hold that answer.
/// Why:
///  Callers inspect the count and plant while the sentence stays equal to TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedEditError = {
///   kind: 'matches-wrong-count';
///   plantName: string;
///   file: string;
///   occurrences: number;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PlantedEditError {
    /// The edit's text did not occur exactly once.
    MatchesWrongCount {
        /// Plant name quoted in the refusal.
        plant_name: String,
        /// File named in the refusal.
        file: String,
        /// Count JavaScript's split reported minus one.
        occurrences: i64,
    },
}

/// What:
///  `impl PlantedEditError` names a refused plant edit `NativeVerificationError` and builds its sentence.
/// Why:
///  the captured run prints that class name and the occurrence-count sentence for a plant whose text
///  did not stand exactly once in its file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.name; error.message;
/// ```
impl PlantedEditError {
    /// What:
    ///  Return `NativeVerificationError`,
    ///  the TypeScript error class name.
    /// Why:
    ///  The capture checks the error name beside its message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'NativeVerificationError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "NativeVerificationError";
    }
}

/// What:
///  `impl Display for PlantedEditError` writes the exact TypeScript refusal sentence naming the plant,
///  the file and how many times the text stood.
/// Why:
///  the captured output compares this sentence word for word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.message;
/// ```
impl fmt::Display for PlantedEditError {
    /// What:
    ///  Write the exact TypeScript refusal sentence.
    /// Why:
    ///  Captured rejection cases compare the whole sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// override toString(): string { return this.message; }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // What: Match the one refusal kind to its sentence.
        // Why:  The message quotes the plant name, count and file text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `Planted control "${plantName}" matches ${occurrences} times in ${file}; it must match exactly once.`;
        // ```
        match self {
            PlantedEditError::MatchesWrongCount {
                plant_name,
                file,
                occurrences,
            } => {
                return write!(
                    formatter,
                    "Planted control \"{plant_name}\" matches {occurrences} times in {file}; it must match exactly once."
                );
            }
        }
    }
}

/// What:
///  `impl Error for PlantedEditError` makes the plant edit refusal a standard Rust error so `?` accepts it.
/// Why:
///  applying a plant's edits answers `Result<_, PlantedEditError>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeVerificationError extends Error {}
/// ```
impl std::error::Error for PlantedEditError {}

/// What:
///  `split_occurrences` counts the pieces JavaScript's `text.split(from).length - 1` counts.
///  The count uses UTF-16 code units for an empty separator and non-overlapping matches otherwise.
///  Its sibling `matches` would count overlapping matches differently.
/// Why:
///  The planted refusal reports the exact occurrence count,
///  including the negative count JavaScript gives for empty text split by an empty separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitOccurrences(text: string, from: string): number {
///   return text.split(from).length - 1;
/// }
/// ```
fn split_occurrences(
    text: &str,
    from: &str,
) -> i64 {
    // What: An empty separator splits between every UTF-16 code unit.
    // Why:  JavaScript counts UTF-16 units, not UTF-8 bytes or scalar values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (from === '') return text.split('').length - 1;
    // ```
    if from.is_empty() {
        // What: `units` counts the text's UTF-16 code units.
        // Why:  The count matches JavaScript string length for non-ASCII text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const units = text.length;
        // ```
        let units: usize = text.encode_utf16().count();
        // What: Return the JavaScript split occurrences count.
        // Why:  An empty text gives -1 rather than 0 in JavaScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return units - 1;
        // ```
        return (units as i64) - 1;
    }
    // What: `count` accumulates non-overlapping separator matches.
    // Why:  JavaScript split consumes each separator before scanning again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let count = 0;
    // ```
    let mut count: i64 = 0;
    // What: `offset` is the byte index where the next search begins.
    // Why:  Advancing past each match keeps the scan linear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let offset = 0;
    // ```
    let mut offset: usize = 0;
    // What: Scan while bytes remain for a possible match.
    // Why:  Each found separator moves the start forward by its full width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (offset <= text.length) { ... }
    // ```
    while offset <= text.len() {
        // What: `remaining` borrows the unscanned suffix.
        // Why:  Index lookup returns an offset relative to this suffix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remaining = text.slice(offset);
        // ```
        let remaining: &str = &text[offset..];
        // What: Match the next separator position.
        // Why:  No match ends the scan; a match advances past it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = remaining.indexOf(from);
        // ```
        match remaining.find(from) {
            Some(index) => {
                // What: One separator occurrence was found.
                // Why:  The split occurrence count rises by one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // count += 1;
                // ```
                count += 1;
                // What: Move the scan past this whole match.
                // Why:  The next search must not overlap it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // offset += index + from.length;
                // ```
                offset += index + from.len();
            }
            None => {
                // What: Stop the scan when no further separator exists.
                // Why:  The count is complete.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // break;
                // ```
                break;
            }
        }
    }
    // What: Return the non-overlapping occurrence count.
    // Why:  The refusal compares this number against one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return count;
    // ```
    return count;
}

/// What:
///  `replacement_text` expands a JavaScript replacement string for one match.
///  It handles `$$`,
///  `$&`,
///  ``$` `` and `$'` and leaves other dollar spellings literal.
///  Its sibling a plain insertion would keep those markers unexpanded.
/// Why:
///  TypeScript calls `text.replace(from, to)`,
///  which expands those four patterns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replacementText(to: string, matched: string, prefix: string, suffix: string): string {
///   return to.replace(/\$\$|\$&|\$`|\$'/g, ...);
/// }
/// ```
fn replacement_text(
    to: &str,
    matched: &str,
    prefix: &str,
    suffix: &str,
) -> String {
    // What: `expanded` collects the replacement characters in order.
    // Why:  The caller joins it between the unchanged prefix and suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expanded = '';
    // ```
    let mut expanded: String = String::new();
    // What: `offset` is the byte index of the next replacement character.
    // Why:  Each special sequence advances by its own width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let offset = 0;
    // ```
    let mut offset: usize = 0;
    while offset < to.len() {
        // What: `next_character` is the next scalar in the replacement text.
        // Why:  Only a dollar starts one of the four replacement patterns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const character = to[offset];
        // ```
        let next_character: Option<char> = to[offset..].chars().next();
        let Some(character) = next_character else {
            // What: Stop if the suffix unexpectedly holds no character.
            // Why:  The loop only enters at a valid text boundary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // break;
            // ```
            break;
        };
        if character == '$' {
            // What: `following` reads the scalar after the dollar sign.
            // Why:  The following scalar chooses the expansion pattern.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const following = to[offset + 1];
            // ```
            let following: Option<char> = to[offset + 1..].chars().next();
            // What: Match one of the four special dollar patterns.
            // Why:  Each expands to a different piece of the match.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (following === '$') ...
            // ```
            match following {
                Some('$') => {
                    // What: `$$` expands to one dollar sign.
                    // Why:  This keeps a literal dollar in the output.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // expanded += '$'; offset += 2; continue;
                    // ```
                    expanded.push('$');
                    offset += 2;
                    continue;
                }
                Some('&') => {
                    // What: `$&` expands to the matched text.
                    // Why:  The replacement can reuse the exact match.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // expanded += matched; offset += 2; continue;
                    // ```
                    expanded.push_str(matched);
                    offset += 2;
                    continue;
                }
                Some('`') => {
                    // What: ``$` `` expands to the text before the match.
                    // Why:  This is the replacement-pattern spelling of prefix.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // expanded += prefix; offset += 2; continue;
                    // ```
                    expanded.push_str(prefix);
                    offset += 2;
                    continue;
                }
                Some('\'') => {
                    // What: `$'` expands to the text after the match.
                    // Why:  This is the replacement-pattern spelling of suffix.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // expanded += suffix; offset += 2; continue;
                    // ```
                    expanded.push_str(suffix);
                    offset += 2;
                    continue;
                }
                _ => {}
            }
        }
        // What: Keep an ordinary character unchanged.
        // Why:  Non-special text and unknown dollar spellings stay literal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expanded += character;
        // ```
        expanded.push(character);
        // What: Advance past the kept scalar.
        // Why:  Multi-byte characters must move by their UTF-8 width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // offset += character.length;
        // ```
        offset += character.len_utf8();
    }
    // What: Return the expanded replacement text.
    // Why:  The caller joins it with the unchanged prefix and suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return expanded;
    // ```
    return expanded;
}

/// What:
///  `replace_unique` performs JavaScript's string-search replace for one known match.
/// Why:
///  `apply_plant_edit` checks the occurrence count before replacing once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replaceUnique(text: string, from: string, to: string): string {
///   return text.replace(from, to);
/// }
/// ```
fn replace_unique(
    original: &str,
    from: &str,
    to: &str,
) -> String {
    // What: Find the first occurrence's byte index.
    // Why:  The caller proved there is exactly one, and JavaScript replaces that one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = original.indexOf(from);
    // ```
    let index: usize = original.find(from).unwrap_or_default();
    // What: `prefix` is the text before the match.
    // Why:  It remains unchanged before the replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = original.slice(0, index);
    // ```
    let prefix: &str = &original[..index];
    // What: `suffix` is the text after the match.
    // Why:  It remains unchanged after the replacement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suffix = original.slice(index + from.length);
    // ```
    let suffix: &str = &original[index + from.len()..];
    // What: `replaced` is the expanded replacement text.
    // Why:  `$` patterns in `to` must expand as JavaScript does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replaced = replacementText(to, from, prefix, suffix);
    // ```
    let replaced: String = replacement_text(to, from, prefix, suffix);
    // What: `result` joins the unchanged prefix, replacement and suffix.
    // Why:  The caller receives the full edited source text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return prefix + replaced + suffix;
    // ```
    let mut result: String = String::new();
    result.push_str(prefix);
    result.push_str(replaced.as_str());
    result.push_str(suffix);
    return result;
}

/// What:
///  `apply_plant_edit` applies one edit after requiring its text to occur exactly once.
/// Why:
///  A stale or ambiguous needle becomes a typed refusal naming the plant,
///  count and file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyPlantEdit({ plant, file, original, edit }) {
///   const occurrences = original.split(edit.from).length - 1;
///   if (occurrences !== 1) throw new NativeVerificationError(...);
///   return original.replace(edit.from, edit.to);
/// }
/// ```
pub fn apply_plant_edit(
    plant_name: &str,
    file: &str,
    original: &str,
    from: &str,
    to: &str,
) -> Result<String, PlantedEditError> {
    // What: Count how many pieces the split would produce minus one.
    // Why:  Any value except one makes the plant unusable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const occurrences = original.split(from).length - 1;
    // ```
    let occurrences: i64 = split_occurrences(original, from);
    if occurrences != 1 {
        // What: Return the typed refusal carrying the count and names.
        // Why:  The rendered sentence stays identical to TypeScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new NativeVerificationError(`Planted control "${plant.name}" matches ${occurrences} times in ${file}; it must match exactly once.`);
        // ```
        return Err(PlantedEditError::MatchesWrongCount {
            plant_name: String::from(plant_name),
            file: String::from(file),
            occurrences,
        });
    }
    // What: Replace the one occurrence using JavaScript replacement rules.
    // Why:  The caller gets the exact edited text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return original.replace(from, to);
    // ```
    return Ok(replace_unique(original, from, to));
}

/// What:
///  `apply_plant` applies every edit of one plant in order,
///  stopping at the first edit that does not match exactly once.
/// Why:
///  The planted runner calls this before writing the disposable copy's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planted({ plant, file, original }) {
///   return plant.edits.reduce((text, edit) => { ... }, original);
/// }
/// ```
pub fn apply_plant(
    plant: &Plant,
    file: &str,
    original: &str,
) -> Result<String, PlantedEditError> {
    // What: `text` starts as the unedited original file.
    // Why:  Each edit sees the text left by the previous edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text = original;
    // ```
    let mut text: String = String::from(original);
    // What: Visit every edit in table order.
    // Why:  Sequential edits may change what the next edit matches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const edit of plant.edits) { ... }
    // ```
    for edit in plant.edits {
        // What: Apply one edit and propagate its refusal.
        // Why:  The first bad edit stops the plant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // text = applyPlantEdit({ plant, file, original: text, edit });
        // ```
        text = apply_plant_edit(plant.name, file, text.as_str(), edit.from, edit.to)?;
    }
    // What: Return the edited file text.
    // Why:  The disposable copy's file receives exactly this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return Ok(text);
}
