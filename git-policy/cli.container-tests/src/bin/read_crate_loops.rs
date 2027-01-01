//! Report dependencies that loop between files or future crates.
//! Preserve the report even when it names a loop or cannot write the optional JSON copy.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the repository root finder.
///
/// What:
///     `repository_root` answers the repository root folder from this crate's manifest directory,
///     so the folder the command resolves paths in does not depend on the working directory.
/// Why:
///     `main` hands it to `run_command` as the default input when the user names no checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryRoot } from './container-image-base-image-constants.ts';
/// ```
use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
/// Import the loops command core.
///
/// What:
///     `run_command` reads one argument array,
///     the repository root and the current folder,
///     and answers the text and status the command would write.
/// Why:
///     the binary keeps only the process boundary and calls this tested core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCommand } from './crate-loop-command.ts';
/// ```
use git_policy_cli_container_tests::crate_loop_command::run_command;
/// Import the process argument and working folder readers.
///
/// What:
///     `env` reads the process argument vector and the current working folder;
///     its sibling `std::env::args` panics on an argument that is not valid UTF-8.
/// Why:
///     `main` sends the words after the program name and the current folder to the command core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2); process.cwd();
/// ```
use std::env;
/// Import the standard streams and the writing trait.
///
/// What:
///     `io::stdout` and `io::stderr` answer the process's two output streams,
///     and `Write as _` brings `write_all` into scope without a name for the trait;
///     its sibling `print!` adds no way to carry a write failure.
/// Why:
///     `main` writes the command's captured output to both streams and propagates a write failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(outcome.stdout); process.stderr.write(outcome.stderr);
/// ```
use std::io::{
    self,
    Write as _,
};
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` answers the command's own status as the process's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = outcome.status;
/// ```
use std::process::ExitCode;

/// Resolve user paths relative to the command and keep the current checkout as the default input.
fn main() -> io::Result<ExitCode> {
    let arguments: Vec<String> = env::args_os()
        .skip(1)
        .map(|word| return word.to_string_lossy().into_owned())
        .collect();
    let outcome = run_command(&arguments, &repository_root(), &env::current_dir()?);
    io::stdout().write_all(outcome.stdout.as_bytes())?;
    io::stderr().write_all(outcome.stderr.as_bytes())?;
    return Ok(if outcome.status == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    });
}
