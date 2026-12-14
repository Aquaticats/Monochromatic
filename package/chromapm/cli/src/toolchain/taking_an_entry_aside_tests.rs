//! Unit tests of the judgement of an entry,
//! of taking it aside by a hard link,
//! and of the hidden names a kill leaves.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use super::taking_an_entry_aside::{
    Removal,
    hidden_name,
    judge,
    leftover_of_a_killed_run,
    remove_if_still_the_judged_entry,
};

/// The most bytes these controls judge an entry by.
const MOST_BYTES: u64 = 64 * 1024;

/// The answer a removal's question gets when the caller says the entry may go.
fn may_go() -> Result<bool, String> {
    return Ok(true);
}

/// The answer a removal's question gets when the caller says the entry stays.
fn stays() -> Result<bool, String> {
    return Ok(false);
}

/// A disposable folder of this test's own.
fn a_folder() -> tempfile::TempDir {
    return crate::test_scratch::scratch();
}

/// An ordinary file at `path` holding `content`.
fn a_file(
    path: &Path,
    content: &[u8],
) {
    fs::write(path, content).expect("write the entry");
}

/// Every hidden name left in `folder`.
fn hidden_names(folder: &Path) -> Vec<PathBuf> {
    let mut names: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(folder).expect("read the folder").flatten() {
        let name: String = entry.file_name().to_string_lossy().to_string();
        if leftover_of_a_killed_run(&name).is_some() {
            names.push(entry.path());
        }
    }
    return names;
}

#[test]
fn an_entry_that_is_still_the_judged_one_is_retired() {
    let folder = a_folder();
    let path: PathBuf = folder.path().join("a-launcher");
    a_file(&path, b"#!/bin/sh\n");
    let judged = judge(&path, MOST_BYTES)
        .expect("an ordinary file is judged")
        .expect("it is there");
    let outcome = remove_if_still_the_judged_entry(&path, &judged, MOST_BYTES, &mut may_go)
        .expect("the removal succeeds");
    assert_eq!(outcome, Removal::Retired);
    assert!(fs::symlink_metadata(&path).is_err(), "the entry is gone");
    assert!(
        hidden_names(folder.path()).is_empty(),
        "no second name is left"
    );
}

#[test]
fn an_entry_the_caller_keeps_stays_and_leaves_no_second_name() {
    let folder = a_folder();
    let path: PathBuf = folder.path().join("a-launcher");
    a_file(&path, b"#!/bin/sh\n");
    let judged = judge(&path, MOST_BYTES)
        .expect("an ordinary file is judged")
        .expect("it is there");
    let outcome = remove_if_still_the_judged_entry(&path, &judged, MOST_BYTES, &mut stays)
        .expect("the removal answers");
    assert_eq!(outcome, Removal::Kept);
    assert!(fs::symlink_metadata(&path).is_ok(), "the entry stays");
    assert!(
        hidden_names(folder.path()).is_empty(),
        "no second name is left"
    );
}

#[test]
fn an_entry_replaced_after_it_was_judged_stays() {
    let folder = a_folder();
    let path: PathBuf = folder.path().join("a-launcher");
    a_file(&path, b"#!/bin/sh\n");
    let judged = judge(&path, MOST_BYTES)
        .expect("an ordinary file is judged")
        .expect("it is there");
    a_file(&path, b"#!/bin/sh\necho someone else's bytes\n");
    let outcome = remove_if_still_the_judged_entry(&path, &judged, MOST_BYTES, &mut may_go)
        .expect("the removal answers");
    assert_eq!(
        outcome,
        Removal::Replaced,
        "an entry whose bytes moved is not the one judged"
    );
    assert!(
        fs::metadata(&path).expect("the entry is there").len() > 0,
        "the entry that is there now stays"
    );
    assert!(
        hidden_names(folder.path()).is_empty(),
        "no second name is left"
    );
}

#[test]
fn an_entry_that_is_not_there_answers_gone() {
    let folder = a_folder();
    let path: PathBuf = folder.path().join("a-launcher");
    a_file(&path, b"#!/bin/sh\n");
    let judged = judge(&path, MOST_BYTES)
        .expect("an ordinary file is judged")
        .expect("it is there");
    fs::remove_file(&path).expect("take it away before the removal reaches it");
    let outcome = remove_if_still_the_judged_entry(&path, &judged, MOST_BYTES, &mut may_go)
        .expect("the removal answers");
    assert_eq!(outcome, Removal::Gone);
}

#[test]
fn an_entry_that_cannot_be_judged_is_refused() {
    let folder = a_folder();
    let directory: PathBuf = folder.path().join("a-folder");
    fs::create_dir_all(&directory).expect("make a folder");
    assert!(
        judge(&directory, MOST_BYTES).is_err(),
        "a folder is never judged"
    );
    let large: PathBuf = folder.path().join("a-large-file");
    a_file(&large, &vec![b'x'; MOST_BYTES as usize + 1]);
    assert!(
        judge(&large, MOST_BYTES).is_err(),
        "a file larger than the bound is not read without end"
    );
    assert!(
        judge(&folder.path().join("nothing"), MOST_BYTES)
            .expect("nothing is an answer")
            .is_none(),
        "nothing at the path is not a failure"
    );
}

#[test]
fn a_removal_that_finds_every_hidden_name_taken_refuses() {
    let folder = a_folder();
    let path: PathBuf = folder.path().join("a-launcher");
    a_file(&path, b"#!/bin/sh\n");
    let judged = judge(&path, MOST_BYTES)
        .expect("an ordinary file is judged")
        .expect("it is there");
    for attempt in 1..=super::taking_an_entry_aside::HIDDEN_NAME_ATTEMPTS {
        a_file(&hidden_name(&path, attempt), b"a person's own bytes\n");
    }
    let refusal = remove_if_still_the_judged_entry(&path, &judged, MOST_BYTES, &mut may_go);
    assert!(
        refusal.is_err(),
        "a folder holding every hidden name is not one to keep guessing in"
    );
    assert!(
        fs::symlink_metadata(&path).is_ok(),
        "the entry stays where it is"
    );
}

#[test]
fn a_hidden_name_is_read_back_as_the_name_it_hides() {
    let parsed = leftover_of_a_killed_run(".a-launcher.4194303.2.retired")
        .expect("this is a hidden name this module makes");
    assert_eq!(parsed.stem, "a-launcher");
    assert_eq!(parsed.pid, 4194303);
    let dotted = leftover_of_a_killed_run(".a.launcher.launch.4194303.1.retired")
        .expect("a name holding dots is read back whole");
    assert_eq!(dotted.stem, "a.launcher.launch");
    assert!(
        leftover_of_a_killed_run("a-launcher").is_none(),
        "a plain name is not one"
    );
    assert!(
        leftover_of_a_killed_run(".a-launcher.retired").is_none(),
        "no process number is no name of ours"
    );
    assert!(
        leftover_of_a_killed_run(".a-launcher.4194303.retired").is_none(),
        "no attempt number is no name of ours"
    );
    assert!(
        leftover_of_a_killed_run(".4194303.1.retired").is_none(),
        "no stem is no name of ours"
    );
}
