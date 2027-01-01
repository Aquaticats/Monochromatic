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
/// The standard library's part for errors.
/// Why:
/// Asking Windows for the Documents folder can fail,
/// and the failure goes back to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Error`.
/// ```
use std::io;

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
/// The call that frees the wide folder path Windows allocates.
/// Why:
/// Windows hands over an allocation that the caller must free once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 allocator free.
/// ```
#[cfg(windows)]
use windows::Win32::System::Com::CoTaskMemFree;

/// What:
/// The known-folder call and the identifier of the Documents folder.
/// Why:
/// Windows owns where the Documents folder stands,
/// and OneDrive may have moved it away from the home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 known-folder lookup.
/// ```
#[cfg(windows)]
use windows::Win32::UI::Shell::{
    FOLDERID_Documents,
    KF_FLAG_DEFAULT,
    SHGetKnownFolderPath,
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
    /// A failure says that the system could not name the folder.
    /// Why:
    /// Fish and zsh move their folder through a variable,
    /// and PowerShell does so through `XDG_CONFIG_HOME` on Unix.
    /// On Windows PowerShell reads its profile in the Documents folder that the system names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function startFile(shell: Shell, home: string, variable: (name: string) => string | undefined): string
    /// ```
    pub fn start_file(
        self,
        home: &Path,
        variable: impl Fn(&str) -> Option<OsString>,
    ) -> io::Result<PathBuf> {
        return match self {
            Shell::Fish => Ok(
                folder_in(&variable, "XDG_CONFIG_HOME", home.join(".config"))
                    .join("fish")
                    .join("config.fish"),
            ),
            Shell::Bash => Ok(home.join(".bashrc")),
            Shell::Zsh => Ok(folder_in(&variable, "ZDOTDIR", home.to_path_buf()).join(".zshrc")),
            Shell::Pwsh => pwsh_start_file(home, &variable),
        };
    }
}

/// What:
/// The folder that a variable names,
/// or the usual folder when the variable is unset or empty.
/// Why:
/// Fish and zsh move their start files through a folder variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folderIn = (variable, name: string, usual: string): string => variable(name) || usual;
/// ```
fn folder_in(
    variable: &impl Fn(&str) -> Option<OsString>,
    name: &str,
    usual: PathBuf,
) -> PathBuf {
    return match variable(name) {
        Some(folder) if !folder.is_empty() => PathBuf::from(folder),
        _ => usual,
    };
}

/// What:
/// The start file that PowerShell 7 reads on Windows.
/// Windows names the Documents folder,
/// and OneDrive may have moved it away from the home folder.
/// Why:
/// A path built from the home folder would name no profile on a machine whose Documents folder moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pwshStartFile = (): string => join(knownFolder('Documents'), 'PowerShell', 'Microsoft.PowerShell_profile.ps1');
/// ```
#[cfg(windows)]
fn pwsh_start_file(
    _home: &Path,
    _variable: &impl Fn(&str) -> Option<OsString>,
) -> io::Result<PathBuf> {
    // What:
    // `SHGetKnownFolderPath` hands over the path of the Documents folder as UTF-16 text.
    // Why:
    // Windows owns that folder,
    // and only the system knows where it stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide = SHGetKnownFolderPath(FOLDERID_Documents);
    // ```
    let wide = unsafe { SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None) }
        .map_err(|error| {
            return io::Error::other(format!("cannot find the Documents folder: {error}"));
        })?;
    // What:
    // `to_string` copies the NUL-ended UTF-16 text before the allocation is freed.
    // Why:
    // The path is needed as an owned path after the Windows allocation goes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = wide.toString();
    // ```
    let text: Result<String, std::string::FromUtf16Error> = unsafe { wide.to_string() };
    // What:
    // `CoTaskMemFree` frees the path Windows allocated, once.
    // Why:
    // Windows hands the allocation to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // CoTaskMemFree(wide);
    // ```
    unsafe {
        CoTaskMemFree(Some(wide.0.cast()));
    }
    let folder: String = text.map_err(|error| {
        return io::Error::other(format!("cannot read the Documents folder: {error}"));
    })?;
    return Ok(PathBuf::from(folder)
        .join("PowerShell")
        .join("Microsoft.PowerShell_profile.ps1"));
}

/// What:
/// The start file that PowerShell 7 reads on Unix,
/// under `XDG_CONFIG_HOME` or the home folder's `.config` folder.
/// Why:
/// PowerShell on Unix follows the config folder variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pwshStartFile = (home, variable) => join(folderIn(variable, 'XDG_CONFIG_HOME', join(home, '.config')), 'powershell', 'Microsoft.PowerShell_profile.ps1');
/// ```
#[cfg(not(windows))]
fn pwsh_start_file(
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> io::Result<PathBuf> {
    return Ok(folder_in(variable, "XDG_CONFIG_HOME", home.join(".config"))
        .join("powershell")
        .join("Microsoft.PowerShell_profile.ps1"));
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
