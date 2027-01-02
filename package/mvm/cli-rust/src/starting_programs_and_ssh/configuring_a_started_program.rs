//! What:
//!     Gives a program mvm starts the environment and working folder of who asked,
//!     and splits a variable of who asked into path folders.
//! Why:
//!     Every program starts with its caller's facts rather than the server process's.

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and working folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     A started program receives the caller's environment and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Give one command the environment and working folder of who asked.
/// What:
///     `configure_command_for` clears the inherited environment,
///     copies who asked's entries and sets who asked's working folder.
///     Its sibling is `run_program_for`,
/// which builds a command and calls this helper.
/// Why:
///     Every program mvm starts,
/// including the kept SSH opener and relay,
/// runs with its caller's environment and folder rather than the server's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configureCommandFor(who, command) { command.env = who.environment; command.cwd = who.workingFolder; }
/// ```
pub(crate) fn configure_command_for(
    who: &WhoAsked,
    command: &mut std::process::Command,
) {
    // What: this command's own environment rather than this process's.
    // Why:  a server starts each command's program with that caller's environment.
    command.env_clear();
    command.envs(who.environment_entries().iter());
    // What: this command's working folder when one is known.
    // Why:  relative paths passed to the program resolve against the caller's folder.
    if let Some(folder) = who.working_folder() {
        command.current_dir(folder);
    }
}

/// Split one PATH-like variable of who asked into folders.
/// What:
///     `path_folders_for` reads the variable from who asked and splits it the way the platform separates folders.
///     Its sibling is `command_from_variable_for`,
/// which reads one program command from the same environment.
/// Why:
///     A tool lookup reads the caller's `PATH` instead of the server's,
/// and the platform splitter belongs in one shared file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathFoldersFor(who, variable) { return (who.environment.get(variable) ?? '').split(pathDelimiter).filter(Boolean); }
/// ```
pub(crate) fn path_folders_for(
    who: &WhoAsked,
    variable: &str,
) -> Vec<std::path::PathBuf> {
    let Some(value) = who.environment_variable(variable) else {
        return Vec::new();
    };
    return std::env::split_paths(value).collect();
}
