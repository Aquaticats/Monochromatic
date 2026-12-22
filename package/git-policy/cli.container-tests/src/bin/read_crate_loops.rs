//! Report dependencies that loop between files or future crates.
//! Preserve the report even when it names a loop or cannot write the optional JSON copy.

use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
use git_policy_cli_container_tests::crate_loop_command::run_command;
use std::env;
use std::io::{self, Write as _};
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
    return Ok(if outcome.status == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE });
}
