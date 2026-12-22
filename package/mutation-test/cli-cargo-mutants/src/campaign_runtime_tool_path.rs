//! What:
//!  The installed cargo-mutants executable path used by a campaign pass.
//! Why:
//!  Production reads the process environment while tests supply the same values explicitly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { installedToolPath } from './campaign-container.ts';
//! ```

/// Import the shared Node-compatible path join.
use crate::campaign_record_path::join_path;
/// Import the runtime tool path source.
use crate::campaign_runtime_environment::InstalledToolPathSource;

/// What:
///  `CARGO_HOME_VARIABLE` names the environment variable overriding the Cargo home directory.
/// Why:
///  The TypeScript reads `process.env.CARGO_HOME` before falling back to `~/.cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CARGO_HOME
/// ```
const CARGO_HOME_VARIABLE: &str = "CARGO_HOME";

/// What:
///  `HOME_VARIABLE` names the environment variable that locates the home directory.
/// Why:
///  The TypeScript fallback joins the home directory with `.cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// os.homedir()
/// ```
const HOME_VARIABLE: &str = "HOME";

/// What:
///  `CARGO_DIRECTORY_NAME` is the fallback Cargo directory below the home directory.
/// Why:
///  An unset `CARGO_HOME` uses `<home>/.cargo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '.cargo'
/// ```
const CARGO_DIRECTORY_NAME: &str = ".cargo";

/// What:
///  `BIN_DIRECTORY_NAME` is the directory holding the installed tool.
/// Why:
///  The tool path is `<cargoHome>/bin/cargo-mutants`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'bin'
/// ```
const BIN_DIRECTORY_NAME: &str = "bin";

/// What:
///  `TOOL_FILE_NAME` is the installed cargo-mutants executable name.
/// Why:
///  The containerfile copies this executable as `cargo-mutants`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'cargo-mutants'
/// ```
const TOOL_FILE_NAME: &str = "cargo-mutants";

/// What:
///  `installed_tool_path_from(cargo_home, home)` builds the path from explicit environment values.
/// Why:
///  The fixture corpus pins set,
///  absent and empty `CARGO_HOME` without touching process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(process.env.CARGO_HOME ?? join(homedir(), '.cargo'), 'bin', 'cargo-mutants')
/// ```
pub fn installed_tool_path_from(
    cargo_home: Option<&str>,
    home: &str,
) -> String {
    // What: Choose the Cargo home directory or the home directory's `.cargo`.
    // Why:  An empty environment value stays an empty path segment as in TypeScript.
    let cargo_directory: String = match cargo_home {
        Some(value) => String::from(value),
        None => join_path(home, CARGO_DIRECTORY_NAME),
    };
    // What: Join the bin directory and executable name.
    // Why:  The captured path ends with `bin/cargo-mutants`.
    let bin_directory: String = join_path(cargo_directory.as_str(), BIN_DIRECTORY_NAME);
    return join_path(bin_directory.as_str(), TOOL_FILE_NAME);
}

/// What:
/// What:
///  `lossy_text` converts one environment value to owned text.
/// Why:
///  The named helper replaces an inline closure that only converts the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value)
/// ```
fn lossy_text(value: std::ffi::OsString) -> String {
    // What: Convert the OS string with replacement for invalid UTF-8.
    // Why:  Node environment values are read as strings.
    return value.to_string_lossy().into_owned();
}

/// What:
///  `installed_tool_path()` reads the current process environment and returns the tool path.
/// Why:
///  Production campaign passes use `$CARGO_HOME/bin/cargo-mutants` with the home fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// installedToolPath()
/// ```
pub fn installed_tool_path() -> String {
    // What: Read the raw `CARGO_HOME` value when present.
    // Why:  An empty value is still present and must be used as empty.
    let cargo_home: Option<String> = std::env::var_os(CARGO_HOME_VARIABLE).map(lossy_text);
    // What: Read the home directory from the process environment.
    // Why:  The fallback joins `.cargo` below it.
    let home: String = std::env::var_os(HOME_VARIABLE)
        .map(lossy_text)
        .unwrap_or_default();
    // What: Delegate to the explicit helper.
    // Why:  Tests and production share one path rule.
    return installed_tool_path_from(cargo_home.as_deref(), home.as_str());
}

/// What:
///  `resolve_installed_tool_path(source)` resolves one runtime tool path choice.
/// Why:
///  The container pass accepts either a fixed test path or the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tool = installedToolPath();
/// ```
pub(crate) fn resolve_installed_tool_path(source: &InstalledToolPathSource) -> String {
    // What: Match the fixed override or the process environment source.
    // Why:  Tests point at their disposable fake executable.
    return match source {
        InstalledToolPathSource::Process => installed_tool_path(),
        InstalledToolPathSource::Fixed {
            path,
        } => path.clone(),
    };
}
