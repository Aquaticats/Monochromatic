//! What:
//! Checks the zsh,
//! fish and PowerShell prompt rules,
//! and that quotes and empty text survive every shell.
//! Why:
//! These rules differ from bash's,
//! and all four shells must show hostile text as itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/shell_prompt_escaping_rules.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the closed set of shells whose prompt can receive text.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell in this package.
/// Why:
/// These tests select the encoder rule for each shell through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PromptShell } from '../src/making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the function that escapes text for a shell's prompt.
/// What:
/// `written_into_prompt` applies one shell's prompt escaping.
/// Why:
/// These tests compare its output for each shell's rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writtenIntoPrompt } from '../src/making_text_safe_for_a_shell_and_a_terminal/text_written_into_a_prompt.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::text_written_into_a_prompt::written_into_prompt;

/// Zsh doubles percent signs and leaves dollar,
/// backquote,
/// quotes and backslash unchanged.
#[test]
fn zsh_doubles_percent_and_leaves_the_rest() {
    // What:
    // `r"..."` holds percent escapes,
    // a variable,
    // command substitution,
    // backquotes and a backslash.
    // Why:
    // `PROMPT` reads `%` but our text is never subject to `PROMPT_SUBST`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = '100% %F{red} $HOME $(id) `id` \\u';
    // ```
    let input: &str = r"100% %F{red} $HOME $(id) `id` \u";
    // What:
    // Every `%` appears twice, and every other character stays as written.
    // Why:
    // Zsh then displays the same text and reads no prompt escape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(writtenIntoPrompt('zsh', input)).toBe('100%% %%F{red} $HOME $(id) `id` \\u');
    // ```
    let expected: &str = r"100%% %%F{red} $HOME $(id) `id` \u";
    assert_eq!(written_into_prompt(PromptShell::Zsh, input), expected);
}

/// Zsh doubles a percent sign that is already doubled.
#[test]
fn zsh_doubles_already_escaped_percent() {
    // What:
    // `"100%%"` holds two percent signs as a person would type them in a zsh prompt.
    // Why:
    // Our text is data,
    // so each of its `%` characters must be shown literally by its own pair.
    // This checks the text-that-is-already-escaped case for zsh.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(writtenIntoPrompt('zsh', '100%%')).toBe('100%%%%');
    // ```
    assert_eq!(written_into_prompt(PromptShell::Zsh, "100%%"), "100%%%%");
}

/// Fish and PowerShell print the text unchanged.
#[test]
fn fish_and_powershell_leave_text_unchanged() {
    // What:
    // `input` holds shell-looking text with a dollar command,
    // backquotes,
    // percent escapes,
    // quotes,
    // a backslash and an already doubled percent.
    // Why:
    // Both prompts evaluate nothing in the text they receive.
    // This checks the text-that-is-already-escaped case for those shells.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = '$(id) `id` 100%% %F{red} it\'s "quoted" \\$HOME';
    // ```
    let input: &str = r#"$(id) `id` 100%% %F{red} it's "quoted" \$HOME"#;
    // What:
    // `[PromptShell::Fish, PromptShell::PowerShell]` lists the two shells that evaluate nothing.
    // Why:
    // Both match the same encoder arm and both must return the same text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const shell of [PromptShell.Fish, PromptShell.PowerShell]) { ... }
    // ```
    let shells: [PromptShell; 2] = [PromptShell::Fish, PromptShell::PowerShell];
    for shell in shells {
        // What: calls the encoder for one printing shell.
        // Why: its result must equal the input exactly.
        assert_eq!(written_into_prompt(shell, input), input, "{shell:?}");
    }
}

/// Quotes stay as written in every shell.
#[test]
fn quotes_stay_as_written_in_every_shell() {
    // What:
    // `r#"..."#` is a raw string whose quotes may include `"` as long as not followed by `#`.
    // Why:
    // Both single and double quotes appear in hostile branch names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quoted = 'it\'s "quoted"';
    // ```
    let quoted: &str = r#"it's "quoted""#;
    // What:
    // `[PromptShell::Bash, ...]` names every shell the package handles.
    // Why:
    // None of the prompt languages uses quotes to delimit text,
    // so all four must return them unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const shell of allShells) expect(writtenIntoPrompt(shell, quoted)).toBe(quoted);
    // ```
    let shells: [PromptShell; 4] = [
        PromptShell::Bash,
        PromptShell::Zsh,
        PromptShell::Fish,
        PromptShell::PowerShell,
    ];
    for shell in shells {
        // What: compares one shell's encoded quotes with the original text.
        // Why: a shell-specific escape of quotes would change what the person sees.
        assert_eq!(written_into_prompt(shell, quoted), quoted, "{shell:?}");
    }
}

/// Empty text stays empty for every shell.
#[test]
fn empty_text_stays_empty_for_every_shell() {
    // What:
    // `""` is an empty borrowed text.
    // Why:
    // A segment with no value must write no characters into any prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const shell of allShells) expect(writtenIntoPrompt(shell, '')).toBe('');
    // ```
    let shells: [PromptShell; 4] = [
        PromptShell::Bash,
        PromptShell::Zsh,
        PromptShell::Fish,
        PromptShell::PowerShell,
    ];
    for shell in shells {
        // What: checks one shell's result for empty input.
        // Why: it must remain empty.
        assert_eq!(written_into_prompt(shell, ""), "", "{shell:?}");
    }
}
