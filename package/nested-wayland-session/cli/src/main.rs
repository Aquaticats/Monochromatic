//! Parse informational/usage requests before logging or starting Wayland.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Context retains application diagnostics without changing the public error type.
use anyhow::{
    Context,
    Result,
};
/// The library owns parsing and the compositor;
///  this binary owns process policy.
use nested_wayland_session::{
    parse_args,
    run,
};
/// What:
///  ExitCode is the process status returned from main,
///  unlike ().
/// Why:
///  The compositor must retain the hosted application's exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Equivalent to a final process.exitCode value.
/// ```
use std::process::ExitCode;
/// Log selection is installed only after command-line parsing succeeds.
use tracing_subscriber::EnvFilter;

/// Handle clap's help/version/usage exit policy while preserving other errors.
///
/// What:
///  downcast_ref borrows a typed clap error from anyhow's error envelope.
/// Why:
///  DisplayHelp exits successfully instead of becoming main's generic failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleCliError(error: Error): Error {
///   if (error instanceof CliError) error.printAndExit();
///   return error;
/// }
/// ```
fn handle_cli_error(error: anyhow::Error) -> anyhow::Error {
    // Some means this is clap's error; ordinary application errors pass through.
    if let Some(cli_error) = error.downcast_ref::<clap::Error>() {
        // clap prints to the appropriate stream and uses its documented exit code.
        cli_error.exit();
    }
    return error;
}

/// Run application work only after a validated non-informational invocation.
fn main() -> Result<ExitCode> {
    // What: `std::env::args_os()` iterates raw command-line arguments without requiring UTF-8.
    // Why: The hidden helper-supervisor mode carries an executable path that may not be UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rawArgs = process.argv.slice(2);
    // ```
    let mut raw_arguments = std::env::args_os();
    let _program_name = raw_arguments.next();
    let first_argument = raw_arguments.next();
    // What: Compare the first argument with the hidden process-tree guard token.
    // Why: The guard is a hidden mode of this same binary that kills the session's process group
    //      when the session ends, before logging or the CLI parser runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (firstArg === SESSION_TREE_GUARD_ARGUMENT) return guardSessionProcessTree(Number(secondArg));
    // ```
    if first_argument.as_deref()
        == Some(std::ffi::OsStr::new(
            nested_wayland_session::helper_process_lifetime::SESSION_TREE_GUARD_ARGUMENT,
        ))
    {
        let group_argument = raw_arguments
            .next()
            .context("the process-tree guard argument needs a process group number")?;
        let group_text = group_argument
            .to_str()
            .context("the process-tree guard's process group number is not UTF-8")?;
        let group: u32 = group_text
            .parse()
            .context("parsing the process-tree guard's process group number")?;
        return Ok(
            nested_wayland_session::helper_process_lifetime::guard_session_process_tree(group),
        );
    }
    // What: Compare the first argument with the shared hidden supervisor token.
    // Why: This mode runs before logging and the CLI parser so the helper supervisor is a
    //      mode of this same shipped binary rather than a second program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (firstArg === SUPERVISOR_ARGUMENT) return superviseHelper(secondArg);
    // ```
    if first_argument.as_deref()
        == Some(std::ffi::OsStr::new(
            nested_wayland_session::helper_process_lifetime::SUPERVISOR_ARGUMENT,
        ))
    {
        let Some(helper_program) = raw_arguments.next() else {
            return Err(anyhow::Error::msg(
                "the helper supervisor argument needs a program path",
            ));
        };
        // What: `raw_arguments.collect()` gathers every remaining argument as owned OS strings.
        // Why:  `speech-dispatcher` needs its config, socket, and log options passed through the
        //       supervisor; `at-spi2-registryd` simply receives an empty slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const helperArguments = [...rawArguments];
        // ```
        let helper_arguments: Vec<std::ffi::OsString> = raw_arguments.collect();
        return nested_wayland_session::helper_process_lifetime::supervise_helper(
            &helper_program,
            &helper_arguments,
        );
    }
    // What: `std::env::var_os(..)` checks the hidden module marker without parsing UTF-8.
    // Why:  `speech-dispatcher` passes only its module config path as argv[1], so the inherited
    //       marker selects the recording module role before clap sees that path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.env[SPEECH_RECORDING_MODULE_VARIABLE] !== undefined)
    //   return runRecordingModule(process.argv[2]);
    // ```
    if std::env::var_os(
        nested_wayland_session::speech_recording_module::SPEECH_RECORDING_MODULE_VARIABLE,
    )
    .is_some()
    {
        let Some(configuration_path) = first_argument else {
            return Err(anyhow::Error::msg(
                "the speech recording module needs its configuration file path",
            ));
        };
        if raw_arguments.next().is_some() {
            return Err(anyhow::Error::msg(
                "the speech recording module takes exactly one configuration file path",
            ));
        }
        return nested_wayland_session::speech_recording_module::run_for_configuration(
            &configuration_path,
        );
    }
    // What: collect creates an owned Vec<String> after dropping argv[0].
    // Why: Keep the existing parse_args interface, which excludes the binary name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let args: Vec<String> = std::env::args().skip(1).collect();
    // What: map_err handles clap's control-flow exits; ? propagates other failures.
    // Why: Help and invalid arguments must not connect to Wayland or start a child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const config = parseArgs(args); // CLI errors print and exit before run()
    // ```
    let config = parse_args(&args)
        .map_err(handle_cli_error)
        .context("parsing command-line arguments")?;

    // What: --list-gpus prints the devices and exits before logging or any Wayland setup.
    // Why: The listing is terminal output for a person, so it must not be mixed with log lines.
    if config.list_gpus {
        println!("{}", nested_wayland_session::gpu_device::list_gpus());
        return Ok(ExitCode::SUCCESS);
    }

    // What: unwrap_or_else supplies a default when the optional log filter is absent.
    // Why: Keep normal invocation's existing logging behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = tryReadLogFilter() ?? new EnvFilter('info');
    // ```
    let filter = match EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) => EnvFilter::new("info"),
    };
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();

    // What: `keep_process_tree_with_the_session()` puts this process in its own group and starts
    //       the guard that ends that whole group when this process ends.
    // Why: No child, grandchild or activated helper of the session may outlive it, even after SIGKILL.
    nested_wayland_session::helper_process_lifetime::keep_process_tree_with_the_session()
        .context("guarding the session's process tree")?;

    // Run the validated child workflow and propagate compositor startup failures.
    let code = run(config)?;
    // What: Ok wraps success and ExitCode narrows to the operating system's byte status.
    // Why: Preserve the hosted client's exit result instead of always returning zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return code & 0xff;
    // ```
    return Ok(ExitCode::from(code as u8));
}
