//! What:
//!  Readers and copiers of the per-attempt files a campaign report is composed from.
//! Why:
//!  Each attempt writes outcomes,
//!  logs,
//!  diffs and a mutant list that the composed report merges in attempt order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import * as attempts from './campaign-report-attempts.ts';
//! ```

/// What:
///  The constants name the report directory,
///  outcome file and mutant list file these readers open.
/// Why:
///  Every campaign report path uses these fixed names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // reportDirectoryName, OUTCOMES_FILE_NAME, MUTANTS_FILE_NAME
/// ```
use crate::campaign_record_constants::{
    MUTANTS_FILE_NAME,
    OUTCOMES_FILE_NAME,
    REPORT_DIRECTORY_NAME,
};
/// What:
///  `CampaignRecordError` is the shared failure type returned by copy operations.
/// Why:
///  Missing attempt subdirectories are skipped while stale paths propagate their Node code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // if (!isMissing(error)) throw error;
/// ```
use crate::campaign_record_error::CampaignRecordError;
/// What:
///  `read_json_value` and `read_text_lossy` load record files with Node-equivalent failures.
/// Why:
///  Outcome and mutant-list readers share the same file decoding and JSON parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await readFile(path, 'utf8'); JSON.parse(text);
/// ```
use crate::campaign_record_files::{
    read_json_value,
    read_text_lossy,
};
/// What:
///  `JsObject` and `JsValue` are the ordered JSON record types these readers inspect.
/// Why:
///  Outcome files and their entries pass through composition preserving field order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type AttemptOutcomes = Readonly<Record<string, unknown>>;
/// ```
use crate::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
///  `join_path` builds record paths from borrowed directory names.
/// Why:
///  Attempt paths and subdirectory names join with the platform separator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(attempt, reportDirectoryName, name)
/// ```
use crate::campaign_record_path::join_path;
/// What:
///  `std::fs` supplies file reads,
///  directory creation and copying.
/// Why:
///  The composed report is assembled from attempt files on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { cp, mkdir, readFile, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
///  `read_attempt_outcomes(attempt: &str) -> Vec<JsObject>` reads one attempt's `outcomes.json` when complete.
///       `&str` borrows the attempt path and `Vec<JsObject>` owns the readable record or an empty list.
/// Why:
///  A missing,
///  torn or non-record outcomes file leaves the attempt without readable outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { const parsed = JSON.parse(await readFile(...)); return isRecord(parsed) ? [parsed] : []; } catch { return []; }
/// ```
pub fn read_attempt_outcomes(attempt: &str) -> Vec<JsObject> {
    // What: Join the attempt directory with the report and outcome file names.
    // Why:  cargo-mutants writes outcomes inside `mutants.out/outcomes.json`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(attempt, reportDirectoryName, 'outcomes.json');
    // ```
    let report_directory = join_path(attempt, REPORT_DIRECTORY_NAME);
    let path = join_path(&report_directory, OUTCOMES_FILE_NAME);
    // What: Read and parse the outcome file,
    //  keeping either the parsed value or its failure.
    // Why:  Any failure is swallowed because a kill may tear the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = JSON.parse(await readFile(path, 'utf8'));
    // ```
    match read_json_value(&path) {
        Ok(JsValue::Object(object)) => {
            // What: `vec![object]` wraps the readable record as the only list element.
            // Why:  Callers iterate readable outcome files.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [parsed];
            // ```
            return vec![object];
        }
        Ok(_other) => {
            // What: `Vec::new()` returns no outcomes for a non-object JSON value.
            // Why:  Only a record outcome file is readable.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [];
            // ```
            return Vec::new();
        }
        Err(_error) => {
            // What: `Vec::new()` returns no outcomes when the file is absent or torn.
            // Why:  A kill can leave the outcome file missing,
            //  torn or unreadable.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [];
            // ```
            return Vec::new();
        }
    }
}

/// What:
///  `outcome_entries(outcomes: &JsObject) -> Vec<JsValue>` reads the `outcomes` list of one outcome record.
///       `&JsObject` borrows the record and `Vec<JsValue>` owns the entries in report order.
/// Why:
///  Only a JSON list `outcomes` field contributes entries;
///  other kinds yield none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Array.isArray(outcomes.outcomes) ? outcomes.outcomes.map((entry) => entry) : [];
/// ```
pub fn outcome_entries(outcomes: &JsObject) -> Vec<JsValue> {
    // What: Check whether the `outcomes` field is a JSON array.
    // Why:  A missing or non-list field means the file has no entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = outcomes.outcomes;
    // if (!Array.isArray(entries)) return [];
    // ```
    match outcomes.get("outcomes") {
        Some(JsValue::Array(items)) => {
            // What: `items.clone()` allocates an owned copy of every entry.
            // Why:  The composed report owns its entry list after the attempt records drop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return entries.map((entry) => entry);
            // ```
            return items.clone();
        }
        _other => {
            // What: `Vec::new()` returns no entries for an absent or non-list field.
            // Why:  A malformed outcomes field contributes nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [];
            // ```
            return Vec::new();
        }
    }
}

/// What:
///  `succeeded_count(outcomes: &JsObject) -> f64` reads the `success` number of one outcome record.
///       `f64` matches JavaScript's number type (siblings `i64`,
///  `u32`).
/// Why:
///  A check-only run records succeeded mutants as a number;
///  other runs omit it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof outcomes.success === 'number' ? outcomes.success : 0;
/// ```
pub fn succeeded_count(outcomes: &JsObject) -> f64 {
    // What: Check whether the `success` field is a JSON number.
    // Why:  A missing,
    //  string or null field counts as zero successes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const success = outcomes.success;
    // return typeof success === 'number' ? success : 0;
    // ```
    match outcomes.get("success") {
        Some(JsValue::Number(number)) => {
            // What: `number.as_f64()` converts the JSON number into a double for summing.
            // Why:  `total_mutants` adds this count to the scored list total.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return success;
            // ```
            return number.as_f64();
        }
        _other => {
            // What: Return zero when the record has no numeric success field.
            // Why:  cargo-mutants only sets `success` for check-only runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 0;
            // ```
            return 0.0;
        }
    }
}

/// What:
///  `mutant_name_of(entry: &JsValue) -> String` reads the mutant name from one outcome entry.
///       `&JsValue` borrows the entry and `String` owns the name text.
/// Why:
///  Two-pass composition drops earlier entries for mutants the later pass rescored,
///  matched by this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entry?.scenario?.Mutant?.name if typeof name === 'string' else '';
/// ```
pub fn mutant_name_of(entry: &JsValue) -> String {
    // What: Require the entry itself to be a JSON object.
    // Why:  Malformed entries and baseline records have no mutant name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isRecord(entry)) return '';
    // ```
    let entry_object = match entry {
        JsValue::Object(object) => object,
        _other => {
            return String::new();
        }
    };
    // What: Read the entry's `scenario` field as an object.
    // Why:  A mutant entry nests its name under `scenario.Mutant.name`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scenario = entry.scenario;
    // if (!isRecord(scenario)) return '';
    // ```
    let scenario = match entry_object.get("scenario") {
        Some(JsValue::Object(object)) => object,
        _other => {
            return String::new();
        }
    };
    // What: Read the scenario's `Mutant` field as an object.
    // Why:  A baseline entry has no `Mutant` object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isRecord(scenario.Mutant)) return '';
    // ```
    let mutant = match scenario.get("Mutant") {
        Some(JsValue::Object(object)) => object,
        _other => {
            return String::new();
        }
    };
    // What: Read the mutant's `name` field as a JSON string.
    // Why:  A missing or non-string name is not a mutant name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return typeof name === 'string' ? name : '';
    // ```
    match mutant.get("name") {
        Some(JsValue::String(text)) => {
            // What: `text.clone()` allocates the returned owned mutant name.
            // Why:  The caller stores the name or checks a set after the entry is dropped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return name;
            // ```
            return text.clone();
        }
        _other => {
            // What: Return the empty text when no string name exists.
            // Why:  Baseline and unreadable entries sort under no mutant name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return '';
            // ```
            return String::new();
        }
    }
}

/// What:
///  `copy_subdirectory(attempts: &[String], composed: &str, name: &str) -> Result<(), CampaignRecordError>` copies one report subdirectory from every attempt.
///       `&[String]` borrows the attempt paths and `name` borrows the subdirectory name;
///  the returned `Result` reports any non-missing failure.
/// Why:
///  The composed report keeps every attempt's log and diff files,
///  later attempts overwriting the same relative paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(join(composed, name), { recursive: true });
/// for (const attempt of attempts) { try { await cp(join(attempt, reportDirectoryName, name), join(composed, name), { recursive: true, force: true }); } catch (error) { if (!isMissing(error)) throw error; } }
/// ```
pub fn copy_subdirectory(
    attempts: &[String],
    composed: &str,
    name: &str,
) -> Result<(), CampaignRecordError> {
    // What: Build the destination subdirectory path below the composed report.
    // Why:
    //  The destination is created even when no attempt has files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destination = join(composed, name);
    // ```
    let destination = join_path(composed, name);
    // What: Create the destination directory recursively.
    // Why:  `log` and `diff` exist in every composed report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(destination, { recursive: true });
    // ```
    fs::create_dir_all(&destination)?;
    // What: Walk each attempt in attempt order.
    // Why:  Later attempts must overwrite earlier files with the same name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const attempt of attempts) { ... }
    // ```
    for attempt in attempts {
        // What: Build the source subdirectory inside this attempt's report.
        // Why:  cargo-mutants keeps logs and diffs below `mutants.out`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reportDirectory = join(attempt, reportDirectoryName);
        // const source = join(reportDirectory, name);
        // ```
        let report_directory = join_path(attempt, REPORT_DIRECTORY_NAME);
        let source = join_path(&report_directory, name);
        // What: Copy the source tree into the destination or keep its failure.
        // Why:
        //  An attempt without this subdirectory is skipped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { await cp(source, destination, { recursive: true, force: true }); } catch (error) { ... }
        // ```
        match copy_tree_merge(&source, &destination) {
            Ok(()) => {}
            Err(error) => {
                // What: Check whether the source path simply does not exist.
                // Why:  An older attempt may have written no logs or diffs yet.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!isMissing(error)) throw error;
                // ```
                if !error.is_missing() {
                    return Err(error);
                }
            }
        }
    }
    // What: `Ok(())` reports every existing subdirectory was copied.
    // Why:  The caller continues composing the remaining report files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  `copy_tree_merge(source: &str, destination: &str) -> Result<(), CampaignRecordError>` copies one tree over another iteratively.
///       `&str` borrows both paths and `Result` reports the first filesystem failure.
/// Why:
///  Node `cp` with `recursive: true` and `force: true` merges directories and overwrites files,
///  and a work stack avoids unbounded recursion over deep trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await cp(source, destination, { recursive: true, force: true });
/// ```
fn copy_tree_merge(
    source: &str,
    destination: &str,
) -> Result<(), CampaignRecordError> {
    // What: Create the stack of pending directory and file pairs to copy.
    // Why:
    //  An explicit stack visits a tree of any depth without recursion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = [[source, destination]];
    // ```
    let mut pending: Vec<(String, String)> = vec![(source.to_owned(), destination.to_owned())];
    // What: Pop one pair at a time until the stack is empty.
    // Why:  Every entry and nested child is copied in turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (pending.length > 0) { const [from, to] = pending.pop(); ... }
    // ```
    while let Some((from, to)) = pending.pop() {
        // What: Read metadata for the source path without following a final symlink.
        // Why:  Missing sources propagate `NotFound` and directories need their children visited.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const info = await stat(from);
        // ```
        let metadata = fs::symlink_metadata(&from)?;
        // What: Check whether this source path is a directory.
        // Why:  Directories are created and queued;
        //  files are copied over the destination path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (info.isDirectory()) { ... } else { await copyFile(from, to); }
        // ```
        if metadata.is_dir() {
            // What: Ensure the destination directory exists.
            // Why:  Copying a tree into an existing destination merges them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await mkdir(to, { recursive: true });
            // ```
            fs::create_dir_all(&to)?;
            // What: Create the list of child source paths before pushing them.
            // Why:  Every child gets a matching destination path under `to`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const children = [];
            // ```
            let mut children: Vec<(String, String)> = Vec::new();
            // What: Walk the directory entries of the source directory.
            // Why:  Each entry becomes one queued copy pair.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const entry of await readdir(from)) { ... }
            // ```
            for entry_result in fs::read_dir(&from)? {
                // What: `?` unwraps one directory entry or returns its failure.
                // Why:  An unreadable directory entry must propagate.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const entry = entryResult;
                // ```
                let entry = entry_result?;
                // What: Borrow the child's file name for joining below the destination.
                // Why:  The matching destination keeps the same relative tree layout.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const name = entry.name;
                // ```
                let file_name = entry.file_name();
                // What: Convert the child name to owned text.
                // Why:  The join helper takes text path segments.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const nameText = String(name);
                // ```
                let name_text = file_name.to_string_lossy();
                // What: Build the child source path and its destination path.
                // Why:  Both paths are queued together for the later stack pop.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // children.push([join(from, nameText), join(to, nameText)]);
                // ```
                let child_from = join_path(&from, &name_text);
                let child_to = join_path(&to, &name_text);
                children.push((child_from, child_to));
            }
            // What: Queue children in reverse sorted order.
            // Why:  The stack pops them in sorted order for deterministic traversal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // children.sort(); children.reverse(); pending.push(...children);
            // ```
            children.sort_by(|left, right| {
                return left.0.cmp(&right.0);
            });
            children.reverse();
            for child in children {
                pending.push(child);
            }
        } else {
            // What: Copy one non-directory file over the destination path.
            // Why:  A later attempt's file replaces the earlier contents in place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await copyFile(from, to);
            // ```
            fs::copy(&from, &to)?;
        }
    }
    // What: `Ok(())` reports this tree merged completely.
    // Why:  The caller moves to the next attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  `copy_mutant_list(attempts: &[String], composed: &str) -> Result<(), CampaignRecordError>` keeps the first attempt's `mutants.json`.
///       `&[String]` borrows the attempt paths and `&str` borrows the composed report directory.
/// Why:
///  The first attempt that wrote a list recorded every mutant of the scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = await Promise.all(attempts.map(readList)); const [first] = texts.flat(); if (first !== undefined) await writeFile(join(composed, 'mutants.json'), first);
/// ```
pub fn copy_mutant_list(
    attempts: &[String],
    composed: &str,
) -> Result<(), CampaignRecordError> {
    // What: Create the list of readable mutant list texts in attempt order.
    // Why:  Every attempt is read before the first text is written,
    //  so a later stale entry still rejects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const texts = [];
    // ```
    let mut texts: Vec<String> = Vec::new();
    // What: Walk every attempt in order.
    // Why:  The first readable list must be kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const attempt of attempts) { ... }
    // ```
    for attempt in attempts {
        // What: Build the path of this attempt's mutant list.
        // Why:  cargo-mutants writes it inside `mutants.out`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reportDirectory = join(attempt, reportDirectoryName);
        // const listPath = join(reportDirectory, 'mutants.json');
        // ```
        let report_directory = join_path(attempt, REPORT_DIRECTORY_NAME);
        let list_path = join_path(&report_directory, MUTANTS_FILE_NAME);
        // What: Read the list text and keep whether it succeeded.
        // Why:  An absent list is skipped while any other failure propagates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { texts.push(await readFile(listPath, 'utf8')); } catch (error) { if (isMissing(error)) continue; throw error; }
        // ```
        match read_text_lossy(&list_path) {
            Ok(text) => {
                texts.push(text);
            }
            Err(error) => {
                if !error.is_missing() {
                    return Err(error);
                }
            }
        }
    }
    // What: Take the first readable list text,
    //  if any attempt wrote one.
    // Why:  The scope's full mutant list is the one the first attempt wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first] = texts.flat();
    // if (first === undefined) return;
    // ```
    let Some(first) = texts.into_iter().next() else {
        // What: `Ok(())` reports no attempt had a mutant list to copy.
        // Why:  A campaign without a written list leaves an existing file untouched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    };
    // What: Build the destination list path inside the composed report.
    // Why:  Callers read the copied list beside the composed outcomes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const destination = join(composed, 'mutants.json');
    // ```
    let destination = join_path(composed, MUTANTS_FILE_NAME);
    // What: Write the kept text verbatim.
    // Why:  The captured report keeps the original bytes of the first list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(destination, first);
    // ```
    fs::write(destination, first)?;
    // What: `Ok(())` reports the list was copied.
    // Why:  The caller finishes composing the report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
