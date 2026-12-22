//! What:
//!  The direct blanking,
//!  inline module shape and re-export path tests.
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
fn blanks_a_string_a_raw_string_a_character_literal_and_a_comment_of_either_kind_and_keeps_every_line()
 {
    replay_named_case(
        "blanks a string, a raw string, a character literal and a comment of either kind, and keeps every line",
    );
}

#[test]
fn blanks_a_note_that_holds_an_unbalanced_quote_and_no_line_below_it_which_a_copy_of_the_note_would_eat()
 {
    replay_named_case(
        "blanks a note that holds an unbalanced quote, and no line below it, which a copy of the note would eat",
    );
}

#[test]
fn gives_each_mod_the_body_it_stands_in_and_the_body_it_opens_and_each_line_the_body_it_starts_in()
{
    replay_named_case(
        "gives each mod the body it stands in and the body it opens, and each line the body it starts in",
    );
}

#[test]
fn reads_a_mod_written_inside_a_macro_rules_body_of_any_delimiter_as_no_declaration() {
    replay_named_case(
        "reads a mod written inside a macro_rules! body of any delimiter as no declaration",
    );
}

#[test]
fn leaves_out_a_path_that_stays_inside_a_body_of_the_file_by_its_name_or_after_self() {
    replay_named_case(
        "leaves out a path that stays inside a body of the file, by its name or after `self::`",
    );
}

#[test]
fn counts_a_path_of_another_file_a_path_above_the_file_and_a_name_the_body_does_not_hold() {
    replay_named_case(
        "counts a path of another file, a path above the file, and a name the body does not hold",
    );
}

#[test]
fn counts_a_body_declared_in_another_body_and_one_beside_a_mod_name_of_the_same_name() {
    replay_named_case(
        "counts a body declared in another body, and one beside a `mod name;` of the same name",
    );
}

#[test]
fn counts_a_statement_whose_body_declares_a_file_module_further_along_the_path_and_leaves_out_a_body_item()
 {
    replay_named_case(
        "counts a statement whose body declares a file module further along the path, and leaves out a body item",
    );
}

#[test]
fn counts_a_brace_list_with_one_entry_that_counts_and_leaves_out_one_whose_every_entry_stays_inside()
 {
    replay_named_case(
        "counts a brace list with one entry that counts, and leaves out one whose every entry stays inside",
    );
}
