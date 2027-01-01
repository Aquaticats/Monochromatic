//! Execute the commands in user-facing messages with the same tool layout as an installation.
//! Test both project and account scope and check that the printed command repairs the reported state.

use monochromatic_empty_home as _;

/// A changed lock must give a runnable remedy outside a checkout.
#[path = "printed_remedy/the_warning_for_a_moved_global_lock_reaches_the_shadow.rs"]
mod the_warning_for_a_moved_global_lock_reaches_the_shadow;

/// The machine both scopes install into,
/// which the two parts below build.
#[path = "printed_remedy/a_machine_with_both_scopes_installed.rs"]
mod a_machine_with_both_scopes_installed;

/// The test that every printed sentence names a program its own install puts on `PATH`.
#[path = "printed_remedy/every_sentence_names_a_program_the_install_puts_on_path.rs"]
mod every_sentence_names_a_program_the_install_puts_on_path;

/// The test that the machine-global sentence's command runs as printed and clears the warning.
#[path = "printed_remedy/the_global_remedy_runs_as_printed_and_clears_the_warning.rs"]
mod the_global_remedy_runs_as_printed_and_clears_the_warning;

/// The controls that every sentence naming a command carries its own run's scope word.
#[path = "printed_remedy/every_sentence_names_the_scope_of_the_run_that_prints_it.rs"]
mod every_sentence_names_the_scope_of_the_run_that_prints_it;

/// The control that the three machine-wide sentences a disposable home can build run as printed.
#[path = "printed_remedy/the_global_sentences_run_as_printed_where_they_are_pasted.rs"]
mod the_global_sentences_run_as_printed_where_they_are_pasted;

/// The control that the refusal for a platform with no artifact row names the state and a step that settles it.
#[path = "printed_remedy/a_refusal_for_a_platform_with_no_row_names_a_step_that_works.rs"]
mod a_refusal_for_a_platform_with_no_row_names_a_step_that_works;

/// The controls that each machine-wide sentence's command runs where a person pastes it.
#[path = "printed_remedy/the_commands_of_a_machine_wide_sentence_run_outside_every_checkout.rs"]
mod the_commands_of_a_machine_wide_sentence_run_outside_every_checkout;

/// The control that every command the source prints is a site listed with the reason its scope is right.
#[path = "printed_remedy/every_command_the_source_prints_is_a_listed_site.rs"]
mod every_command_the_source_prints_is_a_listed_site;

/// The controls that the repairs printed when the record of locks cannot be read or written run as printed.
#[path = "printed_remedy/the_record_repairs_run_as_printed_where_they_are_pasted.rs"]
mod the_record_repairs_run_as_printed_where_they_are_pasted;

/// The reader of a printed command:
/// the words a shell's own parser makes of the text between two backticks.
#[path = "printed_remedy/the_words_a_shell_makes_of_a_printed_command.rs"]
mod the_words_a_shell_makes_of_a_printed_command;

/// The controls that a path printed in a sentence cannot end the line and one printed in a command reaches a shell as
/// one word.
#[path = "printed_remedy/a_path_in_a_printed_line_is_quoted_for_a_shell_or_shown_on_one_line.rs"]
mod a_path_in_a_printed_line_is_quoted_for_a_shell_or_shown_on_one_line;

/// The writer of the program files these tests start,
/// shared with the crate's other test binaries.
#[path = "written_programs/through_a_child_process.rs"]
mod through_a_child_process;

/// The tool the fixture locks:
/// a crate of this repository,
/// so the older-lock warning applies to it.
const TOOL_ID: &str = "cargo:monochromatic-demo-tool";

/// The version the fixture's global lock pins.
const LOCKED: &str = "0.0.1";

/// The version the fixture's global toolchain root holds,
/// which is newer than the pin and so raises the warning.
const INSTALLED: &str = "0.0.2";

/// The text of a stream of a finished command.
fn text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).to_string();
}

/// The command a warning prints,
/// which the sentence holds between backticks.
fn printed_command(warning: &str) -> String {
    let Some(open) = warning.find('`') else {
        panic!("the warning prints no command: {warning}");
    };
    let rest: &str = &warning[open + 1..];
    let Some(close) = rest.find('`') else {
        panic!("the warning's command has no closing backtick: {warning}");
    };
    return rest[..close].to_string();
}
