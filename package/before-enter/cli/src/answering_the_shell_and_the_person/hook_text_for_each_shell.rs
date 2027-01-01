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
//! function hookMark(shell: Shell): string;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh,
/// fish or pwsh.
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
/// A function that makes a number from bytes,
/// the same one for the same bytes.
/// Why:
/// A shell can still use the hook of an earlier version,
/// and the number of its text tells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { contentHash } from './mistakes_and_the_part_they_are_in.ts';
/// ```
use crate::reading_rule_files::mistakes_and_the_part_they_are_in::content_hash;

/// What:
/// Gives the code a person's shell runs at startup,
/// with its own mark written into it.
/// Why:
/// `before-enter init` prints it,
/// so the hook always fits the program it belongs to.
pub fn hook_text(shell: Shell) -> String {
    return hook_as_written(shell).replace("HOOK_MARK", &hook_mark(shell));
}

/// What:
/// The mark of the hook that belongs to this program.
/// Why:
/// A shell keeps the hook it has loaded,
/// also when the program is updated while it is open.
/// The hook passes its mark along,
/// and another one than this means that the two no longer fit together.
pub fn hook_mark(shell: Shell) -> String {
    return format!("{:016x}", content_hash(hook_as_written(shell).as_bytes()));
}

/// What:
/// Gives the text of a hook as it stands in its file.
/// Why:
/// The mark is made from this text,
/// so it cannot be part of it yet.
fn hook_as_written(shell: Shell) -> &'static str {
    return match shell {
        Shell::Bash => BASH_HOOK,
        Shell::Zsh => ZSH_HOOK,
        Shell::Fish => FISH_HOOK,
        Shell::Pwsh => PWSH_HOOK,
    };
}

/// What:
/// The hook for bash.
/// `include_str!` copies the text of a file into the program when it is built.
/// Why:
/// The installed program is a single file and has nothing beside it to read.
const BASH_HOOK: &str = include_str!("hook_for_bash.bash");

/// What:
/// The code each shell reads before a command it was started for.
/// Why:
/// `bash -c` and its like have no Enter to hook into.
const BASH_HOOK_WITHOUT_A_PROMPT: &str = include_str!("hook_for_bash_without_a_prompt.bash");

/// The same for `zsh -c`.
const ZSH_HOOK_WITHOUT_A_PROMPT: &str = include_str!("hook_for_zsh_without_a_prompt.zsh");

/// The same for `fish -c`.
const FISH_HOOK_WITHOUT_A_PROMPT: &str = include_str!("hook_for_fish_without_a_prompt.fish");

/// The same for `pwsh -Command`.
const PWSH_HOOK_WITHOUT_A_PROMPT: &str = include_str!("hook_for_pwsh_without_a_prompt.ps1");

/// What:
/// The hook for a shell that was started for one command.
/// Why:
/// Such a shell reads another file than one with a prompt,
/// and there is nobody in it to ask.
pub fn hook_text_without_a_prompt(shell: Shell) -> &'static str {
    return match shell {
        Shell::Bash => BASH_HOOK_WITHOUT_A_PROMPT,
        Shell::Zsh => ZSH_HOOK_WITHOUT_A_PROMPT,
        Shell::Fish => FISH_HOOK_WITHOUT_A_PROMPT,
        Shell::Pwsh => PWSH_HOOK_WITHOUT_A_PROMPT,
    };
}

/// The hook for zsh.
const ZSH_HOOK: &str = include_str!("hook_for_zsh.zsh");

/// The hook for fish.
const FISH_HOOK: &str = include_str!("hook_for_fish.fish");

/// The hook for PowerShell 7 or newer.
const PWSH_HOOK: &str = include_str!("hook_for_pwsh.ps1");
