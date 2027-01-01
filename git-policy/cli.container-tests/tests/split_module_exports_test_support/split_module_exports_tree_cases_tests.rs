//! What:
//!  The captured disposable-tree round 6 tests.
//! Why:
//!  Each named TypeScript test keeps its own Rust test name and replays its captured calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the assigned the-crate-split-rounds-left-re-exports-in-a-text-and-of-an-inline-module suite
//! ```

/// Import the named case replay helper.
use crate::replay::replay_named_case;

#[test]
fn a_pub_use_line_written_inside_a_text_literal_is_no_re_export_of_another_file_s_name() {
    replay_named_case(
        "a pub use line written inside a text literal is no re-export of another file's name",
    );
}

#[test]
fn a_pub_use_of_a_module_written_inside_the_same_file_is_no_re_export_of_another_file_s_name() {
    replay_named_case(
        "a pub use of a module written inside the same file is no re-export of another file's name",
    );
}

#[test]
fn a_body_written_inside_a_block_comment_excuses_nothing_and_the_mod_the_code_declares_is_counted()
{
    replay_named_case(
        "a body written inside a block comment excuses nothing, and the mod the code declares is counted",
    );
}

#[test]
fn a_body_nested_in_another_module_excuses_no_re_export_at_the_file_s_own_level_where_the_name_is_a_file()
 {
    replay_named_case(
        "a body nested in another module excuses no re-export at the file's own level, where the name is a file",
    );
}

#[test]
fn a_body_declared_for_one_platform_excuses_no_re_export_while_another_platform_names_a_file_of_that_name()
 {
    replay_named_case(
        "a body declared for one platform excuses no re-export while another platform names a file of that name",
    );
}

#[test]
fn a_body_that_declares_a_file_module_two_names_deep_is_no_module_the_line_stays_inside_so_the_line_counts()
 {
    replay_named_case(
        "a body that declares a file module two names deep is no module the line stays inside, so the line counts",
    );
}

#[test]
fn the_same_with_the_file_module_published_to_its_parent_only_which_still_names_another_file() {
    replay_named_case(
        "the same with the file module published to its parent only, which still names another file",
    );
}

#[test]
fn the_same_written_as_one_brace_list_whose_entries_both_reach_through_the_file_module() {
    replay_named_case(
        "the same written as one brace list whose entries both reach through the file module",
    );
}

#[test]
fn a_file_module_two_bodies_deep_is_counted_and_the_body_s_own_item_beside_it_is_left_out() {
    replay_named_case(
        "a file module two bodies deep is counted, and the body's own item beside it is left out",
    );
}

#[test]
fn a_body_in_one_sibling_module_excuses_nothing_in_another_at_the_same_depth() {
    replay_named_case("a body in one sibling module excuses nothing in another at the same depth");
}

#[test]
fn a_body_written_inside_a_macro_rules_body_of_parentheses_declares_no_module_so_the_line_counts() {
    replay_named_case(
        "a body written inside a macro_rules! body of parentheses declares no module, so the line counts",
    );
}

#[test]
fn the_same_inside_a_macro_rules_body_of_square_brackets() {
    replay_named_case("the same inside a macro_rules! body of square brackets");
}

#[test]
fn a_pub_use_of_another_file_s_name_is_still_counted_and_names_the_file_that_holds_it() {
    replay_named_case(
        "a pub use of another file's name is still counted, and names the file that holds it",
    );
}
