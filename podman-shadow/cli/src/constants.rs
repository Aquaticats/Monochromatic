//! What:
//! The fixed values of the podman shadow:
//! the names it answers to,
//! the files and variables its six quirks read,
//! and the exit codes it uses itself.
//! Why:
//! One place names each value,
//! so the code and the tests read the same constant instead of repeating a literal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const SHADOWED_NAME = 'podman';
//! ```

/// The tool name this program answers to in shadow mode.
pub const SHADOWED_NAME: &str = "podman";

/// The name this program carries as its own command-line tool.
pub const OWN_NAME: &str = "podman-shadow";

/// The variable a shell with stand-ins of `secret-store` sets.
pub const SECRET_SHELL_VARIABLE: &str = "SECRET_SHELL";

/// What:
/// `BUILD_STEP_RUNTIME_PATH: &str` is the file the stand-in installation puts where this shadow finds it.
/// Why:
/// A build must be told to start each step with this program only when the installation actually put it there.
pub const BUILD_STEP_RUNTIME_PATH: &str = "/usr/local/lib/secret-store/crun-for-a-step-of-a-build";

/// The global option that names the OCI runtime a build starts its steps with.
pub const RUNTIME_OPTION: &str = "--runtime";

/// The option a container command takes to stop Podman copying host proxy variables.
pub const HTTP_PROXY_FALSE_OPTION: &str = "--http-proxy=false";

/// What:
/// `PROXY_VARIABLES: [&str; 6]` names the proxy address variables Podman copies into containers.
/// Why:
/// Only these carry an address;
/// `NO_PROXY` and `no_proxy` carry a site list,
/// not a proxy address.
pub const PROXY_VARIABLES: [&str; 6] = [
    "http_proxy",
    "https_proxy",
    "ftp_proxy",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "FTP_PROXY",
];

/// What:
/// `AGENT_VARIABLES: [&str; 5]` names the variables that say an agent started this program.
/// Why:
/// They are the ones `.cache/path.bash` of this repository tests for,
/// so an agent is known the same way in every program of a run.
pub const AGENT_VARIABLES: [&str; 5] = [
    "CLAUDECODE",
    "CLAUDE_CODE_ENTRYPOINT",
    "MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING",
    "PI_CODING_AGENT",
    "CODEX_THREAD_ID",
];

/// What:
/// `EXEC_FAILED_EXIT_CODE: i32 = 126` is the shell's status for a program found but not started.
/// Why:
/// `i32` is what `std::process::exit` takes,
/// and the shadow uses this when its start of podman fails.
pub const EXEC_FAILED_EXIT_CODE: i32 = 126;

/// The shell's status for a program not found on `PATH`.
pub const NOT_FOUND_EXIT_CODE: i32 = 127;

/// What:
/// `FOLDERS_OF_THE_SYSTEM: &str` is where the real podman is looked for when no folder on `PATH` holds it.
/// Why:
/// A program may start this shadow by its whole path,
/// with no `PATH` at all as Pants does to ask for the version,
/// or with a `PATH` that names only the shadow's own folder as the driver of an agent does.
/// The installed podman answers both,
/// because it needs no search to find itself.
pub const FOLDERS_OF_THE_SYSTEM: &str = "/usr/local/bin:/usr/bin:/bin";

/// What:
/// `PODMAN_GENERIC_ERROR_EXIT_CODE: i32 = 125` is the status Podman itself answers when it cannot make a pause
/// process,
/// such as a call from a user namespace of its own.
/// Why:
/// The shadow uses Podman's own status when it refuses a call that would make Podman delete the account's pause
/// note (`libpod/define/exec_codes.go` of Podman 6.2.1,
/// `ExecErrorCodeGeneric = 125`).
pub const PODMAN_GENERIC_ERROR_EXIT_CODE: i32 = 125;

/// What:
/// `REFUSED_EXIT_CODE: i32 = 78` is sysexits' `EX_CONFIG`,
/// which no podman status uses.
/// Why:
/// The driver's own podman guard ends with the same number,
/// so a refusal of this shadow cannot be mistaken for podman's own answer.
pub const REFUSED_EXIT_CODE: i32 = 78;

/// A child killed by signal `n` ends as `128 + n` in a shell.
pub const SIGNAL_EXIT_CODE_OFFSET: i32 = 128;

/// The per-user runtime directory variable Podman and this shadow read.
pub const RUNTIME_DIR_VARIABLE: &str = "XDG_RUNTIME_DIR";

/// The file in Podman's rootless state folder that names its pause process.
pub const PAUSE_PID_FILE: &str = "pause.pid";

/// The file in Podman's rootless state folder that holds namespace handles on newer kernels.
pub const NAMESPACE_HANDLES_FILE: &str = "ns_handles";

/// The folder under the runtime directory where Podman keeps per-container run folders.
pub const CONTAINERS_RUN_FOLDER: &str = "containers";

/// The folder under the containers run folder that holds Podman container userdata.
pub const OVERLAY_CONTAINERS_FOLDER: &str = "overlay-containers";

/// The userdata file that holds a running container's conmon process number.
pub const CONMON_PID_FILE: &str = "conmon.pid";

/// The program name a conmon process has in `/proc/<pid>/comm`.
pub const CONMON_PROGRAM_NAME: &str = "conmon";

/// The argument conmon receives that names its pid file.
pub const CONMON_PIDFILE_ARGUMENT: &str = "--conmon-pidfile";
