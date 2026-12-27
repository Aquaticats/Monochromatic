//! What:
//! The shells this program works for,
//! and their names.
//! Why:
//! Every other file has to know which shell a line runs in,
//! so this one uses none of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Shell = 'bash' | 'zsh' | 'fish' | 'pwsh';
//! function shellName(shell: Shell): string;
//! ```

/// Import the option that takes one of a few words.
/// What:
/// `ValueEnum` is the part of `clap` that turns an enum into the words an option accepts.
/// Any other word is turned down with the list of those that are possible.
/// Why:
/// The names of the shells are the words that `--shell` and `init` accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { choice } from '@optique/core/valueparser';
/// ```
use clap::ValueEnum;

/// What:
/// The shell a line is checked for.
/// Why:
/// The grammar and the quoting rules differ per shell,
/// so every entry point carries this choice.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
pub enum Shell {
    /// bash,
    /// which asks for more lines while a command is unfinished.
    Bash,
    /// zsh,
    /// which also asks for more lines while a command is unfinished.
    Zsh,
    /// fish,
    /// which keeps an unfinished command open and hands it over whole.
    Fish,
    /// pwsh,
    /// PowerShell 7 or newer.
    Pwsh,
}

/// What:
/// The name used in state file names and messages.
/// Why:
/// Each shell remembers reported mistakes separately.
pub fn shell_name(shell: Shell) -> &'static str {
    // What:
    // This `match` has no `_` line,
    // because it names every shell.
    // `&'static str` is text that is part of the program itself.
    // Why:
    // When a fourth shell is added,
    // the compiler points here until it has a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: Record<Shell, string> = { bash: 'bash', zsh: 'zsh', fish: 'fish', pwsh: 'pwsh' };
    // return names[shell];
    // ```
    return match shell {
        Shell::Bash => "bash",
        Shell::Zsh => "zsh",
        Shell::Fish => "fish",
        Shell::Pwsh => "pwsh",
    };
}
