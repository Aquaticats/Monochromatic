//! What:
//! The three shells this program works for,
//! and their names.
//! Why:
//! Every other file has to know which shell a line runs in,
//! so this one uses none of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Shell = 'bash' | 'zsh' | 'fish';
//! function shellFromName(name: string): Shell | undefined;
//! function shellName(shell: Shell): string;
//! ```

/// What:
/// The shell a line is checked for.
/// Why:
/// The grammar and the quoting rules differ per shell,
/// so every entry point carries this choice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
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
}

/// What:
/// Reads a shell name from the command line.
/// Why:
/// Only the three shells with a grammar are accepted.
pub fn shell_from_name(name: &str) -> Option<Shell> {
    return match name {
        "bash" => Some(Shell::Bash),
        "zsh" => Some(Shell::Zsh),
        "fish" => Some(Shell::Fish),
        _ => None,
    };
}

/// What:
/// The name used in state file names and messages.
/// Why:
/// Each shell remembers reported mistakes separately.
pub fn shell_name(shell: Shell) -> &'static str {
    return match shell {
        Shell::Bash => "bash",
        Shell::Zsh => "zsh",
        Shell::Fish => "fish",
    };
}
