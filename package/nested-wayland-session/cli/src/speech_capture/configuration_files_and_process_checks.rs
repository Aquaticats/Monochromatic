//! Configuration files and process checks for the private `speech-dispatcher`.
//!
//! Builds `speechd.conf`,
//!  quotes its DotConf values,
//!  writes the private files,
//!  and checks whether a helper process is still alive.

/// Imports owned paths for the private speech directory and its files.
use std::path::Path;

/// Imports shared error context and the result channel.
use anyhow::{
    Context,
    Result,
};

/// Quotes a path for a DotConf configuration value.
///
/// What:
///      `fn dotconf_quoted(text: &str) -> String`.
///  Wraps `text` in double quotes with backslashes and quotes escaped.
/// Why:
///       Configuration paths are separate from the configuration's syntax,
///  so an unusual runtime path must not split the line or start a new option.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dotconfQuoted(text: string): string {
///   return '"' + text.replaceAll('\\\\', '\\\\\\\\').replaceAll('"', '\\\\"') + '"';
/// }
/// ```
fn dotconf_quoted(text: &str) -> String {
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    return format!("\"{escaped}\"");
}

/// Builds the private `speechd.conf` text.
///
/// What:
///      `fn speech_dispatcher_configuration(...) -> String`.
///  Names only the recording module,
///  the private socket,
///  the private log directory,
///  and no other module or include.
/// Why:
///       The server must never read the host's configuration,
///  start a host module,
///  or sound an audio device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function speechdConfig(paths): string { return `...`; }
/// ```
pub(super) fn speech_dispatcher_configuration(
    socket_path: &Path,
    module_program: &Path,
    module_configuration: &Path,
    log_directory: &Path,
) -> String {
    return format!(
        "CommunicationMethod {communication}\n\
         SocketPath {socket}\n\
         DefaultModule {module_name}\n\
         AddModule {module_name} {module_program} {module_config}\n\
         LogDir {log_dir}\n\
         LogLevel 1\n\
         Timeout 0\n\
         DisableAutoSpawn\n",
        communication = dotconf_quoted("unix_socket"),
        socket = dotconf_quoted(&socket_path.display().to_string()),
        module_name = dotconf_quoted("recorder"),
        module_program = dotconf_quoted(&module_program.display().to_string()),
        module_config = dotconf_quoted(&module_configuration.display().to_string()),
        log_dir = dotconf_quoted(&log_directory.display().to_string()),
    );
}

/// Writes one text file with context naming its path.
///
/// What:
///      `fn write_text_file(path: &Path, text: &str) -> Result<()>`.
/// Why:
///       Configuration and log files share the same failure message shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTextFile(path: string, text: string): void { writeFileSync(path, text); }
/// ```
pub(super) fn write_text_file(
    path: &Path,
    text: &str,
) -> Result<()> {
    return std::fs::write(path, text)
        .with_context(|| format!("writing private speech file {}", path.display()));
}

/// Answers whether a process number names a live,
///  non-zombie process.
///
/// What:
///      `fn process_is_running(pid: u32) -> bool`.
/// Why:
///       A module that exited is an error that names it,
///  even if its parent has not reaped the zombie yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processIsRunning(pid: number): boolean {
///   const stat = readFileSync(`/proc/${pid}/stat`, 'utf8'); // catch -> false
///   return !/ Z /.test(stat); // state is the first field after the closing ') '
/// }
/// ```
pub(super) fn process_is_running(pid: u32) -> bool {
    let path = format!("/proc/{pid}/stat");
    let Ok(content) = std::fs::read_to_string(path) else {
        return false;
    };
    let Some((_name, rest)) = content.rsplit_once(") ") else {
        return false;
    };
    let state = rest.chars().next();
    return !matches!(state, Some('Z') | Some('X'));
}
