//! What:
//!  A native stand-in executable for the bounded check command tests.
//! Why:
//!  One helper serves as `systemd-run`,
//!  `systemctl`,
//!  `node`,
//!  `pants`,
//!  `git` and the stop-status probe through the name it is invoked under,
//!  with no Node or shell fixture programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stand-in-scope-programs-for-tests.ts and stand-in-node-program-files-for-tests.ts
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the Git stand-in role.
///
/// What:
///     `git` implements the commit-line Git stand-in.
/// Why:
///     commit-line tests avoid a live wrapper service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stand-in git program
/// ```
#[path = "../bounded_check_command_stand_in_git.rs"]
mod bounded_check_command_stand_in_git;
/// Import the task runner and scripted command roles.
///
/// What:
///     `pants` and `command` implement the task runner and scripted command stand-ins.
/// Why:
///     the CLI and scope tests run real child programs through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stand-in pants and node programs
/// ```
#[path = "../bounded_check_command_stand_in_programs.rs"]
mod bounded_check_command_stand_in_programs;
/// Import the scope start stand-in role.
///
/// What:
///     `systemd_run` implements the scope manager start stand-in.
/// Why:
///     the scope runner tests start scopes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stand-in systemd-run program
/// ```
#[path = "../bounded_check_command_stand_in_scope.rs"]
mod bounded_check_command_stand_in_scope;
/// Import the shared stand-in recording helpers.
///
/// What:
///     `write_quietly` writes the scripted stop-status answers.
/// Why:
///     the binary shares one output helper with every stand-in role.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.stdout.write; process.stderr.write
/// ```
#[path = "../bounded_check_command_stand_in_scope_files.rs"]
mod bounded_check_command_stand_in_scope_files;
/// Import the scope stop stand-in role.
///
/// What:
///     `systemctl` implements the scope manager stop stand-in.
/// Why:
///     the scope runner tests end scopes through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stand-in systemctl program
/// ```
#[path = "../bounded_check_command_stand_in_stop.rs"]
mod bounded_check_command_stand_in_stop;
/// Import the program and Git stand-in entry points.
use bounded_check_command_stand_in_git::git;
/// Import the scripted command and task runner roles.
///
/// What:
///     `command` answers a scripted child command and `pants` answers a task runner call,
///     each from its own stand-in program.
/// Why:
///     `main` dispatches on the executable name,
///     so the CLI and scope tests run real child programs through these roles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stand-in node and pants programs
/// ```
use bounded_check_command_stand_in_programs::{
    command,
    pants,
};
/// Import the scope start and stop entry points.
use bounded_check_command_stand_in_scope::systemd_run;
/// Import the shared output helper.
use bounded_check_command_stand_in_scope_files::write_quietly;
/// Import the scope stop stand-in role.
///
/// What:
///     `systemctl` answers one manager stop call and records it,
///     so a scope runner test can see what it asked to stop.
/// Why:
///     `main` calls it when the executable is named `systemctl`,
///     which keeps the stop off this machine's real manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // stand-in systemctl program
/// ```
use bounded_check_command_stand_in_stop::systemctl;
/// Import process exit and path helpers.
///
/// What:
///     `ExitCode` answers the status and `Path` extracts the invoked role name.
/// Why:
///     one binary dispatches on the executable name a test symlinked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exit; path.basename
/// ```
use std::path::Path;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` hands back the chosen role's status as an `ExitCode`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.exitCode = status;
/// ```
use std::process::ExitCode;

/// Dispatch one stand-in invocation on the executable's file name.
///
/// What:
///     reads the invoked path and arguments,
///     chooses the role and forwards its status.
/// Why:
///     one native helper replaces every Node fixture program the capture used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const role = path.basename(process.argv[1]); const args = process.argv.slice(2);
/// ```
fn main() -> ExitCode {
    // What: `words` iterates the process argument vector.
    // Why:  the first word is the invocation path and the rest are arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv;
    // ```
    let mut words = std::env::args();
    // What: `program_path` is the path this helper was invoked under.
    // Why:  symlink names select the stand-in role and spawn its child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = process.argv[1];
    // ```
    let program_path: String = words.next().unwrap_or_default();
    // What: `role` is the file name of the invocation path.
    // Why:  `systemd-run`, `systemctl`, `node`, `pants` and `git` each select a role.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const role = path.basename(program);
    // ```
    let role: String = Path::new(program_path.as_str())
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
    // What: `arguments` holds the words after the invocation path.
    // Why:  each role reads its captured argument array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = process.argv.slice(2);
    // ```
    let arguments: Vec<String> = words.collect();
    // What: `match role.as_str()` chooses one stand-in role.
    // Why:  the test symlinks or copies this binary under each program name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (role) { ... }
    // ```
    return match role.as_str() {
        "systemd-run" => {
            // What: `systemd_run(arguments)` runs the scope start stand-in.
            // Why:  the runner's default and injected scope program names it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // systemdRun(args)
            // ```
            systemd_run(arguments.as_slice())
        }
        "systemctl" => {
            // What: `systemctl(arguments)` runs the scope stop stand-in.
            // Why:  the runner ends scopes by name through it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // systemctl(args)
            // ```
            systemctl(arguments.as_slice())
        }
        "pants" => {
            // What: `pants(arguments)` runs the task runner stand-in.
            // Why:  the CLI checks invoke `pants --no-pantsd export-codegen`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pants(args)
            // ```
            pants(arguments.as_slice())
        }
        "git" => {
            // What: `git(arguments)` runs the commit-line Git stand-in.
            // Why:  commit-line tests avoid a live wrapper service.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // git(args)
            // ```
            git(arguments.as_slice())
        }
        "node" | "bounded_check_command_stand_in" => {
            // What: `command(arguments, program_path)` runs one scripted scope command.
            // Why:  a symlink named `node` makes leftover labels match `node -e`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // command(args)
            // ```
            command(arguments.as_slice(), program_path.as_str())
        }
        "systemctl-status5" => {
            // What: writes the unknown-unit answer and exits five.
            // Why:  endCappedScope treats status five as already over.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('Unit gpc-check.scope not loaded.\n'); process.exit(5);
            // ```
            write_quietly(std::io::stderr(), b"Unit gpc-check.scope not loaded.\n");
            ExitCode::from(5)
        }
        "systemctl-status1" => {
            // What: writes both streams and exits one.
            // Why:  endCappedScope keeps the combined trimmed detail.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write('out line\n'); process.stderr.write('err line\n'); process.exit(1);
            // ```
            write_quietly(std::io::stdout(), b"out line\n");
            write_quietly(std::io::stderr(), b"err line\n");
            ExitCode::from(1)
        }
        "systemctl-trim" => {
            // What: writes whitespace on both streams and exits zero.
            // Why:  endCappedScope trims the detail to empty.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stdout.write('  \n'); process.stderr.write('  \n'); process.exit(0);
            // ```
            write_quietly(std::io::stdout(), b"  \n");
            write_quietly(std::io::stderr(), b"  \n");
            ExitCode::SUCCESS
        }
        _other => {
            // What: writes an unknown-role refusal and exits ninety.
            // Why:  a mistyped role in a test is named instead of silently succeeding.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write('unknown stand-in role\n'); process.exit(90);
            // ```
            write_quietly(std::io::stderr(), b"unknown stand-in role\n");
            ExitCode::from(90)
        }
    };
}
