//! What:
//! Encodes a prompt's text for the shell that will receive it.
//! Why:
//! The text is made visible before layout,
//! and at the point it is written each shell has its own prompt syntax that could read part of it as code
//! or as another character.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // text_written_into_a_prompt.ts
//! export function writtenIntoPrompt(shell: PromptShell, text: string): string;
//! ```

/// Import the shell whose prompt receives the text.
/// What:
/// `PromptShell` is the closed choice of bash,
/// zsh,
/// fish and PowerShell defined in this folder.
/// Why:
/// The function below picks its escaping rule by this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PromptShell } from './shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// What:
/// `fn written_into_prompt(shell: PromptShell, text: &str) -> String` returns `text`
/// encoded for placement in `shell`'s prompt.
/// `PromptShell` is copied in by value because it is a Copy enum.
/// `&str` is the borrowed text it reads (sibling:
/// `String`,
/// which owns its characters);
/// `String` is the owned result it returns (sibling:
/// `&str`,
/// which cannot outlive its source).
/// Why:
/// The caller writes the result into bash `PS1`,
/// zsh `PROMPT`,
/// a fish prompt function or a PowerShell prompt function,
/// and none of those may read the untrusted text as expansion or prompt syntax.
/// Bash escapes backslash,
/// `$` and backquote because `PS1` decodes backslash escapes and `promptvars` expands the other two;
/// zsh doubles `%` because `PROMPT` reads `%` escapes and our text is never subject to `PROMPT_SUBST`;
/// fish and PowerShell print the text and evaluate nothing in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writtenIntoPrompt(shell: PromptShell, text: string): string
/// ```
pub fn written_into_prompt(
    shell: PromptShell,
    text: &str,
) -> String {
    // What:
    // `match shell` chooses the rule for the shell that receives the text.
    // Why:
    // Each shell has one rule,
    // and the match has no wildcard so a new shell cannot be forgotten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (shell) { ... }
    // ```
    return match shell {
        // What:
        // `PromptShell::Bash` sends the text to `escape_for_bash_ps1`.
        // Why:
        // Bash's `PS1` decodes backslash escapes and expands `$` and backquotes when `promptvars` is on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'bash': return escapeForBashPs1(text);
        // ```
        PromptShell::Bash => escape_for_bash_ps1(text),
        // What:
        // `PromptShell::Zsh` sends the text to `escape_percent_for_zsh_prompt`.
        // Why:
        // Zsh's `PROMPT` decodes `%` escapes,
        // while `$` and backquotes stay literal because our text is never subject to `PROMPT_SUBST`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'zsh': return escapePercentForZshPrompt(text);
        // ```
        PromptShell::Zsh => escape_percent_for_zsh_prompt(text),
        // What:
        // `PromptShell::Fish | PromptShell::PowerShell` returns an owned copy of the text unchanged.
        // `String::from(text)` copies the borrowed `&str` into a new `String`.
        // Why:
        // Both shells' prompt functions print or return the text and evaluate nothing inside it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'fish': case 'powershell': return String(text);
        // ```
        PromptShell::Fish | PromptShell::PowerShell => String::from(text),
    };
}

/// What:
/// `fn escape_for_bash_ps1(text: &str) -> String` puts a backslash before every backslash,
/// `$` and backquote in `text`.
/// `&str` is the borrowed input (sibling:
/// `String`,
/// owned);
/// `String` is the owned escaped result (sibling:
/// `&str`,
/// borrowed).
/// Why:
/// Bash's `PS1` turns backslash sequences into prompt codes and,
/// with `promptvars` on,
/// expands `$` and backquotes;
/// a backslash before each character makes bash display the character as written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapeForBashPs1(text: string): string
/// ```
fn escape_for_bash_ps1(text: &str) -> String {
    // What:
    // `String::new()` makes an empty owned string that grows as characters are appended.
    // Why:
    // Only some characters need an extra backslash,
    // so the result is built one character at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = '';
    // ```
    let mut out: String = String::new();
    // What:
    // `text.chars()` visits each Unicode character in turn.
    // Why:
    // Escaping is decided per character and leaves multi-byte characters whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) {
    // ```
    for character in text.chars() {
        // What:
        // `match character` treats the three bash-expanded characters alike and copies every other character.
        // Why:
        // Backslash,
        // dollar and backquote each need a leading backslash; everything else is safe as itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ('\\$`'.includes(character)) { out += '\\' + character; } else { out += character; }
        // ```
        match character {
            // What:
            // This arm matches a backslash,
            // a dollar sign or a backquote,
            // and appends a backslash followed by the character itself.
            // Why:
            // The leading backslash stops bash from reading the next character as an escape or expansion.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // '\\' | '$' | '`' => { out += '\\'; out += character; }
            // ```
            '\\' | '$' | '`' => {
                // What: appends the escaping backslash.
                // Why: bash reads the following character literally after it.
                out.push('\\');
                // What: appends the character being escaped.
                // Why: the text itself must still appear in the prompt.
                out.push(character);
            }
            // What:
            // `_` copies every other character unchanged.
            // Why:
            // Letters,
            // spaces,
            // quotes and visible names need no bash escaping.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // _ => out += character
            // ```
            _ => out.push(character),
        }
    }
    // What:
    // `return out;` hands the escaped owned text back to the caller.
    // Why:
    // The crate denies implicit returns and the caller writes this text into `PS1`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}

/// What:
/// `fn escape_percent_for_zsh_prompt(text: &str) -> String` doubles every `%` in `text`.
/// `&str` is the borrowed input (sibling:
/// `String`,
/// owned);
/// `String` is the owned escaped result (sibling:
/// `&str`,
/// borrowed).
/// Why:
/// Zsh's `PROMPT` reads `%` followed by a code as a prompt escape;
/// `%%` displays one literal percent sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapePercentForZshPrompt(text: string): string
/// ```
fn escape_percent_for_zsh_prompt(text: &str) -> String {
    // What:
    // `String::new()` makes an empty owned string that grows as characters are appended.
    // Why:
    // Each character is copied once, with a second copy inserted after a percent sign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = '';
    // ```
    let mut out: String = String::new();
    // What:
    // `text.chars()` visits each Unicode character in turn.
    // Why:
    // Only `%` changes; letters and other characters stay as themselves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) {
    // ```
    for character in text.chars() {
        // What:
        // `if character == '%'` checks whether this character starts a zsh prompt escape.
        // Why:
        // A percent sign must appear twice to show once, while every other character is copied once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (character === '%') { out += '%%'; } else { out += character; }
        // ```
        if character == '%' {
            // What: appends two percent signs for one in the text.
            // Why: zsh reads `%%` as one literal percent sign.
            out.push_str("%%");
        } else {
            // What: appends the character unchanged.
            // Why: zsh reads no prompt escape from it.
            out.push(character);
        }
    }
    // What:
    // `return out;` hands the escaped owned text back to the caller.
    // Why:
    // The crate denies implicit returns and the caller writes this text into `PROMPT`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}
