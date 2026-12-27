//! What:
//! What `async-prompt` hands to the package that writes start files.
//! Why:
//! Its hook is for a person at a prompt only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('offering to every shell', () => {});
//! ```

/// What:
/// The part under test.
/// Why:
/// It builds the tool description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMENT, tool } from './offering_to_every_shell.ts';
/// ```
use super::{
    COMMENT,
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
