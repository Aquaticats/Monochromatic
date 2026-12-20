//! What:
//! Checks that hostile prompt text is made visible and then encoded for bash and zsh.
//! Why:
//! Each shell has its own prompt syntax,
//! and the hostile set must show as itself in every one of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/text_written_into_a_prompt.test.ts
//! ```

/// Import the closed set of shells whose prompt can receive text.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell in this package.
/// Why:
/// The tests choose each shell's encoding rule through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type PromptShell } from '../src/making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the function that escapes text for a shell's prompt.
/// What:
/// `written_into_prompt` is the package function that applies one shell's prompt escaping.
/// Why:
/// The tests check its output for each shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writtenIntoPrompt } from '../src/making_text_safe_for_a_shell_and_a_terminal/text_written_into_a_prompt.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::text_written_into_a_prompt::written_into_prompt;

/// Import the terminal visible-name function.
/// What:
/// `visible` replaces control and hidden characters with visible names before encoding.
/// Why:
/// The tests run the same order the prompt uses:
/// visible names first,
/// then shell encoding at the point of writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../src/making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// What:
/// One hostile text holding command substitution,
/// backquotes,
/// a percent escape,
/// quotes,
/// a newline,
/// a carriage return and an escape sequence.
/// Why:
/// Every shell test passes this same untrusted text through the pipeline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOSTILE_TEXT = '$(id) `id` 100% %F{red} it\'s "quoted" one\ntwo one\rtwo \x1b[2J';
/// ```
const HOSTILE_TEXT: &str = "$(id) `id` 100% %F{red} it's \"quoted\" one\ntwo one\rtwo \x1b[2J";

/// What:
/// What bash's `PS1` must receive for `HOSTILE_TEXT`.
/// Why:
/// `$` and backquotes gain a backslash,
/// and the controls become their caret names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASH_HOSTILE = '\\$(id) \\`id\\` 100% %F{red} it\'s "quoted" one^Jtwo one^Mtwo ^[[2J';
/// ```
const BASH_HOSTILE: &str = r#"\$(id) \`id\` 100% %F{red} it's "quoted" one^Jtwo one^Mtwo ^[[2J"#;

/// What:
/// What zsh's `PROMPT` must receive for `HOSTILE_TEXT`.
/// Why:
/// Each `%` is doubled,
/// while `$` and backquotes stay literal because `PROMPT_SUBST` is not used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZSH_HOSTILE = '$(id) `id` 100%% %%F{red} it\'s "quoted" one^Jtwo one^Mtwo ^[[2J';
/// ```
const ZSH_HOSTILE: &str = r#"$(id) `id` 100%% %%F{red} it's "quoted" one^Jtwo one^Mtwo ^[[2J"#;

/// What:
/// What fish's and PowerShell's prompts must receive for `HOSTILE_TEXT`.
/// Why:
/// Both print the visible text and evaluate nothing in it,
/// so only the visible-name step changes the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRINTING_HOSTILE = '$(id) `id` 100% %F{red} it\'s "quoted" one^Jtwo one^Mtwo ^[[2J';
/// ```
const PRINTING_HOSTILE: &str = r#"$(id) `id` 100% %F{red} it's "quoted" one^Jtwo one^Mtwo ^[[2J"#;

/// What:
/// Runs raw text through the two safety steps in their order:
/// visible names first,
/// then shell encoding at the point of writing.
/// Why:
/// The tests need the same result the prompt writer will place in the shell's prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptText(shell: PromptShell, rawText: string): string {
///   const shown = visible(rawText);
///   return writtenIntoPrompt(shell, shown);
/// }
/// ```
fn prompt_text(
    shell: PromptShell,
    raw_text: &str,
) -> String {
    // What:
    // `visible(raw_text)` returns an owned `String` of visible names.
    // Why:
    // The layout and the shell encoder both work on visible text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shown: string = visible(raw_text);
    // ```
    let shown: String = visible(raw_text);
    // What:
    // `&shown` lends the owned text to `written_into_prompt` without moving it.
    // Why:
    // The function returns the encoded copy and the test keeps `shown` until it ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return writtenIntoPrompt(shell, shown);
    // ```
    return written_into_prompt(shell, &shown);
}

/// What:
/// The hostile text is safe in all four shells.
/// Why:
/// One test covers every shell branch and the whole hostile set the design names.
#[test]
fn hostile_text_is_safe_in_every_shell() {
    // What:
    // An array of shell-and-expected pairs; `[(A, B); 4]` fixes four entries.
    // Why:
    // The loop checks each shell's own expected output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cases: [PromptShell, string][] = [...];
    // ```
    let cases: [(PromptShell, &str); 4] = [
        (PromptShell::Bash, BASH_HOSTILE),
        (PromptShell::Zsh, ZSH_HOSTILE),
        (PromptShell::Fish, PRINTING_HOSTILE),
        (PromptShell::PowerShell, PRINTING_HOSTILE),
    ];
    // What:
    // `for (shell, expected) in cases` destructures each pair (Rust arrays are iterated by value).
    // Why:
    // Each turn compares one shell's whole output with what that shell must show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [shell, expected] of cases) { ... }
    // ```
    for (shell, expected) in cases {
        // What:
        // `prompt_text` runs the visible step then the shell encoding for `shell`.
        // Why:
        // `encoded` is what the prompt writer would give the shell for the hostile text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const encoded = promptText(shell, HOSTILE_TEXT);
        // ```
        let encoded: String = prompt_text(shell, HOSTILE_TEXT);
        // What:
        // `assert_eq!` compares the encoded text with the expected text for this shell.
        // Why:
        // A missed escape or a doubled one fails here with the shell in the message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(encoded).toBe(expected);
        // ```
        assert_eq!(encoded, expected, "{shell:?}");
        // What:
        // `['\n', '\r', '\x1b']` is an array of the raw terminal-acting characters.
        // Why:
        // No control character may survive into the prompt text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const control of ['\n', '\r', '\x1b']) {
        //   expect(encoded.includes(control)).toBe(false);
        // }
        // ```
        let controls: [char; 3] = ['\n', '\r', '\x1b'];
        for control in controls {
            // What: `encoded.contains(control)` asks whether the raw character is present.
            // Why: its presence would act on the terminal instead of showing a name.
            assert!(!encoded.contains(control), "{shell:?} kept {control:?}");
        }
    }
}

/// Bash escapes backslash,
/// dollar and backquote,
/// and leaves every other character unchanged.
#[test]
fn bash_escapes_backslash_dollar_and_backquote() {
    // What:
    // `r"..."` is a Rust raw string: backslashes are literal characters in the text.
    // Why:
    // The input names a backslash before `u`,
    // two backslashes,
    // a dollar variable,
    // a command substitution and backquotes without Rust escaping getting in the way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = '\\u \\\\ $HOME $(id) `id`';
    // ```
    let input: &str = r"\u \\ $HOME $(id) `id`";
    // What:
    // The expected text doubles every backslash and puts one before `$` and each backquote.
    // Why:
    // Bash then displays the exact original characters instead of expanding them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(writtenIntoPrompt('bash', input)).toBe('\\\\u \\\\\\\\ \\$HOME \\$(id) \\`id\\`');
    // ```
    let expected: &str = r"\\u \\\\ \$HOME \$(id) \`id\`";
    // What:
    // `written_into_prompt` gets the shell as a value and the text by borrow.
    // Why:
    // This checks bash's rule without the visible-name step changing the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(writtenIntoPrompt(PromptShell.Bash, input)).toBe(expected);
    // ```
    assert_eq!(written_into_prompt(PromptShell::Bash, input), expected);
}

/// Bash keeps text that is already escaped as literal text.
#[test]
fn bash_keeps_already_escaped_text_literal() {
    // What:
    // `r"\$HOME \\u 100%%"` already contains a backslash before a dollar and two before `u`.
    // Why:
    // Escaping every backslash and dollar must not let bash decode the old escapes again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = '\\$HOME \\\\u 100%%';
    // ```
    let input: &str = r"\$HOME \\u 100%%";
    // What:
    // Each backslash becomes two and each dollar gains one,
    // leaving the original text printable.
    // Why:
    // The branches for backslash and dollar are both exercised on already-escaped text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(writtenIntoPrompt('bash', input)).toBe('\\\\\\$HOME \\\\\\\\u 100%%');
    // ```
    let expected: &str = r"\\\$HOME \\\\u 100%%";
    assert_eq!(written_into_prompt(PromptShell::Bash, input), expected);
}
