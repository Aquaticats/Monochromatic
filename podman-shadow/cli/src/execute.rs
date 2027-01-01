//! What:
//! The start that replaces this shadow with the real podman:
//! the kernel's `exec` call with the tool's own name as `argv[0]`,
//! this process's standard streams and namespaces,
//! and the guard value for any shadow the candidate may lead to.
//! Why:
//! The terminal recorder waits for a program in front that replaces itself,
//! and the real podman must start in this process's namespaces so the first start of a session
//! does not leave a pause process in a namespace of the shadow's own.
//! After `exec`,
//! podman's exit status and signals are podman's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function replaceProcess(program: string, args: Buffer[], guard: string): number
//! ```

/// Import the owned operating-system text type,
/// which carries arguments and paths that need not be UTF-8.
use std::ffi::OsString;
/// Import the executable-path method of `CommandExt`,
/// which is the one call that replaces this process.
use std::os::unix::process::CommandExt;
/// Import the borrowed path type.
use std::path::Path;
/// Import the builder that assembles the program,
/// arguments and environment.
use std::process::Command;

/// Import the fixed names,
/// the runtime variable and the refused-start status.
use crate::constants::{
    EXEC_FAILED_EXIT_CODE,
    RUNTIME_DIR_VARIABLE,
    SHADOWED_NAME,
};
/// Import the guard variable one shadow leaves for the next instance.
use crate::guard::GUARD_VARIABLE;

/// What:
/// `pub fn replace_process(program: &Path, arguments: &[OsString], guard_value: &str, without_runtime_dir: bool) -> i32`
/// asks the kernel to replace this process with `program`,
/// giving it the arguments,
/// the guard value and the name `podman` as `argv[0]`.
/// Why:
/// On success this never returns;
/// the returned status is only the error case,
/// where the program could not be started and the caller reports it.
/// `without_runtime_dir` removes `XDG_RUNTIME_DIR` for help and version calls whose C shortcut would otherwise open
/// and delete an out-of-reach pause note.
pub fn replace_process(
    program: &Path,
    arguments: &[OsString],
    guard_value: &str,
    without_runtime_dir: bool,
) -> i32 {
    let mut command: Command = Command::new(program);
    // What: `.arg0(OsString::from(SHADOWED_NAME))` sets the program name the started program sees as its first argument.
    // Why: podman's own messages name the program with its `argv[0]`, and the caller typed `podman`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(program, args, { argv0: 'podman', env: { ...process.env, PODMAN_SHADOW_GUARD: guard } });
    // ```
    command.arg0(OsString::from(SHADOWED_NAME));
    command.args(arguments);
    command.env(GUARD_VARIABLE, guard_value);
    if without_runtime_dir {
        // What: `env_remove` takes this one variable out of the environment the real program starts with.
        // Why: Podman's C constructor opens `pause.pid` only when `XDG_RUNTIME_DIR` is set and not empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // delete env.XDG_RUNTIME_DIR;
        // ```
        command.env_remove(RUNTIME_DIR_VARIABLE);
    }
    // What: `.exec()` replaces this process with the program and returns the system's error only when the start failed.
    // Why: no wrapper process stays resident to wait, and signals reach podman directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node has no exec that replaces the process; this is the POSIX execvp call.
    // ```
    let error: std::io::Error = command.exec();
    eprintln!(
        "{SHADOWED_NAME}-shadow: could not start {}: {error}",
        program.display()
    );
    return EXEC_FAILED_EXIT_CODE;
}
