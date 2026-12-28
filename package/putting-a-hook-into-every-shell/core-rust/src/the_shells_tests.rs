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
/// The borrowed path type.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The home folder is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// The owned path type.
/// Its sibling `Path` only borrows one,
/// and its sibling `String` would lose Windows' separators.
/// Why:
/// The Windows test builds the expected start file paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
#[cfg(windows)]
use std::path::PathBuf;

/// The four names read back as the same shell.
#[test]
fn names_round_trip() {
    for shell in Shell::ALL {
        assert_eq!(Shell::from_name(shell.name()), Some(shell));
    }
    assert_eq!(Shell::from_name("powershell"), None);
    assert_eq!(Shell::ALL.len(), 4);
}

/// What:
/// Every Unix shell has its start file under the home folder of the person.
/// Fish,
/// zsh and PowerShell follow their folder variable,
/// and an empty variable names none.
/// Why:
/// A person's variables move the start files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(shownThere).toBe(elsewhere); expect(shownEmpty).toBe(usual);
/// ```
#[cfg(not(windows))]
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
        let there = shell
            .start_file(home, |_| return Some("/there".into()))
            .expect("names the start file");
        let shown_there = there.strip_prefix(home).map_or_else(
            |_| return there.display().to_string(),
            |rest| return format!("~/{}", rest.display()),
        );
        assert_eq!(shown_there, elsewhere, "{shell:?}");
        let empty = shell
            .start_file(home, |_| return Some("".into()))
            .expect("names the start file");
        let shown_empty = empty.strip_prefix(home).map_or_else(
            |_| return empty.display().to_string(),
            |rest| return format!("~/{}", rest.display()),
        );
        assert_eq!(shown_empty, usual, "{shell:?}");
    }
}

/// What:
/// On Windows fish,
/// bash and zsh follow their folder variable,
/// while PowerShell's profile is in the Documents folder the system names.
/// Why:
/// Windows names that folder,
/// and no folder variable moves it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Shell.Pwsh.startFile(home, variable)).toBe(Shell.Pwsh.startFile(home, none));
/// ```
#[cfg(windows)]
#[test]
fn start_files_on_windows_follow_their_variables() {
    let home = Path::new("C:\\Users\\you");
    let there = PathBuf::from("C:\\there");
    let fish = Shell::Fish
        .start_file(home, |_| return Some(there.clone().into_os_string()))
        .expect("names the start file");
    assert_eq!(fish, there.join("fish").join("config.fish"));
    let bash = Shell::Bash
        .start_file(home, |_| return None)
        .expect("names the start file");
    assert_eq!(bash, home.join(".bashrc"));
    let zsh = Shell::Zsh
        .start_file(home, |_| return Some(there.clone().into_os_string()))
        .expect("names the start file");
    assert_eq!(zsh, there.join(".zshrc"));
    let moved = Shell::Pwsh
        .start_file(home, |_| return Some(there.clone().into_os_string()))
        .expect("names the start file");
    let unmoved = Shell::Pwsh
        .start_file(home, |_| return None)
        .expect("names the start file");
    assert_eq!(moved, unmoved);
    assert!(unmoved.ends_with(Path::new("PowerShell").join("Microsoft.PowerShell_profile.ps1")));
}
