//! Controls of the built-file conflict selection.

use super::*;

#[test]
fn a_pattern_selects_only_its_own_files() {
    let entries = vec![BuiltFileEntry {
        pattern: String::from("package/demo/bundle/**"),
        task: String::from("//package/demo:build"),
    }];
    let conflicted = Conflict {
        path: b"package/demo/bundle/node/index.mjs".to_vec(),
        base: None,
        ours: None,
        theirs: None,
    };
    let matched = entries_for_conflicts(entries.as_slice(), &[conflicted])
        .expect("patterns compile")
        .expect("covered");
    assert_eq!(matched.len(), 1);
}
