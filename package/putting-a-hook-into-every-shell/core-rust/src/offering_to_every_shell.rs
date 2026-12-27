//! What:
//! The list of shells,
//! the modes without a question,
//! and the offer when no shell has a tool's hook.
//! Why:
//! Nobody should have to find the right start file and copy a line into it,
//! and every caller names these steps through this one module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { everyShell, explainTheLine, noShell, takeTheLinesBack } from './modes_without_a_question.ts';
//! export { offerToEveryShell, somebodyIsThere } from './offering_the_list_of_shells.ts';
//! export { offerWhenNoShellHasIt, sentenceWhenNoShellHasIt, shellsWhoseFileHasNoLine } from './offering_to_a_tool_without_a_hooked_shell.ts';
//! ```

/// What:
/// The modes that write or remove the hook without asking anybody.
/// Why:
/// They stand in a file of their own and are offered from here,
/// so a caller finds every mode under one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { everyShell, explainTheLine, noShell, takeTheLinesBack } from './modes_without_a_question.ts';
/// ```
pub use crate::modes_without_a_question::{
    every_shell,
    explain_the_line,
    no_shell,
    take_the_lines_back,
};

/// What:
/// The list of shells and whether a person is there to tick it.
/// Why:
/// The list is shared by the modes and the offer when no shell has the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { offerToEveryShell, somebodyIsThere } from './offering_the_list_of_shells.ts';
/// ```
pub use crate::offering_the_list_of_shells::{
    offer_to_every_shell,
    somebody_is_there,
};

/// What:
/// The shells without the line,
/// the sentence for an agent,
/// and the one offer when none has it.
/// Why:
/// They share the tool and the start files of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { offerWhenNoShellHasIt, sentenceWhenNoShellHasIt, shellsWhoseFileHasNoLine } from './offering_to_a_tool_without_a_hooked_shell.ts';
/// ```
pub use crate::offering_to_a_tool_without_a_hooked_shell::{
    offer_when_no_shell_has_it,
    sentence_when_no_shell_has_it,
    shells_whose_file_has_no_line,
};

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // offering_to_every_shell.unit.test.ts
/// ```
#[cfg(test)]
#[path = "offering_to_every_shell_tests.rs"]
mod tests;
