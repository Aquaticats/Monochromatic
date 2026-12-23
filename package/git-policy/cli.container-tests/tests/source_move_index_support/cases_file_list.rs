//! Pure file-list,
//! dependency-order,
//! sentence and path-text cases.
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

/// Every captured case matches the ported Rust answer.
#[test]
fn every_captured_case_matches_the_rust_answer() {
    for name in [
        "index-list-reads-every-entry",
        "index-list-stops-at-first-non-doc-line",
        "index-list-with-no-top-doc-is-empty",
        "dependency-order-places-used-modules-first",
        "dependency-order-breaks-a-loop",
        "dependency-order-reads-comments-and-strings-like-the-ts-scan",
        "index-with-list-replaces-existing-list-and-keeps-notes",
        "index-with-list-adds-marker-when-absent",
        "entry-line-with-empty-sentence",
        "entry-line-trims-sentence-punctuation",
        "entry-line-keeps-colon-for-punctuation-only-sentence",
        "doc-entries-keeps-entries-and-continuations",
        "index-with-entries-replaces-list-and-drops-blanks-before-body",
        "index-with-entries-when-marker-line-holds-both-words",
        "index-with-entries-adds-marker-when-absent",
        "doc-lines-breaks-long-sentence-at-commas-and-colons",
        "doc-lines-custom-limit-splits-a-long-clause-at-spaces",
        "doc-lines-long-clause-without-a-space-stays-whole",
        "doc-lines-empty-sentence-has-no-lines",
        "doc-lines-short-sentence-is-one-line",
        "level-sentence-reads-a-shelf-purpose",
        "level-sentence-reads-a-library-fallback",
        "level-sentence-is-empty-when-no-record-names-it",
        "shelf-texts-updates-a-standing-index-and-creates-another",
        "shelf-texts-creates-new-index-with-library-fallback-and-rewritten-text",
        "shelf-texts-with-no-shelf-placement-answers-nothing",
        "crate-root-declaring-appends-new-levels",
        "crate-root-declaring-skips-a-level-already-declared",
        "crate-root-text-replaces-declaration-and-carries-attributes",
        "crate-root-text-returns-same-when-no-declaration",
        "crate-root-text-handles-plain-mod-and-already-declared-target",
        "crate-root-text-drops-old-declaration-when-target-already-declared",
        "manifest-text-rewrites-source-root-prefix",
        "drop-one-parent-shortens-paths-at-src-root",
        "drop-one-parent-at-src-level-removes-the-only-parent",
        "crate-roots-text-whole-folder-goes",
        "crate-roots-text-some-files-leaving-declares-missing-targets",
        "crate-roots-text-without-leaving-files-keeps-text",
        "plan-item-list-renames-keys-and-takes-level",
        "plan-item-list-renames-keys-under-old-module-path",
        "rewritten-item-rows-renames-matching-keys",
        "rewritten-item-rows-answers-sentinel-when-no-key-changes",
        "reexports-of-files-leaving-reads-use-items-longest-first",
        "reexports-of-files-leaving-without-old-index-answers-nothing",
        "reexports-for-whole-moved-folder-reads-indexes-and-splits",
        "reexports-for-standing-folder-keeps-old-index-reexports",
        "plan-old-top-docs-appends-records-under-source-and-commit",
        "plan-old-top-docs-answers-sentinel-without-records",
        "plan-old-top-docs-refuses-when-the-page-is-missing",
        "the-index-of-one-target-folder-writes-wrong-list",
        "the-index-of-one-target-folder-keeps-correct-list",
        "the-index-of-one-target-folder-answers-no-index-for-another-target",
        "the-index-of-one-target-folder-merges-standing-and-other-index",
        "the-index-of-one-target-folder-refuses-unsplit-line-on-merge",
        "the-indexes-of-files-leaving-splits-new-indexes-and-rewrites-old",
        "the-indexes-of-files-leaving-merges-a-standing-target-index",
        "the-indexes-of-files-leaving-without-old-index-answers-nothing",
        "the-indexes-of-files-leaving-refuses-target-without-a-sentence",
        "the-indexes-of-files-leaving-refuses-target-with-no-placed-line",
        "plan-indexes-writes-a-wrong-list",
        "plan-indexes-keeps-a-correct-list",
        "plan-indexes-answers-nothing-without-an-index",
        "plan-indexes-delegates-when-files-are-leaving",
        "plan-indexes-merges-a-split-into-standing-index-and-declares-child-folders",
    ] {
        run_case(name);
    }
}

/// Captured case:
/// index-list-reads-every-entry (indexListOf).
#[test]
fn index_list_reads_every_entry() {
    run_case("index-list-reads-every-entry");
}

/// Captured case:
/// index-list-stops-at-first-non-doc-line (indexListOf).
#[test]
fn index_list_stops_at_first_non_doc_line() {
    run_case("index-list-stops-at-first-non-doc-line");
}

/// Captured case:
/// index-list-with-no-top-doc-is-empty (indexListOf).
#[test]
fn index_list_with_no_top_doc_is_empty() {
    run_case("index-list-with-no-top-doc-is-empty");
}

/// Captured case:
/// dependency-order-places-used-modules-first (dependencyOrder).
#[test]
fn dependency_order_places_used_modules_first() {
    run_case("dependency-order-places-used-modules-first");
}

/// Captured case:
/// dependency-order-breaks-a-loop (dependencyOrder).
#[test]
fn dependency_order_breaks_a_loop() {
    run_case("dependency-order-breaks-a-loop");
}

/// Captured case:
/// dependency-order-reads-comments-and-strings-like-the-ts-scan (dependencyOrder).
#[test]
fn dependency_order_reads_comments_and_strings_like_the_ts_scan() {
    run_case("dependency-order-reads-comments-and-strings-like-the-ts-scan");
}

/// Captured case:
/// index-with-list-replaces-existing-list-and-keeps-notes (indexWithList).
#[test]
fn index_with_list_replaces_existing_list_and_keeps_notes() {
    run_case("index-with-list-replaces-existing-list-and-keeps-notes");
}

/// Captured case:
/// index-with-list-adds-marker-when-absent (indexWithList).
#[test]
fn index_with_list_adds_marker_when_absent() {
    run_case("index-with-list-adds-marker-when-absent");
}

/// Captured case:
/// entry-line-with-empty-sentence (entryLine).
#[test]
fn entry_line_with_empty_sentence() {
    run_case("entry-line-with-empty-sentence");
}

/// Captured case:
/// entry-line-trims-sentence-punctuation (entryLine).
#[test]
fn entry_line_trims_sentence_punctuation() {
    run_case("entry-line-trims-sentence-punctuation");
}

/// Captured case:
/// entry-line-keeps-colon-for-punctuation-only-sentence (entryLine).
#[test]
fn entry_line_keeps_colon_for_punctuation_only_sentence() {
    run_case("entry-line-keeps-colon-for-punctuation-only-sentence");
}

/// Captured case:
/// doc-entries-keeps-entries-and-continuations (docEntriesOf).
#[test]
fn doc_entries_keeps_entries_and_continuations() {
    run_case("doc-entries-keeps-entries-and-continuations");
}

/// Captured case:
/// index-with-entries-replaces-list-and-drops-blanks-before-body (indexWithEntries).
#[test]
fn index_with_entries_replaces_list_and_drops_blanks_before_body() {
    run_case("index-with-entries-replaces-list-and-drops-blanks-before-body");
}

/// Captured case:
/// index-with-entries-when-marker-line-holds-both-words (indexWithEntries).
#[test]
fn index_with_entries_when_marker_line_holds_both_words() {
    run_case("index-with-entries-when-marker-line-holds-both-words");
}

/// Captured case:
/// index-with-entries-adds-marker-when-absent (indexWithEntries).
#[test]
fn index_with_entries_adds_marker_when_absent() {
    run_case("index-with-entries-adds-marker-when-absent");
}

/// Captured case:
/// doc-lines-breaks-long-sentence-at-commas-and-colons (docLinesOf).
#[test]
fn doc_lines_breaks_long_sentence_at_commas_and_colons() {
    run_case("doc-lines-breaks-long-sentence-at-commas-and-colons");
}

/// Captured case:
/// doc-lines-custom-limit-splits-a-long-clause-at-spaces (docLinesOf).
#[test]
fn doc_lines_custom_limit_splits_a_long_clause_at_spaces() {
    run_case("doc-lines-custom-limit-splits-a-long-clause-at-spaces");
}

/// Captured case:
/// doc-lines-long-clause-without-a-space-stays-whole (docLinesOf).
#[test]
fn doc_lines_long_clause_without_a_space_stays_whole() {
    run_case("doc-lines-long-clause-without-a-space-stays-whole");
}

/// Captured case:
/// doc-lines-empty-sentence-has-no-lines (docLinesOf).
#[test]
fn doc_lines_empty_sentence_has_no_lines() {
    run_case("doc-lines-empty-sentence-has-no-lines");
}

/// Captured case:
/// doc-lines-short-sentence-is-one-line (docLinesOf).
#[test]
fn doc_lines_short_sentence_is_one_line() {
    run_case("doc-lines-short-sentence-is-one-line");
}

/// Captured case:
/// manifest-text-rewrites-source-root-prefix (manifestText).
#[test]
fn manifest_text_rewrites_source_root_prefix() {
    run_case("manifest-text-rewrites-source-root-prefix");
}

/// Captured case:
/// drop-one-parent-shortens-paths-at-src-root (dropOneParent).
#[test]
fn drop_one_parent_shortens_paths_at_src_root() {
    run_case("drop-one-parent-shortens-paths-at-src-root");
}

/// Captured case:
/// drop-one-parent-at-src-level-removes-the-only-parent (dropOneParent).
#[test]
fn drop_one_parent_at_src_level_removes_the_only_parent() {
    run_case("drop-one-parent-at-src-level-removes-the-only-parent");
}
