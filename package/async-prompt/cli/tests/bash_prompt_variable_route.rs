#![cfg(unix)]

//! What:
//! Runs real bash with the prompt variable route and checks hostile text comes out literally.
//! Why:
//! Bash decodes backslash escapes and expands `$` and backquotes in `PS1` itself,
//! so the text reaches `PS1` through a shell variable that `PS1` names.
//! This test runs `bash --norc --noprofile -c` and reads the rendered prompt through `${PS1@P}`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/bash_prompt_variable_route.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the closed set of shells whose prompt can receive text.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell in this package.
/// Why:
/// The test asks for bash's rule through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PromptShell } from '../src/making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the function that prepares text for a shell's prompt.
/// What:
/// `written_into_prompt` gives the text that goes into bash's prompt variable.
/// Why:
/// The test places the function's result in the variable bash reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writtenIntoPrompt } from '../src/making_text_safe_for_a_shell_and_a_terminal/text_written_into_a_prompt.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::text_written_into_a_prompt::written_into_prompt;

/// Import the terminal visible-name function.
/// What:
/// `visible` replaces control and hidden characters with visible names.
/// Why:
/// The test checks the whole pipeline from raw hostile text to bash's rendered prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../src/making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// Import the way to start another program.
/// What:
/// `Command` describes a program and its arguments,
/// then starts it without a shell in between.
/// Why:
/// The test starts real bash and passes the hostile text as an argument instead of shell code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit status together with the bytes on standard output and standard error.
/// Why:
/// The test checks bash's status and exact rendered prompt bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// What:
/// The shell variable name the test's `PS1` names and the hook of piece 4 will set.
/// `&str` is borrowed text in the program's data (sibling:
/// `String`,
/// owned and growable).
/// Why:
/// The name is written once so the script's assignment and its `PS1` reference cannot drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BASH_PROMPT_VARIABLE = '__async_prompt_text';
/// ```
const BASH_PROMPT_VARIABLE: &str = "__async_prompt_text";

/// What:
/// Untrusted text a branch,
/// folder name or tool output can carry:
/// command substitutions,
/// backquotes,
/// quotes,
/// percent escapes,
/// backslash escapes and visible control names.
/// `&[&str]` is a borrowed slice of borrowed text slices (siblings:
/// `Vec<&str>`,
/// owned and growable;
/// `[&str; N]`,
/// fixed length).
/// Why:
/// Each input goes through `visible` and then into the variable bash reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOSTILE_INPUTS: readonly string[] = [...];
/// ```
const HOSTILE_INPUTS: &[&str] = &[
    "$(echo HACKED)",
    "`echo HACKED`",
    "$HOME $(id)",
    r#"it's "quoted""#,
    "100% %F{red}",
    "one\ntwo\r\x1b[2J",
    r"a\$b a\$(echo HACKED)b a\044(echo HACKED)b",
    r"\u \h \w \n \\ \$ \`",
    "$(id) `id` 100% %F{red} it's \"quoted\" one\ntwo one\rtwo \x1b[2J",
    "already ^[[2J <U+202E> visible",
];

/// What:
/// Runs `bash --norc --noprofile -c` with a script that sets the prompt variable to `variable_value`,
/// sets `PS1` to a reference to that variable,
/// and prints `${PS1@P}`.
/// `&str` is the borrowed variable value (sibling:
/// `String`,
/// owned).
/// `String` is the owned printed prompt it returns (sibling:
/// `&str`,
/// borrowed).
/// Why:
/// Only a real bash shows that bash expands the variable without decoding or expanding its value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderedPrompt(variableValue: string): string
/// ```
fn rendered_prompt(variable_value: &str) -> String {
    // What:
    // `format!` fills the variable name into the bash script's assignment and its `PS1` reference.
    // `{{` and `}}` write literal braces around the name.
    // Why:
    // The script sets the variable and names it in `PS1`,
    // which is what the hook of piece 4 will do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf -v ${name} '%s' "$1"\\nPS1='\\${${name}}'\\nprintf '%s' "\\${PS1@P}"`;
    // ```
    let script: String = format!(
        "printf -v {name} '%s' \"$1\"\nPS1='${{{name}}}'\nprintf '%s' \"${{PS1@P}}\"",
        name = BASH_PROMPT_VARIABLE,
    );
    // What:
    // `Command::new("bash")` describes starting bash directly.
    // Why:
    // The test runs real bash rather than the host's startup files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand('bash');
    // ```
    let mut command: Command = Command::new("bash");
    // What:
    // `.args([...])` passes the options,
    // the script,
    // a `$0` name and the hostile text as `$1`.
    // Why:
    // `--norc --noprofile` skips startup files,
    // and an argument keeps the shell from parsing the hostile text before it reaches the variable.
    command.args([
        "--norc",
        "--noprofile",
        "-c",
        script.as_str(),
        "bash",
        variable_value,
    ]);
    // What:
    // `.env_clear()` removes inherited environment variables from the child bash.
    // Why:
    // A parent `BASH_ENV` or `PS1` must not change the test's answer.
    command.env_clear();
    // What:
    // `.output()` starts bash,
    // waits for it to end,
    // and returns a `Result` holding `Output`.
    // `.expect(...)` takes the `Output` out and ends the test with the message when bash cannot start.
    // Why:
    // The test needs bash's status and printed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output: SpawnSyncReturns = command.output(); // a throw on failure
    // ```
    let output: Output = command.output().expect("start bash");
    // What:
    // `.status.success()` is true when bash exited with code zero.
    // Why:
    // A failed bash invocation must not be mistaken for a printed prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(0);
    // ```
    assert!(
        output.status.success(),
        "bash failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    // What:
    // `String::from_utf8(output.stdout)` turns the printed bytes into an owned `String`.
    // `.expect(...)` takes the `String` out and fails the test when the bytes are not UTF-8.
    // Why:
    // The prompt text started as a `String`, so matching UTF-8 proves every byte survived.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return output.stdout.toString('utf8');
    // ```
    return String::from_utf8(output.stdout).expect("bash prompt output is UTF-8");
}

/// What:
/// Every hostile input reaches bash's rendered prompt literally through the variable route.
/// Why:
/// `PS1` escaping with `\$` is not used,
/// because the root probe on 2026-12-20 with bash 5.3 showed `PS1='a\$b'` gives `a#b` for root,
/// and `PS1='a\044(echo HACKED)b'` gives `aHACKEDb` for both root and ordinary users.
#[test]
fn hostile_text_is_literal_in_a_bash_prompt_variable() {
    // What:
    // `HOSTILE_INPUTS` is the borrowed list of hostile raw texts.
    // Why:
    // The loop checks every case through the full pipeline and real bash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const rawText of HOSTILE_INPUTS) { ... }
    // ```
    for input in HOSTILE_INPUTS {
        // What:
        // `*input` dereferences the borrowed `&&str` to the `&str` text it points at.
        // Why:
        // `visible` takes a borrowed `&str`, and the input stays alive in the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rawText: string = input;
        // ```
        let raw_text: &str = *input;
        // What:
        // `visible(raw_text)` replaces control and hidden characters before shell preparation.
        // Why:
        // The prompt must show visible names for those characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shown: string = visible(rawText);
        // ```
        let shown: String = visible(raw_text);
        // What:
        // `&shown` lends the visible text to `written_into_prompt` for bash.
        // Why:
        // The returned text is what the hook places in the shell variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const variableValue: string = writtenIntoPrompt(PromptShell.Bash, shown);
        // ```
        let variable_value: String = written_into_prompt(PromptShell::Bash, &shown);
        // What:
        // `rendered_prompt` sets that shell variable and returns what bash renders from `${PS1@P}`.
        // Why:
        // Comparing with `shown` proves bash neither decodes nor expands the value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const printed: string = renderedPrompt(variableValue);
        // ```
        let printed: String = rendered_prompt(&variable_value);
        // What:
        // `assert_eq!` compares bash's rendered prompt with the visible text.
        // Why:
        // A root shell must see the same literal text as an ordinary user.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(printed).toBe(shown);
        // ```
        assert_eq!(printed, shown, "input {raw_text:?}");
    }
}
