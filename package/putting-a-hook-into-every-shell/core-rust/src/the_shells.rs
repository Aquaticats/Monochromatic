//! What:
//! The shells that a tool of this repository can put its hook into.
//! Why:
//! Every shell has one name,
//! one start file and one way to load the hook.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Shell = 'fish' | 'bash' | 'zsh' | 'pwsh';
//! ```

/// What:
/// The environment.
/// Why:
/// A test hands in its own variables instead of reading ours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.env`.
/// ```
use std::ffi::OsString;

/// What:
/// The types for paths.
/// Why:
/// Every shell has a start file in the home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The shells of this repository's rule.
/// `Pwsh` is PowerShell from version 7,
/// whose program is `pwsh`.
/// Why:
/// Fish,
/// bash,
/// zsh and pwsh each have a start file and a hook syntax of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shell = 'fish' | 'bash' | 'zsh' | 'pwsh';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shell {
    /// The friendly interactive shell.
    Fish,
    /// The Bourne Again shell.
    Bash,
    /// The Z shell.
    Zsh,
    /// PowerShell 7 or newer.
    Pwsh,
}

/// What:
/// The names and start files of the four shells.
/// Why:
/// Every part of this package asks a shell for one of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NAMES: Record<Shell, string> = { fish: 'fish', bash: 'bash', zsh: 'zsh', pwsh: 'pwsh' };
/// ```
impl Shell {
    /// All four,
    /// in the order in which they are offered.
    pub const ALL: [Shell; 4] = [Shell::Fish, Shell::Bash, Shell::Zsh, Shell::Pwsh];

    /// What:
    /// The name of the shell and of its program.
    /// Why:
    /// The command line,
    /// the hook command and the start file all call it by this name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(shell: Shell): string
    /// ```
    pub fn name(self) -> &'static str {
        return match self {
            Shell::Fish => "fish",
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Pwsh => "pwsh",
        };
    }

    /// What:
    /// Reads a shell by the name a person typed.
    /// Why:
    /// A command line takes the shell as a word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromName(name: string): Shell | undefined
    /// ```
    pub fn from_name(name: &str) -> Option<Shell> {
        return match name {
            "fish" => Some(Shell::Fish),
            "bash" => Some(Shell::Bash),
            "zsh" => Some(Shell::Zsh),
            "pwsh" => Some(Shell::Pwsh),
            _ => None,
        };
    }

    /// What:
    /// The file that an interactive shell of this kind reads at start.
    /// `home` is the folder of the person,
    /// and `variable` gives one of its variables.
    /// Why:
    /// Fish and zsh move their folder through a variable,
    /// and PowerShell does so through `XDG_CONFIG_HOME` on Unix.
    /// On Windows PowerShell reads its profile in the Documents folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function startFile(shell: Shell, home: string, variable: (name: string) => string | undefined): string
    /// ```
    pub fn start_file(
        self,
        home: &Path,
        variable: impl Fn(&str) -> Option<OsString>,
    ) -> PathBuf {
        let folder_in = |name: &str, usual: PathBuf| -> PathBuf {
            return match variable(name) {
                Some(folder) if !folder.is_empty() => PathBuf::from(folder),
                _ => usual,
            };
        };
        return match self {
            Shell::Fish => folder_in("XDG_CONFIG_HOME", home.join(".config"))
                .join("fish")
                .join("config.fish"),
            Shell::Bash => home.join(".bashrc"),
            Shell::Zsh => folder_in("ZDOTDIR", home.to_path_buf()).join(".zshrc"),
            Shell::Pwsh => {
                if cfg!(windows) {
                    home.join("Documents")
                        .join("PowerShell")
                        .join("Microsoft.PowerShell_profile.ps1")
                } else {
                    folder_in("XDG_CONFIG_HOME", home.join(".config"))
                        .join("powershell")
                        .join("Microsoft.PowerShell_profile.ps1")
                }
            }
        };
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the_shells.unit.test.ts
/// ```
#[cfg(test)]
#[path = "the_shells_tests.rs"]
mod tests;
