//! Captured TypeScript source-move path cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod source_move_path_corpus_support;

use source_move_path_corpus_support::run_case;

/// Captured case braced-uses with its accepted and refused brace groups.
#[test]
fn braced_uses() {
    run_case("braced-uses");
}

/// Captured case carried-folders with single and split targets.
#[test]
fn carried_folders() {
    run_case("carried-folders");
}

/// Captured case changed-lines.
#[test]
fn changed_lines() {
    run_case("changed-lines");
}

/// Captured case crate-chains.
#[test]
fn crate_chains() {
    run_case("crate-chains");
}

/// Captured case declared-pairs over a fixture crate.
#[test]
fn declared_pairs() {
    run_case("declared-pairs");
}

/// Captured case every-entry-under.
#[test]
fn every_entry_under() {
    run_case("every-entry-under");
}

/// Captured case files-to-rewrite over a fixture crate.
#[test]
fn files_to_rewrite() {
    run_case("files-to-rewrite");
}

/// Captured case includes with relative and multiline macros.
#[test]
fn includes() {
    run_case("includes");
}

/// Captured case level-moves.
#[test]
fn level_moves() {
    run_case("level-moves");
}

/// Captured case new-text-level.
#[test]
fn new_text_level() {
    run_case("new-text-level");
}

/// Captured case new-text-refusal.
#[test]
fn new_text_refusal() {
    run_case("new-text-refusal");
}

/// Captured case new-text-removed.
#[test]
fn new_text_removed() {
    run_case("new-text-removed");
}

/// Captured case new-text-whole.
#[test]
fn new_text_whole() {
    run_case("new-text-whole");
}

/// Captured case path-attribute-rewrites.
#[test]
fn path_attribute_rewrites() {
    run_case("path-attribute-rewrites");
}

/// Captured case path-rewrites.
#[test]
fn path_rewrites() {
    run_case("path-rewrites");
}

/// Captured case path-spelling-helpers.
#[test]
fn path_spelling_helpers() {
    run_case("path-spelling-helpers");
}

/// Captured case replace-whole-path.
#[test]
fn replace_whole_path() {
    run_case("replace-whole-path");
}

/// Captured case rewrite-text including rejected and literal cases.
#[test]
fn rewrite_text() {
    run_case("rewrite-text");
}

/// Captured case source-file-predicates.
#[test]
fn source_file_predicates() {
    run_case("source-file-predicates");
}

/// Captured case source-texts-of.
#[test]
fn source_texts_of() {
    run_case("source-texts-of");
}

/// Captured case spellings-of-folder.
#[test]
fn spellings_of_folder() {
    run_case("spellings-of-folder");
}

/// Captured case spellings-that-disagree including refusals.
#[test]
fn spellings_that_disagree() {
    run_case("spellings-that-disagree");
}

/// Captured case spellings-that-disagree-absolute-path-argument-array:
/// a multi-line argument array holding an absolute path names no path folders.
#[test]
fn spellings_that_disagree_absolute_path_argument_array() {
    run_case("spellings-that-disagree-absolute-path-argument-array");
}

/// Captured case spellings-that-disagree-child-folder:
/// the child folder inside the carried folder needs no child-folder list to stay unreached.
#[test]
fn spellings_that_disagree_child_folder() {
    run_case("spellings-that-disagree-child-folder");
}

/// Captured case spellings-that-disagree-nested-run:
/// a joined run whose file stands two names after the folder is refused.
#[test]
fn spellings_that_disagree_nested_run() {
    run_case("spellings-that-disagree-nested-run");
}

/// Captured case spellings-that-disagree-single-line-absolute-path-array:
/// a single-line argument array holding an absolute path beside the folder name names no path folders.
#[test]
fn spellings_that_disagree_single_line_absolute_path_array() {
    run_case("spellings-that-disagree-single-line-absolute-path-array");
}

/// Captured case super-rewrites.
#[test]
fn super_rewrites() {
    run_case("super-rewrites");
}

/// Captured case use-names-kept.
#[test]
fn use_names_kept() {
    run_case("use-names-kept");
}
