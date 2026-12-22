//! What:
//!  Fault readings for the parallel library's moved transaction control and
//!  its panic control.
//! Why:
//!  The TypeScript controls assert that each control stands beside its subject
//!  and is declared by a path line,
//!  and that the panic control names no other module's helper.
//!  Returning a fault keeps the live and negative cases on one guard.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const control = join(dirname(subject), 'the_control_tests.rs');
//! expect(sources).toContain(control);
//! ```

use super::{
    PANIC_CONTROL_FILE,
    PANIC_LIBRARY_SOURCE_FOLDER,
    PANIC_SUBJECT_FILE,
    TRANSACTION_CONTROL_FILE,
    TRANSACTION_SUBJECT_FILE,
};
use git_policy_cli_container_tests::source_layout_source_tree::source_tree_files;
use git_policy_cli_container_tests::split_placement_inputs::{
    ReadingContext,
    read_crate_sources,
};
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};

/// Read one file's text or name the read failure.
fn text_of(path: &Path) -> Result<String, String> {
    return std::fs::read_to_string(path).map_err(|error| return format!("{}: {error}", path.display()));
}

/// Check the awaited Git step's moved control beside it.
///
/// What:
///  finds the one `transaction_git_awaiting.rs` file in the program crate,
///  requires its sibling control file to be present,
///  and requires the subject to declare it by its `#[path]` line.
/// Why:
///  The live control and its negative fixtures all inspect the same two facts.
pub fn transaction_control_fault_of(root: &Path) -> Option<String> {
    // What: The reading context of this root.
    // Why:  The program crate source reader takes a context.
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    // What: Every source of the program crate with its text.
    // Why:  The subject and control paths and their texts come from one walk.
    let sources = match read_crate_sources(&context) {
        Ok(found) => found,
        Err(error) => return Some(format!("the program crate sources could not be read: {error}")),
    };
    // What: The source files whose own name is the subject's.
    // Why:  The TypeScript control requires exactly one such file.
    let mut reaches: Vec<PathBuf> = Vec::new();
    for source in &sources.sources {
        if source.file_name().and_then(|name| return name.to_str()) == Some(TRANSACTION_SUBJECT_FILE) {
            reaches.push(source.clone());
        }
    }
    if reaches.len() != 1 {
        return Some(format!(
            "expected one {TRANSACTION_SUBJECT_FILE} in the program crate, found {}",
            reaches.len()
        ));
    }
    // What: The one subject file.
    // Why:  Its folder names where its control must stand.
    let subject: &PathBuf = &reaches[0];
    // What: The folder the subject stands in.
    // Why:  The control must be a sibling in this folder.
    let folder: &Path = match subject.parent() {
        Some(found) => found,
        None => return Some(format!("{} has no folder", subject.display())),
    };
    // What: The control path beside the subject.
    // Why:  The source walk must hold this exact path.
    let control: PathBuf = folder.join(TRANSACTION_CONTROL_FILE);
    if !sources.sources.iter().any(|one| return one == &control) {
        return Some(format!(
            "{} does not stand beside {}",
            control.display(),
            subject.display()
        ));
    }
    // What: The subject file's text.
    // Why:  Its `#[path]` line must name the control beside it.
    let subject_text: String = match sources.texts.get(subject) {
        Some(found) => found.clone(),
        None => return Some(format!("{} was not read", subject.display())),
    };
    // What: The exact path attribute the subject must carry.
    // Why:  The TypeScript control compares this substring.
    let expected_line: String = format!("#[path = \"{TRANSACTION_CONTROL_FILE}\"]");
    if !subject_text.contains(expected_line.as_str()) {
        return Some(format!(
            "{} does not declare the path line {expected_line}",
            subject.display()
        ));
    }
    return None;
}

/// Check the panic control beside its own subject in the lifted package.
///
/// What:
///  requires both files in the package source tree,
///  requires them in the same folder,
///  requires the subject's `#[path]` line for the control,
///  and forbids `crate::merge::` in the control.
/// Why:
///  The live control and each negative mutation call this one guard.
pub fn panic_control_fault_of(root: &Path) -> Option<String> {
    // What: The parallel package's source folder.
    // Why:  Both the subject and its control stand below this folder.
    let package_source: PathBuf = root.join(PANIC_LIBRARY_SOURCE_FOLDER);
    // What: Every file of the package source tree.
    // Why:  Presence and sibling placement are read from this walk.
    let walked = match source_tree_files(package_source.as_path()) {
        Ok(found) => found,
        Err(error) => return Some(format!("{}: {error}", package_source.display())),
    };
    // What: The walked files keyed by their own basenames.
    // Why:  Both controls are found by their file names.
    let mut held: BTreeMap<String, PathBuf> = BTreeMap::new();
    for path in walked {
        if let Some(name) = path.file_name().and_then(|value| return value.to_str()) {
            let _ = held.insert(name.to_string(), path);
        }
    }
    // What: The panic subject file.
    // Why:  Its folder is where the control must stand.
    let subject: PathBuf = match held.get(PANIC_SUBJECT_FILE) {
        Some(found) => found.clone(),
        None => return Some(format!("{PANIC_SUBJECT_FILE} is missing")),
    };
    // What: The panic control file.
    // Why:  The subject must declare this file by its path line.
    let control: PathBuf = match held.get(PANIC_CONTROL_FILE) {
        Some(found) => found.clone(),
        None => return Some(format!("{PANIC_CONTROL_FILE} is missing")),
    };
    // What: Both files' folders.
    // Why:  The control must stand beside its subject.
    let subject_folder = match subject.parent() {
        Some(found) => found,
        None => return Some(format!("{} has no folder", subject.display())),
    };
    let control_folder = match control.parent() {
        Some(found) => found,
        None => return Some(format!("{} has no folder", control.display())),
    };
    if subject_folder != control_folder {
        return Some(format!(
            "{} does not stand beside {}",
            control.display(),
            subject.display()
        ));
    }
    // What: The subject file's text.
    // Why:  Its `#[path]` line must name the panic control.
    let subject_text: String = match text_of(subject.as_path()) {
        Ok(found) => found,
        Err(error) => return Some(error),
    };
    // What: The exact path attribute the subject must carry.
    // Why:  The TypeScript control compares this substring.
    let expected_line: String = format!("#[path = \"{PANIC_CONTROL_FILE}\"]");
    if !subject_text.contains(expected_line.as_str()) {
        return Some(format!(
            "{} does not declare the path line {expected_line}",
            subject.display()
        ));
    }
    // What: The control file's text.
    // Why:  The control must name no other module's merge helper.
    let control_text: String = match text_of(control.as_path()) {
        Ok(found) => found,
        Err(error) => return Some(error),
    };
    if control_text.contains("crate::merge::") {
        return Some(format!("{} names crate::merge::", control.display()));
    }
    return None;
}
