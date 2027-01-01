//! What:
//! The text of the hook that zsh sources at startup.
//! Why:
//! The hook ships inside the program,
//! and this file is the one place that turns its `.zsh` file into text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const HOOK_TEXT_FOR_ZSH = readFileSync(new URL('./hook_for_zsh.zsh', import.meta.url), 'utf8');
//! ```

/// What:
/// `HOOK_TEXT_FOR_ZSH` is the hook file's whole text,
/// copied in while the program is built by `include_str!`.
/// Why:
/// `async-prompt init zsh` prints this text for a zsh start file to source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOOK_TEXT_FOR_ZSH: string = fs.readFileSync(new URL('./hook_for_zsh.zsh', import.meta.url), 'utf8');
/// ```
pub const HOOK_TEXT_FOR_ZSH: &str = include_str!("hook_for_zsh.zsh");
