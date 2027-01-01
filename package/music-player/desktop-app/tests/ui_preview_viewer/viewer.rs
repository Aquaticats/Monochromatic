//! What:
//!     `viewer.rs` is the red stand-in for the package's preview viewer.
//! Why:
//!     Before the change,
//!     the only viewer is the released `slint-viewer` 1.19.1 on `PATH`.
//!     Calling it shows the reported failure with the player's markup.

/// Import the standard library path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string
/// ```
use std::ffi::OsString;
/// Import the process builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as childProcess from "node:child_process";
/// ```
use std::process::Command;

/// Run the released viewer with the forwarded arguments.
/// What:
///     `run_from_arguments` skips the program name and passes every later word to `slint-viewer`.
/// Why:
///     This reproduces what the package's task did before the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runFromArguments(args: string[]): void {
///   execFileSync("slint-viewer", args.slice(1), { stdio: "inherit" });
/// }
/// ```
pub fn run_from_arguments<I, T>(arguments: I) -> anyhow::Result<()>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    // What: Collect the argument iterator into an owned vector.
    // Why: The first word is skipped and the rest passed to the command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = Array.from(arguments).map(String);
    // ```
    let words: Vec<OsString> = arguments.into_iter().map(Into::into).collect();
    // What: Start the released viewer command.
    // Why: It is the viewer the repository currently installs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command("slint-viewer");
    // ```
    let mut command = Command::new("slint-viewer");
    // What: Add the words after the program name.
    // Why: The command-line parser expects no program name in `args`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.args(words.slice(1));
    // ```
    command.args(words.iter().skip(1));
    // What: Run it and wait for its status.
    // Why: The test needs its failure, and the user needs its output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = command.statusSync();
    // ```
    let status = command.status()?;
    // What: Return an error when the viewer failed.
    // Why: The shell treats a nonzero status as failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!status.success) throw new Error(`slint-viewer failed with ${status}`);
    // ```
    if !status.success() {
        anyhow::bail!("slint-viewer failed with {status}");
    }
    // What: Return success when the viewer exited zero.
    // Why: The caller continues to read the written picture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
