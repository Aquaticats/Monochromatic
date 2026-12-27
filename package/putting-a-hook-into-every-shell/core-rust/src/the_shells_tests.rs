//! What:
//! The names and start files of the four shells.
//! Why:
//! A person's variables move some of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the shells', () => {});
//! ```

/// What:
/// The type under test.
/// Why:
/// Every test asks a shell for its name or file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './the_shells.ts';
/// ```
use super::Shell;

/// What:
/// The type for a borrowed path.
/// Why:
/// The home folder is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// The four names read back as the same shell.
#[test]
fn names_round_trip() {
    for shell in Shell::ALL {
        assert_eq!(Shell::from_name(shell.name()), Some(shell));
    }
    assert_eq!(Shell::from_name("powershell"), None);
    assert_eq!(Shell::ALL.len(), 4);
}

/// Every shell has its start file under the home folder of the person.
/// Fish,
/// zsh and PowerShell follow their folder variable,
/// and an empty variable names none.
#[test]
fn start_files_follow_their_variables() {
    let home = Path::new("/home/you");
    for (shell, elsewhere, usual) in [
        (
            Shell::Fish,
            "/there/fish/config.fish",
            "~/.config/fish/config.fish",
        ),
        (Shell::Bash, "~/.bashrc", "~/.bashrc"),
        (Shell::Zsh, "/there/.zshrc", "~/.zshrc"),
        (
            Shell::Pwsh,
            "/there/powershell/Microsoft.PowerShell_profile.ps1",
            "~/.config/powershell/Microsoft.PowerShell_profile.ps1",
        ),
    ] {
        let there = shell.start_file(home, |_| return Some("/there".into()));
        let shown_there = there.strip_prefix(home).map_or_else(
            |_| return there.display().to_string(),
            |rest| return format!("~/{}", rest.display()),
        );
        assert_eq!(shown_there, elsewhere, "{shell:?}");
        let empty = shell.start_file(home, |_| return Some("".into()));
        let shown_empty = empty.strip_prefix(home).map_or_else(
            |_| return empty.display().to_string(),
            |rest| return format!("~/{}", rest.display()),
        );
        assert_eq!(shown_empty, usual, "{shell:?}");
    }
}
