//! What:
//! What `folder-variables` hands to the package that writes start files.
//! Why:
//! It has hooks for all four shells and replaces lines of the old command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('offering to every shell', () => {});
//! ```

/// What:
/// The part under test.
/// Why:
/// It builds the `folder-variables` tool description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tool } from './offering_to_every_shell.ts';
/// ```
use super::{
    COMMENT,
    tool,
};

/// `folder-variables` hands four shells,
/// counts without a prompt,
/// and replaces the old `hook` command's line.
#[test]
fn folder_variables_offers_four_shells_and_replaces_the_old_command() {
    let described = tool();
    assert_eq!(described.name, "folder-variables");
    assert_eq!(described.comment, COMMENT);
    assert_eq!(described.how_it_is_started, "folder-variables init");
    assert_eq!(
        described
            .shells
            .iter()
            .map(|shell| return shell.name())
            .collect::<Vec<&str>>(),
        vec!["fish", "bash", "zsh", "pwsh"]
    );
    assert!(described.also_without_a_prompt);
    assert_eq!(
        described.earlier_start_commands,
        vec![String::from("folder-variables hook")]
    );
}
