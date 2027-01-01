//! Controls for the words a nested repository takes into the record of what a removal takes:
//! one line per reference with the object it names,
//! one line saying the references could not be read,
//! and no line at all for a repository that holds none.

// What:     `use super::{NestedRefs, lines_for_the_nested_repository};` brings this file's subject
//           into scope: the two answers one nested repository can give, and the lines it writes for
//           them.
// Why:      the controls are about those words and nothing else, so they call the writer with the
//           answers in hand rather than starting a removal.
//
// In TS you'd write (pseudocode):
// ```ts
// import { linesForTheNestedRepository, type NestedRefs } from './worktree_removal_nested_repository';
// ```
use super::{
    NestedRefs,
    lines_for_the_nested_repository,
    own_git_pointer,
};

/// What:
///  The time a control's line carries,
///  quoted as the record writes it.
/// Why:
///  Every control gives the writer the same time,
///  so a failing assertion reads the words under test and not a clock,
///  and a parsed line proves the time is a JSON string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AT = '"2026-12-04T00:30:16.000Z"';
/// ```
const AT: &str = "\"2026-12-04T00:30:16.000Z\"";

/// What:
///  The worktree a control's line names,
///  already quoted as the record writes it.
/// Why:
///  The caller of the writer quotes the worktree,
///  so this file passes the quoted text on and a control compares whole lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKTREE = '"worktree/path"';
/// ```
const WORKTREE: &str = "\"worktree/path\"";

/// What:
///  The entry a nested repository arrives as:
///  a directory name with the trailing slash the listing gives it.
/// Why:
///  The record names the entry exactly as the listing spelled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENTRY = 'nested/';
/// ```
const ENTRY: &str = "nested/";

/// What:
///  A reference the nested repository holds with the object it names,
///  and the line the record writes
///  for it.
/// Why:
///  The fields after `takes` are what a person needs to find the commit again:
///  the reference's own name and the object it named,
///  and nothing else on the line.
#[test]
fn a_reference_of_a_nested_repository_is_one_line_with_its_object() {
    let held: NestedRefs = NestedRefs::Refs(vec![(
        String::from("refs/heads/topic"),
        String::from("1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d"),
    )]);
    let lines: Vec<String> = lines_for_the_nested_repository(AT, WORKTREE, ENTRY, &held);
    assert_eq!(lines.len(), 1, "one reference writes one line: {lines:?}");
    let expected: String = format!(
        "{{\"at\":{AT},\"worktree\":{WORKTREE},\"takes\":\"nested/\",\"ref\":\"refs/heads/topic\",\"object\":\"1a2b3c4d5e6f708192a3b4c5d6e7f8091a2b3c4d\"}}\n"
    );
    assert_eq!(
        lines[0], expected,
        "the line names the entry, the reference and its object: {}",
        lines[0]
    );
    let parsed: serde_json::Value =
        serde_json::from_str(lines[0].as_str()).expect("the nested reference line is JSON");
    assert_eq!(parsed["takes"].as_str(), Some("nested/"));
    assert_eq!(parsed["ref"].as_str(), Some("refs/heads/topic"));
}

/// What:
///  A nested repository whose references could not be read is one line that says so and why.
/// Why:
///  A person reading the record must be able to tell "this repository held no reference" from "nothing
///  could be read of it",
///  and silence would read as the first.
#[test]
fn a_nested_repository_whose_refs_could_not_be_read_is_named_with_that_fact() {
    let held: NestedRefs =
        NestedRefs::Unreadable(String::from("fatal: not a git repository: ../gone/.git"));
    let lines: Vec<String> = lines_for_the_nested_repository(AT, WORKTREE, ENTRY, &held);
    assert_eq!(
        lines.len(),
        1,
        "one repository writes one line about it: {lines:?}"
    );
    let expected: String = format!(
        "{{\"at\":{AT},\"worktree\":{WORKTREE},\"takes\":\"nested/\",\"refs\":\"cannot be read\",\"why\":\"fatal: not a git repository: ../gone/.git\"}}\n"
    );
    assert_eq!(
        lines[0], expected,
        "the line says the references could not be read and carries Git's reason: {}",
        lines[0]
    );
    let parsed: serde_json::Value =
        serde_json::from_str(lines[0].as_str()).expect("the unreadable nested line is JSON");
    assert_eq!(parsed["refs"].as_str(), Some("cannot be read"));
}

/// What:
///  A nested repository that holds no reference writes no line at all.
/// Why:
///  A repository made a moment ago has no branch yet,
///  so the record must not carry a line that names no object:
///  the entry's own line is the whole truth about such a directory.
#[test]
fn a_nested_repository_with_no_reference_writes_no_line() {
    let held: NestedRefs = NestedRefs::Refs(Vec::new());
    let lines: Vec<String> = lines_for_the_nested_repository(AT, WORKTREE, ENTRY, &held);
    assert!(
        lines.is_empty(),
        "a repository with no reference writes nothing: {lines:?}"
    );
}

/// What:
///  The `.git` a directory entry would hold is that entry's own name and `.git` below it.
/// Why:
///  The first version of this file joined the two without the slash between them,
///  so every control of the removal passed a directory whose pointer it never looked at,
///  and the record named no tip at all.
///  This control holds the shape without a removal,
///  so the next edit to it fails here rather than in a run on a rented machine.
#[test]
fn the_pointer_of_a_directory_entry_is_that_entry_and_dot_git_below_it() {
    assert_eq!(
        own_git_pointer(b"nested/"),
        Some(b"nested/.git".to_vec()),
        "a directory entry's pointer is the entry's own name and `.git` below it"
    );
    assert_eq!(
        own_git_pointer(b"a/b/"),
        Some(b"a/b/.git".to_vec()),
        "an entry several folders deep keeps its own path"
    );
    assert_eq!(
        own_git_pointer(b"output.bin"),
        None,
        "a file of the listing is no working copy, so it has no pointer"
    );
    assert_eq!(
        own_git_pointer(b"bad-\xff/"),
        Some(b"bad-\xff/.git".to_vec()),
        "a name that is not UTF-8 keeps its bytes"
    );
}
