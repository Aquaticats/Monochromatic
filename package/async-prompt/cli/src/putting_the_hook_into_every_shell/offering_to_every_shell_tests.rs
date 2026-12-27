//! What:
//! What `async-prompt` hands to the package that writes start files.
//! Why:
//! Its hook is for a person at a prompt only,
//! and the commands that run from the hook never offer the list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('offering to every shell', () => {});
//! ```

/// What:
/// The text type the offer check receives.
/// Why:
/// A typed command arrives as operating system text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// The part under test.
/// Why:
/// It builds the tool description and checks which commands offer the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMANDS_THAT_OFFER_THE_LIST, COMMENT, offerWhenAPersonUsesACommand, tool } from './offering_to_every_shell.ts';
/// ```
use super::{
    COMMANDS_THAT_OFFER_THE_LIST,
    COMMENT,
    offer_when_a_person_uses_a_command,
    tool,
};

/// `async-prompt` hands four shells,
/// keeps the hook for a prompt,
/// and names no earlier start command.
#[test]
fn async_prompt_offers_four_shells_and_counts_only_at_a_prompt() {
    let described = tool();
    assert_eq!(described.name, "async-prompt");
    assert_eq!(described.comment, COMMENT);
    assert_eq!(described.how_it_is_started, "async-prompt init");
    assert_eq!(
        described
            .shells
            .iter()
            .map(|shell| return shell.name())
            .collect::<Vec<&str>>(),
        vec!["fish", "bash", "zsh", "pwsh"]
    );
    assert!(!described.also_without_a_prompt);
    assert!(described.earlier_start_commands.is_empty());
}

/// The hook's own commands are not commands a person offers the list from.
#[test]
fn hook_commands_do_not_offer_the_list() {
    for command in ["start", "render", "worker", "init"] {
        assert!(
            !COMMANDS_THAT_OFFER_THE_LIST.contains(&command),
            "{command} must not offer the list"
        );
        assert!(
            offer_when_a_person_uses_a_command(&[OsString::from(command)]).is_ok(),
            "{command} must stay quiet"
        );
    }
}
