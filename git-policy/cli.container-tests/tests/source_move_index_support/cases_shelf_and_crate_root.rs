//! Shelf index,
//! crate-root and crate-root-text cases.
//!
//! What:
//!  The captured TypeScript cases for this operation family replayed against the Rust port.
//! Why:
//!  Each test names one case in the committed corpus and compares the typed answer or refusal exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.deepStrictEqual(actualOf(testCase), testCase.expected, testCase.name);
//! ```

/// Import the corpus case runner.
use super::run_case;

/// Captured case:
/// level-sentence-reads-a-shelf-purpose (levelSentence).
#[test]
fn level_sentence_reads_a_shelf_purpose() {
    run_case("level-sentence-reads-a-shelf-purpose");
}

/// Captured case:
/// level-sentence-reads-a-library-fallback (levelSentence).
#[test]
fn level_sentence_reads_a_library_fallback() {
    run_case("level-sentence-reads-a-library-fallback");
}

/// Captured case:
/// level-sentence-is-empty-when-no-record-names-it (levelSentence).
#[test]
fn level_sentence_is_empty_when_no_record_names_it() {
    run_case("level-sentence-is-empty-when-no-record-names-it");
}

/// Captured case:
/// shelf-texts-updates-a-standing-index-and-creates-another (shelfTexts).
#[test]
fn shelf_texts_updates_a_standing_index_and_creates_another() {
    run_case("shelf-texts-updates-a-standing-index-and-creates-another");
}

/// Captured case:
/// shelf-texts-creates-new-index-with-library-fallback-and-rewritten-text (shelfTexts).
#[test]
fn shelf_texts_creates_new_index_with_library_fallback_and_rewritten_text() {
    run_case("shelf-texts-creates-new-index-with-library-fallback-and-rewritten-text");
}

/// Captured case:
/// shelf-texts-with-no-shelf-placement-answers-nothing (shelfTexts).
#[test]
fn shelf_texts_with_no_shelf_placement_answers_nothing() {
    run_case("shelf-texts-with-no-shelf-placement-answers-nothing");
}

/// Captured case:
/// crate-root-declaring-appends-new-levels (crateRootDeclaring).
#[test]
fn crate_root_declaring_appends_new_levels() {
    run_case("crate-root-declaring-appends-new-levels");
}

/// Captured case:
/// crate-root-declaring-skips-a-level-already-declared (crateRootDeclaring).
#[test]
fn crate_root_declaring_skips_a_level_already_declared() {
    run_case("crate-root-declaring-skips-a-level-already-declared");
}

/// Captured case:
/// crate-root-text-replaces-declaration-and-carries-attributes (crateRootText).
#[test]
fn crate_root_text_replaces_declaration_and_carries_attributes() {
    run_case("crate-root-text-replaces-declaration-and-carries-attributes");
}

/// Captured case:
/// crate-root-text-returns-same-when-no-declaration (crateRootText).
#[test]
fn crate_root_text_returns_same_when_no_declaration() {
    run_case("crate-root-text-returns-same-when-no-declaration");
}

/// Captured case:
/// crate-root-text-handles-plain-mod-and-already-declared-target (crateRootText).
#[test]
fn crate_root_text_handles_plain_mod_and_already_declared_target() {
    run_case("crate-root-text-handles-plain-mod-and-already-declared-target");
}

/// Captured case:
/// crate-root-text-drops-old-declaration-when-target-already-declared (crateRootText).
#[test]
fn crate_root_text_drops_old_declaration_when_target_already_declared() {
    run_case("crate-root-text-drops-old-declaration-when-target-already-declared");
}

/// Captured case:
/// crate-roots-text-whole-folder-goes (theCrateRootsTextOf).
#[test]
fn crate_roots_text_whole_folder_goes() {
    run_case("crate-roots-text-whole-folder-goes");
}

/// Captured case:
/// crate-roots-text-some-files-leaving-declares-missing-targets (theCrateRootsTextOf).
#[test]
fn crate_roots_text_some_files_leaving_declares_missing_targets() {
    run_case("crate-roots-text-some-files-leaving-declares-missing-targets");
}

/// Captured case:
/// crate-roots-text-without-leaving-files-keeps-text (theCrateRootsTextOf).
#[test]
fn crate_roots_text_without_leaving_files_keeps_text() {
    run_case("crate-roots-text-without-leaving-files-keeps-text");
}

/// Captured case:
/// reexports-of-files-leaving-reads-use-items-longest-first (reexportsOfTheFilesLeaving).
#[test]
fn reexports_of_files_leaving_reads_use_items_longest_first() {
    run_case("reexports-of-files-leaving-reads-use-items-longest-first");
}

/// Captured case:
/// reexports-of-files-leaving-without-old-index-answers-nothing (reexportsOfTheFilesLeaving).
#[test]
fn reexports_of_files_leaving_without_old_index_answers_nothing() {
    run_case("reexports-of-files-leaving-without-old-index-answers-nothing");
}
