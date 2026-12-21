//! What:
//! The text of the hook that PowerShell sources at startup.
//! Why:
//! The hook ships inside the program,
//! and this file is the one place that turns its `.ps1` file into text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const HOOK_TEXT_FOR_PWSH = readFileSync(new URL('./hook_for_pwsh.ps1', import.meta.url), 'utf8');
//! ```

/// What:
/// `HOOK_TEXT_FOR_PWSH` is the hook file's whole text,
/// copied in while the program is built by `include_str!`.
/// Why:
/// `async-prompt init pwsh` prints this text until PowerShell's hook is built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOOK_TEXT_FOR_PWSH: string = fs.readFileSync(new URL('./hook_for_pwsh.ps1', import.meta.url), 'utf8');
/// ```
pub const HOOK_TEXT_FOR_PWSH: &str = include_str!("hook_for_pwsh.ps1");
