//! What:
//! What a tool hands this package.
//! Why:
//! The tool says which shells it has a hook for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('a tool with a hook', () => {});
//! ```

/// What:
/// The type under test and the shells.
/// Why:
/// Every test builds one tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tool } from './a_tool_with_a_hook.ts';
/// import { Shell } from './the_shells.ts';
/// ```
use super::Tool;
use crate::the_shells::Shell;

/// What:
/// A tool can name commands that started its hook before.
/// Why:
/// An old line has to be replaced when the current line is put in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(tool.earlierStartCommands).toEqual(['demo hook']);
/// ```
#[test]
fn it_remembers_earlier_start_commands() {
    let tool = Tool::new(
        "demo",
        "# loads demo. To change that, type: demo init",
        "demo init",
        &[Shell::Fish],
    )
    .replacing_earlier_start_commands(&["demo hook"]);
    assert_eq!(tool.earlier_start_commands, ["demo hook"]);
}

/// What:
/// A tool can name a folder its line puts on `PATH` before it checks the program.
/// Why:
/// A program whose link stands in that folder must be found there by a new terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(tool.putting_a_folder_on_path('$HOME/.local/bin').folderToPutOnPath).toBe('$HOME/.local/bin');
/// ```
#[test]
fn it_remembers_the_folder_to_put_on_path() {
    let tool = Tool::new(
        "demo",
        "# loads demo. To change that, type: demo init",
        "demo init",
        &[Shell::Fish],
    )
    .putting_a_folder_on_path("$HOME/.local/bin");
    assert_eq!(
        tool.folder_to_put_on_path.as_deref(),
        Some("$HOME/.local/bin")
    );
}

/// A tool knows which shells have its hook.
#[test]
fn it_knows_its_shells() {
    let tool = Tool::new(
        "demo",
        "# loads demo. To change that, type: demo init",
        "demo init",
        &[Shell::Fish, Shell::Bash],
    );
    assert!(tool.has_a_hook_for(Shell::Fish));
    assert!(tool.has_a_hook_for(Shell::Bash));
    assert!(!tool.has_a_hook_for(Shell::Zsh));
    assert!(!tool.has_a_hook_for(Shell::Pwsh));
}
