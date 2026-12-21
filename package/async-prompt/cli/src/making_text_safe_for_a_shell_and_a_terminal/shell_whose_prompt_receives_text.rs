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

/// What:
/// The shell enum's command-line words.
/// Why:
/// `start` writes the word the shell parser accepts into the worker's arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace PromptShell { /* commandLineWord */ }
/// ```
impl PromptShell {
    /// What:
    /// `command_line_word` returns the word `async-prompt` accepts for this shell.
    /// `&'static str` is a borrowed slice of text in the program's own data;
    /// its sibling `String` would allocate a copy on each call.
    /// Why:
    /// `start` spells the shell into the worker's arguments and `render` parses the same words back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function commandLineWord(shell: PromptShell): string {
    ///   if (shell === 'bash') return 'bash';
    ///   if (shell === 'zsh') return 'zsh';
    ///   if (shell === 'fish') return 'fish';
    ///   return 'powershell';
    /// }
    /// ```
    pub fn command_line_word(self) -> &'static str {
        // What:
        // `match self` picks the word for each closed shell value.
        // Why:
        // Adding a shell makes the compiler point here so its word cannot be forgotten.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (self) { ... }
        // ```
        return match self {
            // Bash's word is its program name.
            PromptShell::Bash => "bash",
            // Zsh's word is its program name.
            PromptShell::Zsh => "zsh",
            // Fish's word is its program name.
            PromptShell::Fish => "fish",
            // PowerShell's word is the long name `parse_prompt_shell` accepts beside `pwsh`.
            PromptShell::PowerShell => "powershell",
        };
    }
}
