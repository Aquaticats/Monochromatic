//! What:
//! What `before-enter` hands to the package that writes start files.
//! Why:
//! The line and the old command must match what the README and the shells use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('offering the start line', () => {});
//! ```

/// What:
/// The part under test.
/// Why:
/// It builds the `before-enter` tool description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tool } from './offering_the_start_line.ts';
/// ```
use super::tool;

/// What:
/// `before-enter` has a hook for every shell,
/// its line starts the init command,
/// it is for a person only,
/// and the old `hook` command's lines are replaced.
/// Why:
/// Every one of these is a promise the start files depend on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(described.shells.map((s) => s.name())).toEqual(['fish', 'bash', 'zsh', 'pwsh']);
/// ```
#[test]
fn before_enter_offers_every_shell_from_its_init_command() {
    let described = tool();
    assert_eq!(described.name, "before-enter");
    assert_eq!(described.comment, super::COMMENT);
    assert_eq!(described.how_it_is_started, "before-enter init");
    assert_eq!(
        described
            .shells
            .iter()
            .map(|shell| return shell.name())
            .collect::<Vec<&str>>(),
        vec!["fish", "bash", "zsh", "pwsh"]
    );
    assert!(!described.also_without_a_prompt);
    assert_eq!(described.earlier_start_commands, ["before-enter hook"]);
}
