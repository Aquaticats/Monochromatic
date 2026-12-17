//! What:
//! The code that `before-enter init` prints for each shell.
//! Why:
//! Each shell needs a little code in its own language,
//! and it is kept in files of that language so that an editor and the shell itself can check it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import bashHook from './hook_for_bash.bash' with { type: 'text' };
//! function hookText(shell: Shell): string;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Each shell needs a hook in its own language,
/// and this picks which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '../reading_shell_text/shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// Gives the code a person's shell runs at startup.
/// Why:
/// `before-enter init` prints it,
/// so the hook always fits the program it belongs to.
pub fn hook_text(shell: Shell) -> &'static str {
    return match shell {
        Shell::Bash => BASH_HOOK,
        Shell::Zsh => ZSH_HOOK,
        Shell::Fish => FISH_HOOK,
    };
}

/// What:
/// The hook for bash.
/// `include_str!` copies the text of a file into the program when it is built.
/// Why:
/// The installed program is a single file and has nothing beside it to read.
const BASH_HOOK: &str = include_str!("hook_for_bash.bash");

/// The hook for zsh.
const ZSH_HOOK: &str = include_str!("hook_for_zsh.zsh");

/// The hook for fish.
const FISH_HOOK: &str = include_str!("hook_for_fish.fish");
