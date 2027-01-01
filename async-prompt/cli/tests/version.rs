//! What:
//! Checks the answer of the built `async-prompt` program to `--version`.
//! Why:
//! Tools and a person read the program's name and version from this one line,
//! and only starting the built binary shows what the program really prints.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/version.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables,
/// and then starts it.
/// It never goes through a shell,
/// so no argument has to be quoted.
/// Why:
/// This test starts the built binary the way a person would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the result of a finished program.
/// What:
/// `Output` is the exit code together with everything the program wrote to its two outputs.
/// They are bytes and not text,
/// because a program may print anything.
/// Why:
/// The test checks the exit code and the line on standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// What:
/// Runs the built program with `--version` and checks its name and version.
/// Why:
/// `--version` is the one thing this package does so far,
/// and a wrong name or a missing version would break the tools that read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('--version prints the program name and its version', () => {
///   const output = spawnSync(binary, ['--version'], { encoding: 'utf8' });
///   expect(output.status).toBe(0);
///   expect(output.stdout).toContain(`async-prompt ${packageVersion}`);
/// });
/// ```
#[test]
fn version_prints_the_program_name_and_its_version() {
    // What:
    // `env!("CARGO_BIN_EXE_async-prompt")` is a macro that Cargo fills with the path of the
    // binary it built for this test.
    // `&str` is a borrowed text slice, lent to `Command::new` below instead of copied.
    // Why:
    // The test must start the built binary itself,
    // not a function of the library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const binary: string = process.env.CARGO_BIN_EXE_async_prompt!;
    // ```
    let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
    // What:
    // `Command` describes a program and its arguments, and `Command::new` starts that description.
    // `mut` marks a binding that may be changed later, here by adding an argument.
    // Why:
    // The program is started without a shell, so the argument needs no quoting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnCommand(binary);
    // ```
    let mut command: Command = Command::new(binary);
    // What:
    // `.arg` adds one word to the command's argument list.
    // Why:
    // `--version` is the one option whose answer this package promises.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.push('--version');
    // ```
    command.arg("--version");
    // What:
    // `.output()` starts the program, waits for it to end, and gives back a `Result`
    // that holds `Output` on success.
    // `.expect(...)` takes the `Output` out of that `Result` and ends the test with the
    // message when it is an error.
    // Why:
    // `--version` must start and exit cleanly,
    // and the message names what failed if the program could not be started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version: Output = command.output(); // a throw on failure
    // ```
    let version: Output = command.output().expect("start async-prompt");
    // What:
    // `.status.success()` is true when the program ended with exit code zero.
    // Why:
    // A tool that reads `--version` treats a non-zero code as a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(version.status).toBe(0);
    // ```
    assert!(version.status.success(), "`--version` must exit 0");
    // What:
    // `String::from_utf8_lossy` turns bytes into text and marks any byte that is not valid UTF-8.
    // `&version.stdout` lends the bytes to it without taking them out of `version`.
    // `.into_owned()` copies the resulting text into an owned `String`;
    // its sibling `.to_string()` would copy the text the same way.
    // Why:
    // The program prints text, and the checks below read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stdout: string = version.stdout.toString('utf8');
    // ```
    let stdout: String = String::from_utf8_lossy(&version.stdout).into_owned();
    // What:
    // `assert!` is a macro that ends the test with the message when its condition is false.
    // `.starts_with` checks the first characters of the text.
    // Why:
    // The version line must name the program first, as package managers read it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stdout.startsWith('async-prompt ')).toBe(true);
    // ```
    assert!(
        stdout.starts_with("async-prompt "),
        "version line must start with the program name: {stdout}"
    );
    // What:
    // `.contains` checks whether the text holds the version anywhere.
    // `env!("CARGO_PKG_VERSION")` is the package version, read at compile time.
    // Why:
    // The version line must carry the version this package was built as.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(stdout).toContain(packageVersion);
    // ```
    assert!(
        stdout.contains(env!("CARGO_PKG_VERSION")),
        "version line must hold the package version: {stdout}"
    );
}
