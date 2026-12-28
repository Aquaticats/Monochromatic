//! What:
//! The four shell texts `chromapm init <shell>` prints,
//! one for bash,
//! one for zsh,
//! one for fish and one for pwsh,
//! each loaded into the program at build time from its own file.
//! Why:
//! A person puts one line in a shell's start file and the folders of a checkout follow `cd`;
//! keeping the shell text in files with their own extension lets every shell's checker read it
//! and keeps shell syntax out of Rust string literals
//! (`AGENTS.md` rule `dum-dum-non-ts`,
//! and the package's `the_shell_hooks_are_valid_shell` test).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-shell-hooks-of-a-checkouts-folder-list.ts
//! import bashHook from './hooks/chromapm.bash?raw';
//! import fishHook from './hooks/chromapm.fish?raw';
//! import pwshHook from './hooks/chromapm.ps1?raw';
//! import zshHook from './hooks/chromapm.zsh?raw';
//! export function hookText(shell: string): string | undefined { return { bash: bashHook, fish: fishHook, pwsh: pwshHook, zsh: zshHook }[shell]; }
//! ```

/// What:
/// The shell text bash loads,
/// read from its own `.bash` file while this crate is compiled.
/// Why:
/// `bash -n` can check a file with its own extension,
/// and the text has no Rust escaping between the file and standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASH_HOOK: string = readFileSync(new URL('./chromapm.bash', import.meta.url), 'utf8');
/// ```
const BASH_HOOK: &str = include_str!("the_shell_hooks_of_a_checkouts_folder_list/chromapm.bash");

/// What:
/// The shell text fish loads,
/// read from its own `.fish` file while this crate is compiled.
/// Why:
/// `fish --no-execute` can check the file itself,
/// and the text has no Rust escaping between the file and standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FISH_HOOK: string = readFileSync(new URL('./chromapm.fish', import.meta.url), 'utf8');
/// ```
const FISH_HOOK: &str = include_str!("the_shell_hooks_of_a_checkouts_folder_list/chromapm.fish");

/// What:
/// The shell text PowerShell 7 loads,
/// read from its own `.ps1` file while this crate is compiled.
/// Why:
/// The PowerShell parser can check a file with its own extension,
/// and the text has no Rust escaping between the file and standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PWSH_HOOK: string = readFileSync(new URL('./chromapm.ps1', import.meta.url), 'utf8');
/// ```
const PWSH_HOOK: &str = include_str!("the_shell_hooks_of_a_checkouts_folder_list/chromapm.ps1");

/// What:
/// The shell text zsh loads,
/// read from its own `.zsh` file while this crate is compiled.
/// Why:
/// `zsh -n` can check the file itself,
/// and the text has no Rust escaping between the file and standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZSH_HOOK: string = readFileSync(new URL('./chromapm.zsh', import.meta.url), 'utf8');
/// ```
const ZSH_HOOK: &str = include_str!("the_shell_hooks_of_a_checkouts_folder_list/chromapm.zsh");

/// What:
/// Answers the hook text for the shell name the command line gave,
/// or `None` for a name that is not one of the four.
/// Why:
/// The command verb prints only one of the four texts and has no other shell to offer,
/// and the match keeps the names with the texts in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function hookText(shell: string): string | undefined {
///   if (shell === 'bash') return BASH_HOOK;
///   if (shell === 'fish') return FISH_HOOK;
///   if (shell === 'pwsh') return PWSH_HOOK;
///   if (shell === 'zsh') return ZSH_HOOK;
///   return undefined;
/// }
/// ```
pub fn hook_text(shell: &str) -> Option<&'static str> {
    return match shell {
        "bash" => Some(BASH_HOOK),
        "fish" => Some(FISH_HOOK),
        "pwsh" => Some(PWSH_HOOK),
        "zsh" => Some(ZSH_HOOK),
        _ => None,
    };
}
