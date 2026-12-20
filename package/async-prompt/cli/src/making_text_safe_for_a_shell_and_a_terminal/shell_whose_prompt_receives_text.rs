//! What:
//! Names the shells whose prompt can receive the text this program writes.
//! Why:
//! Bash,
//! zsh,
//! fish and PowerShell read a prompt differently,
//! so the encoding at write time has to know which shell receives the text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shell_whose_prompt_receives_text.ts
//! export type PromptShell = 'bash' | 'zsh' | 'fish' | 'powerShell';
//! ```

/// What:
/// `enum PromptShell` is the closed set of shells whose prompt can receive our text:
/// `Bash`,
/// `Zsh`,
/// `Fish` and `PowerShell`.
/// `#[derive(...)]` is Rust's idiom for implementing traits automatically:
/// `Clone` allows an explicit copy,
/// `Copy` allows copying by assignment,
/// `Debug` formats the value in tests,
/// and `Eq` with `PartialEq` compares values for equality.
/// Why:
/// The encoder matches on this value,
/// so adding a shell here makes the compiler point at every place that must handle it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PromptShell = 'bash' | 'zsh' | 'fish' | 'powershell';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PromptShell {
    /// Bash,
    /// whose `PS1` names a shell variable holding the text,
    /// because `PS1` itself decodes backslash escapes and expands `$` and backquotes.
    Bash,
    /// Zsh,
    /// which reads `%` prompt escapes in `PROMPT` and is kept without `PROMPT_SUBST`.
    Zsh,
    /// Fish,
    /// whose prompt function prints the text and evaluates nothing in it.
    Fish,
    /// PowerShell,
    /// whose prompt function returns the text and evaluates nothing in it.
    PowerShell,
}
