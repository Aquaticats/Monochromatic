//! What:
//! Picks the hook text for one of the four shells.
//! Why:
//! `async-prompt init <shell>` prints one shell's hook,
//! and each shell's hook lives in a folder of its own so later pieces can fill them separately.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function hookText(shell: PromptShell): string;
//! ```

/// Import the shell enum.
/// What:
/// `PromptShell` names bash, zsh, fish and PowerShell.
/// Why:
/// The `init` command parses its shell word into this enum,
/// and this file chooses the matching hook from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptShell } from '../making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the bash hook text.
/// What:
/// `HOOK_TEXT_FOR_BASH` is the text of the hook bash sources.
/// Why:
/// `init bash` prints it and no other shell's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOOK_TEXT_FOR_BASH } from '../hook_for_bash/hook_text_for_bash.ts';
/// ```
use crate::hook_for_bash::hook_text_for_bash::HOOK_TEXT_FOR_BASH;

/// Import the zsh hook text.
/// What:
/// `HOOK_TEXT_FOR_ZSH` is the text of the hook zsh sources.
/// Why:
/// `init zsh` prints it until zsh's hook is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOOK_TEXT_FOR_ZSH } from '../hook_for_zsh/hook_text_for_zsh.ts';
/// ```
use crate::hook_for_zsh::hook_text_for_zsh::HOOK_TEXT_FOR_ZSH;

/// Import the fish hook text.
/// What:
/// `HOOK_TEXT_FOR_FISH` is the text of the hook fish sources.
/// Why:
/// `init fish` prints it until fish's hook is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOOK_TEXT_FOR_FISH } from '../hook_for_fish/hook_text_for_fish.ts';
/// ```
use crate::hook_for_fish::hook_text_for_fish::HOOK_TEXT_FOR_FISH;

/// Import the PowerShell hook text.
/// What:
/// `HOOK_TEXT_FOR_PWSH` is the text of the hook PowerShell sources.
/// Why:
/// `init pwsh` and `init powershell` print it until PowerShell's hook is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HOOK_TEXT_FOR_PWSH } from '../hook_for_pwsh/hook_text_for_pwsh.ts';
/// ```
use crate::hook_for_pwsh::hook_text_for_pwsh::HOOK_TEXT_FOR_PWSH;

/// What:
/// `hook_text` returns the text `async-prompt init <shell>` prints for one shell.
/// `PromptShell` is copied in because it is a Copy enum.
/// `&'static str` is borrowed text that lives as long as the program;
/// its sibling `String` would copy the fixed hook text on every call.
/// Why:
/// The `init` command needs one text to print,
/// and every shell's hook is fixed in the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hookText(shell: PromptShell): string {
///   switch (shell) {
///     case 'bash': return HOOK_TEXT_FOR_BASH;
///     case 'zsh': return HOOK_TEXT_FOR_ZSH;
///     case 'fish': return HOOK_TEXT_FOR_FISH;
///     case 'powershell': return HOOK_TEXT_FOR_PWSH;
///   }
/// }
/// ```
pub fn hook_text(shell: PromptShell) -> &'static str {
    // What:
    // `match shell` picks the hook text belonging to this closed shell value.
    // Why:
    // Adding a shell makes the compiler point here so its hook cannot be forgotten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (shell) { ... }
    // ```
    return match shell {
        // Bash's hook is the built bash hook.
        PromptShell::Bash => HOOK_TEXT_FOR_BASH,
        // Zsh's hook is its placeholder until zsh's hook is built.
        PromptShell::Zsh => HOOK_TEXT_FOR_ZSH,
        // Fish's hook is its placeholder until fish's hook is built.
        PromptShell::Fish => HOOK_TEXT_FOR_FISH,
        // PowerShell's hook is its placeholder until PowerShell's hook is built.
        PromptShell::PowerShell => HOOK_TEXT_FOR_PWSH,
    };
}
