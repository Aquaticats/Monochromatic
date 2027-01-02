//! What:
//!     The places the supported shells keep command history
//!     inside an account home,
//!     and which shell each place belongs to:
//!     bash's `HISTFILE` defaults to `~/.bash_history`,
//!     zsh's `HISTFILE` defaults to `~/.zsh_history`,
//!     fish writes `$XDG_DATA_HOME/fish/<session>_history`,
//!     with session `fish` by default,
//!     pwsh on Linux writes under
//!     `~/.local/share/powershell/PSReadLine`
//!     and PowerShell on Windows writes under
//!     `%APPDATA%\Microsoft\Windows\PowerShell\PSReadLine`.
//! Why:
//!     The private-material scan and the image trace removal both read
//!     this one list,
//!     so both reach exactly these files and no others:
//!     a non-default fish `fish_history` session name or zsh `HISTFILE`
//!     path is not on this fixed list,
//!     and no pattern over unknown names is used.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shell-history-locations.ts
//! ```

/// What:
///     One shell whose command history can sit in an account home,
///     either bash,
///     fish,
///     powershell,
///     pwsh or zsh.
///     The sibling a reader might expect is a plain `&str`,
///     which would let a misspelt shell reach the scan.
/// Why:
///     Each history file names the shells that write it,
///     and an enum makes the compiler refuse a shell none knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type ShellHistoryShell = 'bash' | 'fish' | 'powershell' | 'pwsh' | 'zsh';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShellHistoryShell {
    /// The Bourne-again shell.
    Bash,
    /// The friendly interactive shell.
    Fish,
    /// Windows PowerShell.
    Powershell,
    /// PowerShell 7.
    Pwsh,
    /// The Z shell.
    Zsh,
}
/// The word of each shell,
/// decided in the one place a caller's texts read it.
impl ShellHistoryShell {
    /// What:
    ///     The lower-case word the TypeScript program uses for this shell.
    /// Why:
    ///     A caller that names shells in text reads the same words
    ///     as today's program,
    ///     so one method decides them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shell; // 'bash' | 'fish' | 'powershell' | 'pwsh' | 'zsh'
    /// ```
    pub fn word(self) -> &'static str {
        return match self {
            ShellHistoryShell::Bash => "bash",
            ShellHistoryShell::Fish => "fish",
            ShellHistoryShell::Powershell => "powershell",
            ShellHistoryShell::Pwsh => "pwsh",
            ShellHistoryShell::Zsh => "zsh",
        };
    }
}

/// What:
///     One history file inside an account home,
///     with every shell that keeps its history there.
///     The siblings a reader might expect are a plain `&str` path,
///     which could not say which shells write the file,
///     and a `Vec` of shells,
///     which would allocate for lists of one or two.
/// Why:
///     The scan and the trace removal read the path and its shells
///     together,
///     so both stand in one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type ShellHistoryLocation = {
///   readonly accountRelativePath: string;
///   readonly shells: readonly ShellHistoryShell[];
/// };
/// ```
pub struct ShellHistoryLocation {
    /// Path of the history file relative to `/root/` or `/home/<name>/`.
    pub account_relative_path: &'static str,
    /// Shells that write history to this file.
    pub shells: &'static [ShellHistoryShell],
}
/// What:
///     Every known shell history file inside an account home,
///     with the shells that write it,
///     in the TypeScript program's order.
///     The sibling a reader might expect is a `Vec`,
///     which would allocate for a fixed five-item list.
/// Why:
///     The private-material scan and the trace removal build their
///     paths from this one list,
///     so both remove exactly these files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SHELL_HISTORY_LOCATIONS: readonly ShellHistoryLocation[] = [/* ... */];
/// ```
pub const SHELL_HISTORY_LOCATIONS: &[ShellHistoryLocation] = &[
    ShellHistoryLocation {
        account_relative_path: ".bash_history",
        shells: &[ShellHistoryShell::Bash],
    },
    ShellHistoryLocation {
        account_relative_path: ".zsh_history",
        shells: &[ShellHistoryShell::Zsh],
    },
    ShellHistoryLocation {
        account_relative_path: ".local/share/fish/fish_history",
        shells: &[ShellHistoryShell::Fish],
    },
    ShellHistoryLocation {
        account_relative_path: ".local/share/powershell/PSReadLine/ConsoleHost_history.txt",
        shells: &[ShellHistoryShell::Pwsh],
    },
    ShellHistoryLocation {
        account_relative_path: "AppData/Roaming/Microsoft/Windows/PowerShell/PSReadLine/ConsoleHost_history.txt",
        shells: &[ShellHistoryShell::Powershell, ShellHistoryShell::Pwsh],
    },
];
