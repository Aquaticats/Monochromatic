//! What:
//!  The managed-Git-lock guest driver's command-line entry,
//!  option defaults,
//!  log-folder creation and step dispatch.
//! Why:
//!  The TypeScript driver reads one step word and the shared guest flags,
//!  creates its log folder,
//!  resolves its backend first and reports a refusal by name and sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
//! await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
//! await step(chosen);
//! ```

/// What:
///  The driver's fixed default guest name,
///  label and default log-folder name.
///  Each is a borrowed static word (sibling `String` would allocate one copy
///  for a constant).
/// Why:
///  The option conversion and the finished line print these exact words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_GUEST_NAME, DEFAULT_LOG_DIRECTORY_NAME } from './managed-git-lock-guest.ts';
/// ```
use crate::check_guest_git_lock_constants::{
    DEFAULT_GUEST_NAME,
    DEFAULT_LOG_DIRECTORY_NAME,
    LABEL,
};

/// What:
///  The driver's output sink trait.
///  The sink receives each line as it is written (sibling `String` would only collect after the process ended).
/// Why:
///  The driver reports finished and refused lines through one sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(line);
/// ```
use crate::check_guest_git_lock_output::DriverOutput;

/// What:
///  The driver's guest steps and context record.
///  The step operations borrow the runner and context (sibling free functions
///  would repeat the context arguments at every call).
/// Why:
///  The command line dispatches each step word to its ported operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const steps = new Map([['create', ...], ['prepare', ...], ...]);
/// ```
use crate::check_guest_git_lock_steps::{
    ManagedLockGuestContext,
    run_all_step,
    run_pool_step,
    run_recipe_step,
    run_work_step,
};

/// What:
///  The shared guest driver command parser and option conversion.
///  `parse_guest_driver_command` accepts the shared guest flags with clap
///  (sibling `guest_driver_options` scans the old argv manually and ignores unknown flags).
/// Why:
///  The Rust port parses command arguments with clap and keeps the shared defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// ```
use git_policy_cli_container_tests::guest_options_clap::{
    guest_driver_options_from_command,
    parse_guest_driver_command,
};

/// What:
///  The shared backend resolver from a clap command and its legacy word scan.
///  `guest_cli_backend_from_command` resolves the typed command or returns the
///  shared error (sibling `guest_backend_word_of` reads a post-step word the clap parser rejected).
/// Why:
///  A missing or unknown backend refuses before any log folder or guest step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const backend = guestBackend();
/// ```
use git_policy_cli_container_tests::guest_execution_guest_cli_hooks::guest_cli_backend_from_command;
/// Import the legacy backend word scan and the shared resolver.
/// What:
///     `guest_backend_word_of(arguments)` reads the `--backend` word from a raw command line;
///     `resolve_guest_backend(raw, env_word)` resolves it or `MVM_BACKEND` and refuses a missing or unknown word.
/// Why:
///     When clap rejects a mistyped `--backend` value,
///     `run_driver_cli` reads that word with the first and refuses with the shared backend sentence from the second
///     instead of clap's own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackendWordOf, resolveGuestBackend } from './mvm-guest-backend.ts';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};

/// What:
///  The shared folder mode for a driver's log directory.
///  `FOLDER_MODE` is a `u32` permission value (sibling `u16` would need a cast
///  for `Permissions::from_mode`).
/// Why:
///  The log folder holds guest output and stays private to its account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
use git_policy_cli_container_tests::guest_options_bounds::FOLDER_MODE;

/// What:
///  The Node-compatible POSIX path join for the default log directory.
///  `join_posix` returns an owned `String` and resolves `..` lexically
///  (sibling `Path::join` would keep `..` unresolved).
/// Why:
///  The default log path is spelled below the wrapper package root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', DEFAULT_LOG_DIRECTORY_NAME);
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// What:
///  The typed refusal every driver step returns.
///  It carries the TypeScript error class name and sentence (sibling `io::Error` would print only the OS sentence).
/// Why:
///  The driver catches any step refusal and prints its name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  The program runner seam every guest step reads through.
///  A generic runner lets production inherit the environment while tests pass
///  one isolated environment (sibling concrete runner would fix one).
/// Why:
///  The driver executes its steps through the shared supervisor runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, argumentWords, { env });
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::ProgramRunner;

/// What:
///  The chosen guest record passed to every step.
///  `GuestChosen` owns the parsed name and log folder (sibling `&str` would borrow from the options record).
/// Why:
///  The whole-run order and direct steps take the same chosen guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions(...);
/// ```
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// What:
///  The map of environment variables for provider records and the backend default.
///  `BTreeMap` owns names and values in sorted order (sibling `HashMap` is unordered).
/// Why:
///  Provider resolution reads `MVM_PROVIDER_RECORDS_DIR` and `HOME` without changing process-wide state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.MVM_BACKEND;
/// ```
use std::collections::BTreeMap;

/// What:
///  The borrowed filesystem path view for the wrapper package root.
///  `Path` borrows the caller's path (sibling `PathBuf` would own a copy for one path join).
/// Why:
///  The default log path and snapshot source sit below this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packageRoot = resolve(import.meta.dirname, '../../..');
/// ```
use std::path::Path;

/// What:
///  The file creation and permission calls that make the log directory.
///  These borrow the folder path and set its owner-only mode (sibling
///  `DirBuilder` with mode is masked by the process umask).
/// Why:
///  The captured log folder carries mode `0700` whatever the runner's umask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
use std::fs::{
    create_dir_all,
    set_permissions,
};
/// Import the Unix extension trait that turns an integer into permission bits.
/// What:
///     `PermissionsExt` is the trait whose `from_mode` makes a `Permissions` value from an octal mode number.
/// Why:
///     `ensure_log_directory` calls `Permissions::from_mode(FOLDER_MODE)`,
///     which does not compile unless this trait is in scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(chosen.logDir, 0o700);
/// ```
use std::os::unix::fs::PermissionsExt;

/// The default log directory below the wrapper package root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', 'target', DEFAULT_LOG_DIRECTORY_NAME);
/// ```
pub fn default_log_directory(package_root: &Path) -> String {
    let root_text: String = package_root.to_string_lossy().into_owned();
    return join_posix(&[
        root_text,
        String::from("git-policy/cli"),
        String::from("target"),
        String::from(DEFAULT_LOG_DIRECTORY_NAME),
    ]);
}

/// Make the driver's log folder,
/// creating parents with the private mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(chosen.logDir, { recursive: true, mode: FOLDER_MODE });
/// ```
fn ensure_log_directory(log_dir: &str) -> Result<(), GuestScriptRefusal> {
    let folder: &Path = Path::new(log_dir);
    let existed: bool = folder.exists();
    if existed && folder.is_dir() {
        return Ok(());
    }
    if let Err(error) = create_dir_all(folder) {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    if !existed
        && let Err(error) =
            set_permissions(folder, std::fs::Permissions::from_mode(FOLDER_MODE))
    {
        return Err(GuestScriptRefusal::plain(error.to_string()));
    }
    return Ok(());
}

/// Report one refusal as the node class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(`${error.name}: ${error.message}\n`);
/// ```
fn report_refusal<Output: DriverOutput>(
    output: &mut Output,
    refusal: &GuestScriptRefusal,
) {
    let line: String = format!("{}: {}", refusal.name(), refusal.message());
    output.stderr_line(line.as_str());
}

/// Run the driver's command line and return its exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions(...); await mkdir(chosen.logDir); await step(chosen);
/// ```
pub fn run_driver_cli<Runner: ProgramRunner, Output: DriverOutput>(
    arguments: &[String],
    environment: &BTreeMap<String, String>,
    runner: &mut Runner,
    package_root: &Path,
    output: &mut Output,
) -> i32 {
    let command = match parse_guest_driver_command(arguments) {
        Ok(parsed) => parsed,
        Err(error) => {
            if error.kind() == clap::error::ErrorKind::InvalidValue {
                let word: String = guest_backend_word_of(arguments);
                if !word.is_empty() {
                    let env_word: Option<&str> =
                        environment.get("MVM_BACKEND").map(String::as_str);
                    if let Err(backend_error) =
                        resolve_guest_backend(Some(word.as_str()), env_word)
                    {
                        let line: String = format!(
                            "{}: {}",
                            backend_error.name(),
                            backend_error.message()
                        );
                        output.stderr_line(line.as_str());
                        return 1;
                    }
                }
            }
            let rendered: String = error.to_string();
            output.stderr_text(rendered.as_str());
            return error.exit_code();
        }
    };
    let default_log_dir: String = default_log_directory(package_root);
    let options = guest_driver_options_from_command(
        &command,
        DEFAULT_GUEST_NAME,
        default_log_dir.as_str(),
    );
    let env_word: Option<&str> = environment.get("MVM_BACKEND").map(String::as_str);
    let backend = match guest_cli_backend_from_command(&command, env_word) {
        Ok(resolved) => resolved,
        Err(error) => {
            let line: String = format!("{}: {}", error.name(), error.message());
            output.stderr_line(line.as_str());
            return 1;
        }
    };
    if let Err(refusal) = ensure_log_directory(options.log_dir.as_str()) {
        report_refusal(output, &refusal);
        return 1;
    }
    let chosen: GuestChosen = GuestChosen {
        name: options.name.clone(),
        log_dir: options.log_dir.clone(),
    };
    let context: ManagedLockGuestContext<'_> = ManagedLockGuestContext {
        backend: &backend,
        environment,
        package_root,
    };
    let result: Result<(), GuestScriptRefusal> = match options.step.as_str() {
        "create" => run_recipe_step(runner, &context, &chosen, "create"),
        "prepare" => run_recipe_step(runner, &context, &chosen, "prepare"),
        "pool" => run_pool_step(runner, &context, &chosen),
        "run" => run_work_step(runner, &context, &chosen),
        "destroy" => {
            if options.keep_guest {
                let line: String = format!(
                    "{LABEL}: --keep-guest kept '{}' to inspect and destroy",
                    options.name
                );
                output.stdout_line(line.as_str());
                Ok(())
            } else {
                run_recipe_step(runner, &context, &chosen, "destroy")
            }
        }
        "all" => run_all_step(
            runner,
            &context,
            &chosen,
            options.keep_guest,
            output,
        ),
        other => Err(GuestScriptRefusal::guest_driver(format!(
            "unknown step '{other}'; use create, prepare, pool, run, destroy, all"
        ))),
    };
    if let Err(refusal) = result {
        report_refusal(output, &refusal);
        return 1;
    }
    let finished: String = format!(
        "{LABEL}: step '{}' finished; logs in {}",
        options.step, options.log_dir
    );
    output.stdout_line(finished.as_str());
    return 0;
}
