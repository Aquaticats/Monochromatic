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
    // What:
    // `match` gives the value of the first line whose left side fits,
    // and `_` fits everything.
    // `Some` holds a value and `None` says there is none.
    // Why:
    // Any other text is no shell this program knows,
    // and the caller has to deal with that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (name) {
    //   case 'bash': return Shell.Bash;
    //   // ...
    //   default: return undefined;
    // }
    // ```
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
    // What:
    // This `match` has no `_` line,
    // because it names all three shells.
    // `&'static str` is text that is part of the program itself.
    // Why:
    // When a fourth shell is added,
    // the compiler points here until it has a name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names: Record<Shell, string> = { bash: 'bash', zsh: 'zsh', fish: 'fish' };
    // return names[shell];
    // ```
    return match shell {
        Shell::Bash => "bash",
        Shell::Zsh => "zsh",
        Shell::Fish => "fish",
    };
}
