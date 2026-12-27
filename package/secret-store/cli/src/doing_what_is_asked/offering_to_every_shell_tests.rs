//! What:
//! What `secret` hands to the package that writes start files.
//! Why:
//! `secret` offers three shells until its PowerShell hook lands.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('offering to every shell', () => {});
//! ```

/// What:
/// The part under test.
/// Why:
/// It builds the `secret` tool description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tool } from './offering_to_every_shell.ts';
/// ```
use super::tool;

/// What:
/// The shells and where the installed command is.
/// Why:
/// The line starts the installed command by its full path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::COMMAND;

/// `secret` hands three shells,
/// without PowerShell,
/// and its line starts the installed command.
#[test]
fn secret_offers_three_shells_from_the_installed_command() {
    let described = tool();
    assert_eq!(described.name, "secret");
    assert_eq!(described.comment, super::COMMENT);
    assert_eq!(described.how_it_is_started, format!("{COMMAND} init"));
    assert_eq!(
        described
            .shells
            .iter()
            .map(|shell| return shell.name())
            .collect::<Vec<&str>>(),
        vec!["fish", "bash", "zsh"]
    );
}
