//! What:
//! Prepares a prompt's text for the shell that will receive it.
//! Why:
//! The text is made visible before layout,
//! and at the point it is written each shell's prompt syntax could read part of it as code or another character.
//! Bash receives the text through a shell variable named in `PS1`,
//! zsh receives it in `PROMPT` with each `%` doubled,
//! and fish and PowerShell receive it unchanged.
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
/// The function below picks its rule by this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PromptShell } from './shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// What:
/// `fn written_into_prompt(shell: PromptShell, text: &str) -> String` returns `text`
/// prepared for placement in `shell`'s prompt.
/// `PromptShell` is copied in by value because it is a Copy enum.
/// `&str` is the borrowed text it reads (sibling:
/// `String`,
/// which owns its characters);
/// `String` is the owned result it returns (sibling:
/// `&str`,
/// which cannot outlive its source).
/// Why:
/// The caller writes the result into bash's prompt variable or `PS1`,
/// zsh's `PROMPT`,
/// a fish prompt function or a PowerShell prompt function.
/// Bash receives the visible text unchanged:
/// the hook of piece 4 sets a shell variable to the returned text and names that variable in `PS1`,
/// as `/usr/share/git/completion/git-prompt.sh` lines 437 to 450 tells Git's own prompt to do:
///
/// ```text
/// If the shell would expand the contents of PS1 when drawing
/// the prompt, a raw ref name must not be included in PS1.
/// ...
/// Instead, the ref name should be placed in a separate global
/// variable (in the __git_ps1_* namespace to avoid colliding
/// with the user's environment) and that variable should be
/// referenced from PS1.  For example:
///
///     __git_ps1_foo=$(do_something_to_get_ref_name)
///     PS1="...stuff...\${__git_ps1_foo}...stuff..."
/// ```
///
/// Bash expands that variable once,
/// and it neither decodes backslash escapes nor expands `$` or backquotes inside its value.
/// Escaping `$` as `\$` in `PS1` is not used,
/// because a root probe on 2026-12-20 with bash 5.3 through `${PS1@P}` showed:
///
/// ```text
/// as root in a container: PS1='a\$b' gives a#b, and PS1='a\$(echo HACKED)b' gives a#(echo HACKED)b;
/// as a normal user: a$b and a$(echo HACKED)b;
/// PS1='a\044(echo HACKED)b' gives aHACKEDb for both:
/// an octal escape is decoded and then expanded, so it runs the command.
/// ```
///
/// Zsh doubles `%` because `PROMPT` reads `%` escapes,
/// and our text is never subject to `PROMPT_SUBST`.
/// Fish and PowerShell print the text and evaluate nothing in it.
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
        // `PromptShell::Bash` returns an owned copy of the text unchanged.
        // `String::from(text)` copies the borrowed `&str` into a new owned `String`.
        // Why:
        // The hook of piece 4 sets a shell variable to this text and names that variable in `PS1`;
        // bash then expands the variable without decoding or expanding its value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 'bash': return String(text);
        // ```
        PromptShell::Bash => String::from(text),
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
