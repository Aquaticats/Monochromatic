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
