//! Captured TypeScript source-move visibility cases replayed against the Rust port.

use monochromatic_empty_home as _;

mod source_move_visibility_corpus_support;

use source_move_visibility_corpus_support::run_case;

/// Captured case:
/// entry-names-sorted.
#[test]
fn entry_names_sorted() {
    run_case("entry-names-sorted");
}

/// Captured case:
/// folders-under-lists-source-folders.
#[test]
fn folders_under_lists_source_folders() {
    run_case("folders-under-lists-source-folders");
}

/// Captured case:
/// folders-used-old-folder-skipped.
#[test]
fn folders_used_old_folder_skipped() {
    run_case("folders-used-old-folder-skipped");
}

/// Captured case:
/// folders-used-reads-paths.
#[test]
fn folders_used_reads_paths() {
    run_case("folders-used-reads-paths");
}

/// Captured case:
/// is-a-link-broken-symlink.
#[test]
fn is_a_link_broken_symlink() {
    run_case("is-a-link-broken-symlink");
}

/// Captured case:
/// is-a-link-file.
#[test]
fn is_a_link_file() {
    run_case("is-a-link-file");
}

/// Captured case:
/// is-a-link-folder.
#[test]
fn is_a_link_folder() {
    run_case("is-a-link-folder");
}

/// Captured case:
/// is-a-link-missing.
#[test]
fn is_a_link_missing() {
    run_case("is-a-link-missing");
}

/// Captured case:
/// is-a-link-symlink.
#[test]
fn is_a_link_symlink() {
    run_case("is-a-link-symlink");
}

/// Captured case:
/// link-moves-leaving-files.
#[test]
fn link_moves_leaving_files() {
    run_case("link-moves-leaving-files");
}

/// Captured case:
/// link-moves-leaving-no-uses-folder.
#[test]
fn link_moves_leaving_no_uses_folder() {
    run_case("link-moves-leaving-no-uses-folder");
}

/// Captured case:
/// link-moves-whole-folder.
#[test]
fn link_moves_whole_folder() {
    run_case("link-moves-whole-folder");
}

/// Captured case:
/// link-moves-whole-folder-level-take.
#[test]
fn link_moves_whole_folder_level_take() {
    run_case("link-moves-whole-folder-level-take");
}

/// Captured case:
/// link-moves-whole-folder-no-target-use.
#[test]
fn link_moves_whole_folder_no_target_use() {
    run_case("link-moves-whole-folder-no-target-use");
}

/// Captured case:
/// links-already-aimed-different-target.
#[test]
fn links_already_aimed_different_target() {
    run_case("links-already-aimed-different-target");
}

/// Captured case:
/// links-already-aimed-folder-path-fallback.
#[test]
fn links_already_aimed_folder_path_fallback() {
    run_case("links-already-aimed-folder-path-fallback");
}

/// Captured case:
/// links-already-aimed-kept-inside-move.
#[test]
fn links_already_aimed_kept_inside_move() {
    run_case("links-already-aimed-kept-inside-move");
}

/// Captured case:
/// links-already-aimed-not-links.
#[test]
fn links_already_aimed_not_links() {
    run_case("links-already-aimed-not-links");
}

/// Captured case:
/// links-already-aimed-outside-level-take.
#[test]
fn links_already_aimed_outside_level_take() {
    run_case("links-already-aimed-outside-level-take");
}

/// Captured case:
/// links-already-aimed-outside-no-level.
#[test]
fn links_already_aimed_outside_no_level() {
    run_case("links-already-aimed-outside-no-level");
}

/// Captured case:
/// links-already-aimed-same-path.
#[test]
fn links_already_aimed_same_path() {
    run_case("links-already-aimed-same-path");
}

/// Captured case:
/// narrow-items-all-shapes.
#[test]
fn narrow_items_all_shapes() {
    run_case("narrow-items-all-shapes");
}

/// Captured case:
/// narrow-items-values-and-modifiers.
#[test]
fn narrow_items_values_and_modifiers() {
    run_case("narrow-items-values-and-modifiers");
}

/// Captured case:
/// refuse-collisions-broken-symlink-target-allowed.
#[test]
fn refuse_collisions_broken_symlink_target_allowed() {
    run_case("refuse-collisions-broken-symlink-target-allowed");
}

/// Captured case:
/// refuse-collisions-existing-target-file.
#[test]
fn refuse_collisions_existing_target_file() {
    run_case("refuse-collisions-existing-target-file");
}

/// Captured case:
/// refuse-collisions-index-and-file-same-target.
#[test]
fn refuse_collisions_index_and_file_same_target() {
    run_case("refuse-collisions-index-and-file-same-target");
}

/// Captured case:
/// refuse-collisions-index-onto-index-skips.
#[test]
fn refuse_collisions_index_onto_index_skips() {
    run_case("refuse-collisions-index-onto-index-skips");
}

/// Captured case:
/// refuse-collisions-same-source-target-skips.
#[test]
fn refuse_collisions_same_source_target_skips() {
    run_case("refuse-collisions-same-source-target-skips");
}

/// Captured case:
/// refuse-collisions-symlink-to-existing-target.
#[test]
fn refuse_collisions_symlink_to_existing_target() {
    run_case("refuse-collisions-symlink-to-existing-target");
}

/// Captured case:
/// refuse-collisions-two-indexes-allowed.
#[test]
fn refuse_collisions_two_indexes_allowed() {
    run_case("refuse-collisions-two-indexes-allowed");
}

/// Captured case:
/// refuse-collisions-two-sources-same-target.
#[test]
fn refuse_collisions_two_sources_same_target() {
    run_case("refuse-collisions-two-sources-same-target");
}

/// Captured case:
/// refuse-taken-link-names-duplicate-targets.
#[test]
fn refuse_taken_link_names_duplicate_targets() {
    run_case("refuse-taken-link-names-duplicate-targets");
}

/// Captured case:
/// refuse-taken-link-names-existing-broken-symlink.
#[test]
fn refuse_taken_link_names_existing_broken_symlink() {
    run_case("refuse-taken-link-names-existing-broken-symlink");
}

/// Captured case:
/// refuse-taken-link-names-existing-file.
#[test]
fn refuse_taken_link_names_existing_file() {
    run_case("refuse-taken-link-names-existing-file");
}

/// Captured case:
/// refuse-taken-link-names-freed-target.
#[test]
fn refuse_taken_link_names_freed_target() {
    run_case("refuse-taken-link-names-freed-target");
}

/// Captured case:
/// refuse-taken-link-names-non-link-from.
#[test]
fn refuse_taken_link_names_non_link_from() {
    run_case("refuse-taken-link-names-non-link-from");
}

/// Captured case:
/// refuse-taken-link-names-ok.
#[test]
fn refuse_taken_link_names_ok() {
    run_case("refuse-taken-link-names-ok");
}

/// Captured case:
/// refuse-taken-link-names-same-path.
#[test]
fn refuse_taken_link_names_same_path() {
    run_case("refuse-taken-link-names-same-path");
}

/// Captured case:
/// restricted-fields-all-types.
#[test]
fn restricted_fields_all_types() {
    run_case("restricted-fields-all-types");
}

/// Captured case:
/// retired-index-child-files-placed.
#[test]
fn retired_index_child_files_placed() {
    run_case("retired-index-child-files-placed");
}

/// Captured case:
/// retired-index-child-folder-missing.
#[test]
fn retired_index_child_folder_missing() {
    run_case("retired-index-child-folder-missing");
}

/// Captured case:
/// retired-index-child-still-stands.
#[test]
fn retired_index_child_still_stands() {
    run_case("retired-index-child-still-stands");
}

/// Captured case:
/// retired-index-multiple-first-leaves-second-stands.
#[test]
fn retired_index_multiple_first_leaves_second_stands() {
    run_case("retired-index-multiple-first-leaves-second-stands");
}

/// Captured case:
/// uses-folder-fallback-target-and-boundary.
#[test]
fn uses_folder_fallback_target_and_boundary() {
    run_case("uses-folder-fallback-target-and-boundary");
}

/// Captured case:
/// uses-folder-false-without-match.
#[test]
fn uses_folder_false_without_match() {
    run_case("uses-folder-false-without-match");
}

/// Captured case:
/// uses-folder-matches-module-path.
#[test]
fn uses_folder_matches_module_path() {
    run_case("uses-folder-matches-module-path");
}

/// Captured case:
/// widened-text-fields-already-wide-type.
#[test]
fn widened_text_fields_already_wide_type() {
    run_case("widened-text-fields-already-wide-type");
}

/// Captured case:
/// widened-text-fields-narrow-type-kept.
#[test]
fn widened_text_fields_narrow_type_kept() {
    run_case("widened-text-fields-narrow-type-kept");
}

/// Captured case:
/// widened-text-fields-only-wide-type-no-narrow.
#[test]
fn widened_text_fields_only_wide_type_no_narrow() {
    run_case("widened-text-fields-only-wide-type-no-narrow");
}

/// Captured case:
/// widened-text-fields-type-widened.
#[test]
fn widened_text_fields_type_widened() {
    run_case("widened-text-fields-type-widened");
}

/// Captured case:
/// widened-text-indented-declaration.
#[test]
fn widened_text_indented_declaration() {
    run_case("widened-text-indented-declaration");
}

/// Captured case:
/// widened-text-missing-line-in-current-text.
#[test]
fn widened_text_missing_line_in_current_text() {
    run_case("widened-text-missing-line-in-current-text");
}

/// Captured case:
/// widened-text-moved-sources-other-old-folder.
#[test]
fn widened_text_moved_sources_other_old_folder() {
    run_case("widened-text-moved-sources-other-old-folder");
}

/// Captured case:
/// widened-text-moved-sources-same-old-folder.
#[test]
fn widened_text_moved_sources_same_old_folder() {
    run_case("widened-text-moved-sources-same-old-folder");
}

/// Captured case:
/// widened-text-no-narrow-items.
#[test]
fn widened_text_no_narrow_items() {
    run_case("widened-text-no-narrow-items");
}

/// Captured case:
/// widened-text-other-folder-user.
#[test]
fn widened_text_other_folder_user() {
    run_case("widened-text-other-folder-user");
}

/// Captured case:
/// widened-text-root-file-default-folder.
#[test]
fn widened_text_root_file_default_folder() {
    run_case("widened-text-root-file-default-folder");
}

/// Captured case:
/// widened-text-same-folder-user.
#[test]
fn widened_text_same_folder_user() {
    run_case("widened-text-same-folder-user");
}

/// Captured case:
/// widened-text-sorts-and-skips.
#[test]
fn widened_text_sorts_and_skips() {
    run_case("widened-text-sorts-and-skips");
}

/// Captured case:
/// widened-text-word-boundary.
#[test]
fn widened_text_word_boundary() {
    run_case("widened-text-word-boundary");
}

/// Captured case:
/// widening-of-the-move-tree.
#[test]
fn widening_of_the_move_tree() {
    run_case("widening-of-the-move-tree");
}

/// Captured case:
/// widening-summary-counts.
#[test]
fn widening_summary_counts() {
    run_case("widening-summary-counts");
}

/// Captured case:
/// widenings-of-tree.
#[test]
fn widenings_of_tree() {
    run_case("widenings-of-tree");
}

/// Captured case:
/// widenings-of-tree-moved-sources.
#[test]
fn widenings_of_tree_moved_sources() {
    run_case("widenings-of-tree-moved-sources");
}

/// Captured case:
/// widenings-of-tree-moved-sources-same-folder.
#[test]
fn widenings_of_tree_moved_sources_same_folder() {
    run_case("widenings-of-tree-moved-sources-same-folder");
}
