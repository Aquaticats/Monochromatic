//! What:
//!  Every step an add enters has its own sentence,
//!  and every sentence names a step an add enters.
//! Why:
//!  A step entered with no sentence is told to the person without saying what the wait is,
//!  and this scan reads the crate's own text so neither side can drift.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entered = sources().flatMap(stepNames); expect(entered.every(hasSentence)).toBe(true); expect(sentences.every(isEntered)).toBe(true);
//! ```

use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::{
    CrateRoot,
    SourceFile,
    classified_sources,
};
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
};
use std::path::PathBuf;

/// Every step name one source text enters,
/// in the order the text enters it.
/// Why:
///  A scan of the crate's own text is what keeps the table of sentences true,
/// so the reading of `begin_step("…")` is one function the control can be read against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stepNames = (text) => [...text.matchAll(/begin_step\("([^"]+)"\)/g)].map((found) => found[1]);
/// ```
fn step_names(text: &str) -> Vec<String> {
    let opening: &str = "begin_step(\"";
    let mut names: Vec<String> = Vec::new();
    let mut rest: &str = text;
    while let Some(at) = rest.find(opening) {
        let after: &str = &rest[at + opening.len()..];
        let Some(end) = after.find('"') else { break };
        names.push(after[..end].to_string());
        rest = &after[end..];
    }
    return names;
}

/// What:
///  Every step an add enters has its own sentence,
/// and every sentence names a step an add enters.
/// Why:
///   A step entered with no sentence is told to the person as "a step its timing record names",
/// which says nothing about the wait,
/// and the review of release 0.6.1-alpha.12 found seven such steps while an
///  add spent most of its 71.9 seconds in them.
/// The scan reads the crate's own text,
/// so a step added later cannot be without words and a sentence whose step is gone cannot stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entered = sources().flatMap(stepNames); expect(entered.every(hasSentence)).toBe(true); expect(sentences.every(isEntered)).toBe(true);
/// ```
#[test]
fn every_step_an_add_enters_has_its_own_sentence() {
    let root: PathBuf =
        crate::checking_the_source_tree_against_the_rules::source_scan_tests::source_root();
    let roots: Vec<
        crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::CrateRoot,
    > = crate::checking_the_source_tree_against_the_rules::source_scan_tests::real_roots();
    let sources: Vec<crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::SourceFile> =
        crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::classified_sources(
            root.as_path(),
            roots.as_slice(),
        )
        .expect("the crate's own sources");
    let mut entered: Vec<String> = Vec::new();
    for file in sources.iter().filter(|file| {
        return !file.test_only;
    }) {
        let text: String = std::fs::read_to_string(root.join(file.path.as_str()))
            .expect("a source file of this crate");
        entered.extend(step_names(text.as_str()));
    }
    assert!(!entered.is_empty(), "the scan read the steps an add enters");
    let mut missing: Vec<&str> = Vec::new();
    for name in &entered {
        if !crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_standing_notice_step_words::STEP_SENTENCES
            .iter()
            .any(|(step, _sentence)| {
                return step == name;
            })
        {
            missing.push(name.as_str());
        }
    }
    assert!(
        missing.is_empty(),
        "a step an add enters has no sentence of its own: {missing:?}"
    );
    let stale: Vec<&str> = crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_standing_notice_step_words::STEP_SENTENCES
        .iter()
        .map(|(step, _sentence)| {
            return *step;
        })
        .filter(|step| {
            return !entered.iter().any(|name| {
                return name == step;
            });
        })
        .collect();
    assert!(
        stale.is_empty(),
        "a sentence names a step no add enters any more: {stale:?}"
    );
}
