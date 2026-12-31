#![cfg(windows)]
//! What:
//! Checks that the hook `async-prompt init pwsh` prints leaves Windows PowerShell 5.1 as it was,
//! and says that PowerShell 7 is needed.
//! Why:
//! Windows ships PowerShell 5.1,
//! which lacks the argument list the worker is started with,
//! so a person who adds the hook there got an error at every prompt.

use monochromatic_empty_home as _;

/// Import the type that starts a program.
/// What:
///     `std::process::Command` collects a program name and its arguments,
/// then runs it;
///     its sibling `std::process::Child` is the handle of a program already running.
/// Why:
///     The test runs the real `powershell.exe` with the real `async-prompt` hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     Loads the hook in Windows PowerShell and then asks for one prompt.
///     `#[test]` marks the function as a test for the test runner.
/// Why:
///     The person must keep a working prompt,
///     see the reason once and get no error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('windows PowerShell 5.1 keeps its prompt and is told why', () => { /* ... */ });
/// ```
#[test]
fn windows_powershell_5_1_keeps_its_prompt_and_is_told_why() {
    // What:     `env!("CARGO_BIN_EXE_async-prompt")` is the path of the built program,
    //           written into the test while it compiles; `&str` is a borrowed text,
    //           the sibling of the owned `String`.
    // Why:      The test loads the hook of this build, not of an installed one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binary = process.env.CARGO_BIN_EXE_async_prompt!;
    // ```
    let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
    // What:     `format!` builds an owned `String`, putting the value at `{}`;
    //           `.replace('\'', "''")` doubles each single quote, PowerShell's escape inside `'...'`.
    // Why:      One script loads the hook, compares the `prompt` function with what it was,
    //           draws a prompt and counts the errors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `$before = ...; Invoke-Expression (& '${binary.replaceAll("'", "''")}' init pwsh | Out-String); ...`;
    // ```
    let script: String = format!(
        "$before = (Get-Command prompt).Definition; \
         Invoke-Expression (& '{}' init pwsh | Out-String); \
         \"SAME=$((Get-Command prompt).Definition -eq $before)\"; \
         $null = prompt; \
         \"ERRORS=$($Error.Count)\"",
        binary.replace('\'', "''")
    );
    // What:     `Command::new(...).args([...]).output()` runs the program and collects what it printed;
    //           `&script` lends the text without giving it away;
    //           `.expect(...)` takes the successful value or fails the test with that message.
    // Why:      `powershell.exe` is Windows PowerShell, which every Windows has.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command', script]);
    // ```
    let output = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .expect("run powershell.exe");
    // What:     `String::from_utf8_lossy` reads bytes as text, replacing what is not UTF-8;
    //           `format!` joins the two streams into one owned `String`.
    // Why:      Where the host prints a warning is its choice, so both streams are read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = output.stdout.toString() + output.stderr.toString();
    // ```
    let printed: String = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    // What:     `assert!` fails the test when the condition is false, printing the message;
    //           `{printed}` puts the variable into that message.
    // Why:      The reason must reach the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(printed.includes('needs PowerShell 7'), printed);
    // ```
    assert!(
        printed.contains("needs PowerShell 7"),
        "no reason given: {printed}"
    );
    // The `prompt` function is the one the shell had before the hook was loaded.
    assert!(
        printed.contains("SAME=True"),
        "the prompt was replaced: {printed}"
    );
    // Loading the hook and drawing a prompt left no error behind.
    assert!(
        printed.contains("ERRORS=0"),
        "errors were raised: {printed}"
    );
}
