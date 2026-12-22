//! What:
//!  The captured one-text round 6 tests.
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
fn two_bodies_of_one_name_excuse_nothing_when_the_second_holds_a_file_module_the_path_reaches() {
    replay_named_case(
        "two bodies of one name excuse nothing when the second holds a file module the path reaches",
    );
}

#[test]
fn the_same_two_bodies_excuse_nothing_when_the_path_ends_on_the_file_module() {
    replay_named_case("the same two bodies excuse nothing when the path ends on the file module");
}

#[test]
fn two_bodies_of_one_name_one_level_down_excuse_nothing_when_the_second_holds_the_file_module() {
    replay_named_case(
        "two bodies of one name one level down excuse nothing when the second holds the file module",
    );
}

#[test]
fn three_bodies_of_one_name_excuse_nothing_when_only_the_third_holds_the_file_module() {
    replay_named_case(
        "three bodies of one name excuse nothing when only the third holds the file module",
    );
}

#[test]
fn a_glob_over_a_body_that_declares_a_file_module_publishes_that_module_so_it_counts() {
    replay_named_case(
        "a glob over a body that declares a file module publishes that module, so it counts",
    );
}

#[test]
fn one_body_of_items_keeps_a_glob_over_it_left_out_and_so_does_a_path_through_two_bodies_to_an_item()
 {
    replay_named_case(
        "one body of items keeps a glob over it left out, and so does a path through two bodies to an item",
    );
}

#[test]
fn a_macro_a_body_holds_makes_its_walk_uncertain_so_a_glob_over_that_body_counts() {
    replay_named_case(
        "a macro a body holds makes its walk uncertain, so a glob over that body counts",
    );
}

#[test]
fn an_import_of_a_visibility_the_plan_does_not_read_makes_the_outer_line_count() {
    replay_named_case(
        "an import of a visibility the plan does not read makes the outer line count",
    );
}

#[test]
fn an_import_of_one_of_the_three_visibilities_counts_inside_the_body_and_the_line_that_names_it_counts_too()
 {
    replay_named_case(
        "an import of one of the three visibilities counts inside the body, and the line that names it counts too",
    );
}

#[test]
fn a_private_import_of_the_body_makes_the_line_that_names_it_count() {
    replay_named_case("a private import of the body makes the line that names it count");
}

#[test]
fn a_name_a_body_imports_under_another_name_is_no_item_of_it_either() {
    replay_named_case("a name a body imports under another name is no item of it either");
}

#[test]
fn a_brace_list_whose_one_entry_is_an_import_of_the_body_counts_beside_the_entry_that_is_an_item() {
    replay_named_case(
        "a brace list whose one entry is an import of the body counts, beside the entry that is an item",
    );
}

#[test]
fn a_glob_over_a_body_that_imports_a_name_under_a_visibility_publishes_it_so_it_counts() {
    replay_named_case(
        "a glob over a body that imports a name under a visibility publishes it, so it counts",
    );
}

#[test]
fn one_item_by_each_keyword_the_rule_reads_and_a_glob_over_items_with_private_imports_only_stay_left_out()
 {
    replay_named_case(
        "one item by each keyword the rule reads, and a glob over items with private imports only, stay left out",
    );
}

#[test]
fn the_two_real_statements_of_the_tree_stay_left_out_with_their_bodies_as_they_stand() {
    replay_named_case(
        "the two real statements of the tree stay left out, with their bodies as they stand",
    );
}

#[test]
fn a_name_the_body_declares_as_an_item_under_one_gate_and_as_a_module_with_no_body_under_another_counts()
 {
    replay_named_case(
        "a name the body declares as an item under one gate and as a module with no body under another counts",
    );
}

#[test]
fn the_same_name_as_one_entry_of_a_brace_list_counts_beside_the_entry_that_is_an_item_alone() {
    replay_named_case(
        "the same name as one entry of a brace list counts, beside the entry that is an item alone",
    );
}

#[test]
fn an_item_of_the_body_beside_an_import_the_body_publishes_under_another_gate_makes_the_outer_line_count_too()
 {
    replay_named_case(
        "an item of the body beside an import the body publishes under another gate makes the outer line count too",
    );
}

#[test]
fn a_const_fn_of_the_body_is_one_declaration_of_its_name_so_the_line_that_names_it_stays_left_out()
{
    replay_named_case(
        "a const fn of the body is one declaration of its name, so the line that names it stays left out",
    );
}
