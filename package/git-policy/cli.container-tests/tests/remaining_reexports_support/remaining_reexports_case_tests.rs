//! What:
//!  The captured remaining re-export cases run through the real round six
//!  function.
//! Why:
//!  Each named TypeScript test keeps its own Rust test and compares its whole
//!  captured reading.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the assigned the-crate-split-rounds-left-re-exports-in-a-text-and-of-an-inline-module suite
//! ```

/// Import the captured case runner.
use crate::support::runner::check_case;

/// Captured TypeScript case:
/// a pub use line written inside a text literal is no re-export of another file's name
#[test]
fn round_six_captured_a_pub_use_line_written_inside_a_text_literal_is_no_re_export_of_another_file_s_name()
 {
    check_case(
        "a pub use line written inside a text literal is no re-export of another file's name",
    );
}

/// Captured TypeScript case:
/// a pub use of a module written inside the same file is no re-export of another file's name
#[test]
fn round_six_captured_a_pub_use_of_a_module_written_inside_the_same_file_is_no_re_export_of_another_file_s_name()
 {
    check_case(
        "a pub use of a module written inside the same file is no re-export of another file's name",
    );
}

/// Captured TypeScript case:
/// a body written inside a block comment excuses nothing,
/// and the mod the code declares is counted
#[test]
fn round_six_captured_a_body_written_inside_a_block_comment_excuses_nothing_and_the_mod_the_code_declares_is_counted()
 {
    check_case(
        "a body written inside a block comment excuses nothing, and the mod the code declares is counted",
    );
}

/// Captured TypeScript case:
/// a body nested in another module excuses no re-export at the file's own level,
/// where the name is a file
#[test]
fn round_six_captured_a_body_nested_in_another_module_excuses_no_re_export_at_the_file_s_own_level_where_the_name_is_a_file()
 {
    check_case(
        "a body nested in another module excuses no re-export at the file's own level, where the name is a file",
    );
}

/// Captured TypeScript case:
/// a body declared for one platform excuses no re-export while another platform names a file of that name
#[test]
fn round_six_captured_a_body_declared_for_one_platform_excuses_no_re_export_while_another_platform_names_a_file_of_that_name()
 {
    check_case(
        "a body declared for one platform excuses no re-export while another platform names a file of that name",
    );
}

/// Captured TypeScript case:
/// a body that declares a file module two names deep is no module the line stays inside,
/// so the line counts
#[test]
fn round_six_captured_a_body_that_declares_a_file_module_two_names_deep_is_no_module_the_line_stays_inside_so_the_line_counts()
 {
    check_case(
        "a body that declares a file module two names deep is no module the line stays inside, so the line counts",
    );
}

/// Captured TypeScript case:
/// the same with the file module published to its parent only,
/// which still names another file
#[test]
fn round_six_captured_the_same_with_the_file_module_published_to_its_parent_only_which_still_names_another_file()
 {
    check_case(
        "the same with the file module published to its parent only, which still names another file",
    );
}

/// Captured TypeScript case:
/// the same written as one brace list whose entries both reach through the file module
#[test]
fn round_six_captured_the_same_written_as_one_brace_list_whose_entries_both_reach_through_the_file_module()
 {
    check_case(
        "the same written as one brace list whose entries both reach through the file module",
    );
}

/// Captured TypeScript case:
/// a file module two bodies deep is counted,
/// and the body's own item beside it is left out
#[test]
fn round_six_captured_a_file_module_two_bodies_deep_is_counted_and_the_body_s_own_item_beside_it_is_left_out()
 {
    check_case(
        "a file module two bodies deep is counted, and the body's own item beside it is left out",
    );
}

/// Captured TypeScript case:
/// a body in one sibling module excuses nothing in another at the same depth
#[test]
fn round_six_captured_a_body_in_one_sibling_module_excuses_nothing_in_another_at_the_same_depth() {
    check_case("a body in one sibling module excuses nothing in another at the same depth");
}

/// Captured TypeScript case:
/// a body written inside a macro_rules!
/// body of parentheses declares no module,
/// so the line counts
#[test]
fn round_six_captured_a_body_written_inside_a_macro_rules_body_of_parentheses_declares_no_module_so_the_line_counts()
 {
    check_case(
        "a body written inside a macro_rules! body of parentheses declares no module, so the line counts",
    );
}

/// Captured TypeScript case:
/// the same inside a macro_rules!
/// body of square brackets
#[test]
fn round_six_captured_the_same_inside_a_macro_rules_body_of_square_brackets() {
    check_case("the same inside a macro_rules! body of square brackets");
}

/// Captured TypeScript case:
/// a pub use of another file's name is still counted,
/// and names the file that holds it
#[test]
fn round_six_captured_a_pub_use_of_another_file_s_name_is_still_counted_and_names_the_file_that_holds_it()
 {
    check_case(
        "a pub use of another file's name is still counted, and names the file that holds it",
    );
}

/// Captured TypeScript case:
/// two bodies of one name excuse nothing when the second holds a file module the path reaches
#[test]
fn round_six_captured_two_bodies_of_one_name_excuse_nothing_when_the_second_holds_a_file_module_the_path_reaches()
 {
    check_case(
        "two bodies of one name excuse nothing when the second holds a file module the path reaches",
    );
}

/// Captured TypeScript case:
/// the same two bodies excuse nothing when the path ends on the file module
#[test]
fn round_six_captured_the_same_two_bodies_excuse_nothing_when_the_path_ends_on_the_file_module() {
    check_case("the same two bodies excuse nothing when the path ends on the file module");
}

/// Captured TypeScript case:
/// two bodies of one name one level down excuse nothing when the second holds the file module
#[test]
fn round_six_captured_two_bodies_of_one_name_one_level_down_excuse_nothing_when_the_second_holds_the_file_module()
 {
    check_case(
        "two bodies of one name one level down excuse nothing when the second holds the file module",
    );
}

/// Captured TypeScript case:
/// three bodies of one name excuse nothing when only the third holds the file module
#[test]
fn round_six_captured_three_bodies_of_one_name_excuse_nothing_when_only_the_third_holds_the_file_module()
 {
    check_case("three bodies of one name excuse nothing when only the third holds the file module");
}

/// Captured TypeScript case:
/// a glob over a body that declares a file module publishes that module,
/// so it counts
#[test]
fn round_six_captured_a_glob_over_a_body_that_declares_a_file_module_publishes_that_module_so_it_counts()
 {
    check_case(
        "a glob over a body that declares a file module publishes that module, so it counts",
    );
}

/// Captured TypeScript case:
/// one body of items keeps a glob over it left out,
/// and so does a path through two bodies to an item
#[test]
fn round_six_captured_one_body_of_items_keeps_a_glob_over_it_left_out_and_so_does_a_path_through_two_bodies_to_an_item()
 {
    check_case(
        "one body of items keeps a glob over it left out, and so does a path through two bodies to an item",
    );
}

/// Captured TypeScript case:
/// a macro a body holds makes its walk uncertain,
/// so a glob over that body counts
#[test]
fn round_six_captured_a_macro_a_body_holds_makes_its_walk_uncertain_so_a_glob_over_that_body_counts()
 {
    check_case("a macro a body holds makes its walk uncertain, so a glob over that body counts");
}

/// Captured TypeScript case:
/// an import of a visibility the plan does not read makes the outer line count
#[test]
fn round_six_captured_an_import_of_a_visibility_the_plan_does_not_read_makes_the_outer_line_count()
{
    check_case("an import of a visibility the plan does not read makes the outer line count");
}

/// Captured TypeScript case:
/// an import of one of the three visibilities counts inside the body,
/// and the line that names it counts too
#[test]
fn round_six_captured_an_import_of_one_of_the_three_visibilities_counts_inside_the_body_and_the_line_that_names_it_counts_too()
 {
    check_case(
        "an import of one of the three visibilities counts inside the body, and the line that names it counts too",
    );
}

/// Captured TypeScript case:
/// a private import of the body makes the line that names it count
#[test]
fn round_six_captured_a_private_import_of_the_body_makes_the_line_that_names_it_count() {
    check_case("a private import of the body makes the line that names it count");
}

/// Captured TypeScript case:
/// a name a body imports under another name is no item of it either
#[test]
fn round_six_captured_a_name_a_body_imports_under_another_name_is_no_item_of_it_either() {
    check_case("a name a body imports under another name is no item of it either");
}

/// Captured TypeScript case:
/// a brace list whose one entry is an import of the body counts,
/// beside the entry that is an item
#[test]
fn round_six_captured_a_brace_list_whose_one_entry_is_an_import_of_the_body_counts_beside_the_entry_that_is_an_item()
 {
    check_case(
        "a brace list whose one entry is an import of the body counts, beside the entry that is an item",
    );
}

/// Captured TypeScript case:
/// a glob over a body that imports a name under a visibility publishes it,
/// so it counts
#[test]
fn round_six_captured_a_glob_over_a_body_that_imports_a_name_under_a_visibility_publishes_it_so_it_counts()
 {
    check_case(
        "a glob over a body that imports a name under a visibility publishes it, so it counts",
    );
}

/// Captured TypeScript case:
/// one item by each keyword the rule reads,
/// and a glob over items with private imports only,
/// stay left out
#[test]
fn round_six_captured_one_item_by_each_keyword_the_rule_reads_and_a_glob_over_items_with_private_imports_only_stay_left_out()
 {
    check_case(
        "one item by each keyword the rule reads, and a glob over items with private imports only, stay left out",
    );
}

/// Captured TypeScript case:
/// the two real statements of the tree stay left out,
/// with their bodies as they stand
#[test]
fn round_six_captured_the_two_real_statements_of_the_tree_stay_left_out_with_their_bodies_as_they_stand()
 {
    check_case(
        "the two real statements of the tree stay left out, with their bodies as they stand",
    );
}

/// Captured TypeScript case:
/// a name the body declares as an item under one gate and as a module with no body under another counts
#[test]
fn round_six_captured_a_name_the_body_declares_as_an_item_under_one_gate_and_as_a_module_with_no_body_under_another_counts()
 {
    check_case(
        "a name the body declares as an item under one gate and as a module with no body under another counts",
    );
}

/// Captured TypeScript case:
/// the same name as one entry of a brace list counts,
/// beside the entry that is an item alone
#[test]
fn round_six_captured_the_same_name_as_one_entry_of_a_brace_list_counts_beside_the_entry_that_is_an_item_alone()
 {
    check_case(
        "the same name as one entry of a brace list counts, beside the entry that is an item alone",
    );
}

/// Captured TypeScript case:
/// an item of the body beside an import the body publishes under another gate makes the outer line count too
#[test]
fn round_six_captured_an_item_of_the_body_beside_an_import_the_body_publishes_under_another_gate_makes_the_outer_line_count_too()
 {
    check_case(
        "an item of the body beside an import the body publishes under another gate makes the outer line count too",
    );
}

/// Captured TypeScript case:
/// a const fn of the body is one declaration of its name,
/// so the line that names it stays left out
#[test]
fn round_six_captured_a_const_fn_of_the_body_is_one_declaration_of_its_name_so_the_line_that_names_it_stays_left_out()
 {
    check_case(
        "a const fn of the body is one declaration of its name, so the line that names it stays left out",
    );
}
