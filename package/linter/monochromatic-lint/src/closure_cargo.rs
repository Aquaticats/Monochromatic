//! What:
//!  The `cargo` processes of the closure check:
//!  the tool probe (which also reads the `cargo-dylint` version),
//!  the offline dependency probe and the Dylint run.
//! Why:
//!  Every process the check starts is built here from fixed arguments,
//!  so the only inputs from outside are the paths of the package and the library
//!  and the `cargo` program that the machine owner selects through an environment variable.
//!  Nothing here fetches:
//!  the dependency probe runs offline and a cold cache skips the package,
//!  and no process is allowed to install a toolchain a directory's file names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function cargoProgram(): Path;
//! function dylintProbe(cargo: Path): string; // the version line; throws ProbeFailure
//! function dependenciesMissing(cargo: Path, manifest: Path): string | undefined;
//! function runDylint(cargo: Path, library: Path, manifest: Path, setup: PackageSetup): Output; // throws string
//! ```

/// Import the package setup that adds variables and arguments to the run.
use crate::closure_probe::PackageSetup;
/// Import native paths and process types.
use std::{
    ffi::OsString,
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Stdio,
    },
};

/// What:
///  The environment variable that replaces the `cargo` program.
/// Why:
///  The tests of the check point it at a stub,
///  and a machine owner may point it at a specific toolchain's `cargo`;
///  the setting is the machine's own and never comes from repository JSONC.
///  While it is set,
/// the check does not look for the compiler's `rustc-dev` component,
///  because the replacement stands for the whole toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CARGO_VARIABLE = 'MONOCHROMATIC_LINT_CARGO';
/// ```
pub const CARGO_VARIABLE: &str = "MONOCHROMATIC_LINT_CARGO";

/// What:
///  The compiler flags that make Dylint report the check's own findings.
/// Why:
///  Both lints are requested at warning level whatever the environment holds,
///  and the linter maps each finding to the configured severity of its file.
///  Reporting an expectation that suppressed nothing keeps stale `expect` attributes visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DYLINT_FLAGS = '-W avoidable_closure -W unfulfilled_lint_expectations';
/// ```
pub const DYLINT_FLAGS: &str = "-W avoidable_closure -W unfulfilled_lint_expectations";

/// What:
///  The variable that keeps `rustup` from installing the toolchain a directory's file names.
/// Why:
///  `rustup` 1.28.1 and later install a missing active toolchain before answering,
///  for `show` and for every program a proxy starts (`CHANGELOG.md`,
///  1.28.1),
///  so every process this check starts carries `0` in this variable:
///  a toolchain the machine lacks is then a state the linter reports,
///  never a download it starts.
///  rustup 1.28.0 and older ignore the variable because they never install from `show`
///  (`src/cli/rustup_mode.rs`,
/// `show_active_toolchain`,
///  whose 1.28.0 body reads the selection alone),
///  and rustup's default branch installs for no `show` at all.
///  The other spelling of the same choice,
///  `rustup set auto-install disable`,
///  writes the machine owner's settings file,
///  which this linter never does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUSTUP_INSTALLS_NOTHING = 'RUSTUP_AUTO_INSTALL';
/// ```
pub const RUSTUP_INSTALLS_NOTHING: &str = "RUSTUP_AUTO_INSTALL";

/// What:
///  The result of one finished `cargo dylint` run.
/// Why:
///  The caller reads the machine-readable records from standard output
///  and quotes standard error when the run failed without any record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DylintRun = { success: boolean; status: string; stdout: Uint8Array; stderr: string };
/// ```
#[derive(Debug)]
pub struct DylintRun {
    /// Whether the process exited with status zero.
    pub success: bool,
    /// The exit status as a number,
    ///  for the failure message,
    ///  or the status's own description when a signal ended the process.
    pub status: String,
    /// Standard output:
    ///  cargo's JSON records.
    pub stdout: Vec<u8>,
    /// Standard error:
    ///  build progress and tool messages.
    pub stderr: String,
}

/// What:
///  The `cargo` program to run.
/// Why:
///  The default is the `cargo` found on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoProgram(): Path { return process.env.MONOCHROMATIC_LINT_CARGO ?? 'cargo'; }
/// ```
pub fn cargo_program() -> PathBuf {
    return match std::env::var_os(CARGO_VARIABLE) {
        Some(program) => PathBuf::from(program),
        None => PathBuf::from("cargo"),
    };
}

/// What:
///  The exit status that shells and launchers report for a program that exists but cannot be started.
/// Why:
///  Cargo itself never exits with it,
///  so a `cargo` that answers 126 or 127 is a broken link or launcher
///  (its real program was deleted or is not executable),
///  not a machine that merely lacks `cargo-dylint`,
///  whose `cargo` answers 101 for the unknown subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNSTARTABLE_PROGRAM_STATUSES = [126, 127];
/// ```
const UNSTARTABLE_PROGRAM_STATUSES: [i32; 2] = [126, 127];

/// What:
///  Whether a process status is one of the statuses of a program that exists and cannot be started.
/// Why:
///  A named predicate keeps the status filter a reusable function path instead of a capture-free closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isUnstartableStatus(code: number): boolean;
/// ```
fn is_unstartable_status(code: i32) -> bool {
    return UNSTARTABLE_PROGRAM_STATUSES.contains(&code);
}

/// What cargo prints when asked for a subcommand it does not have,
///  the only answer that means cargo-dylint is not installed.
const NO_SUCH_COMMAND: &str = "no such command";

/// What:
///  Why the `cargo dylint --version` probe did not pass.
/// Why:
///  A machine without the tool is a documented skip with one note,
///  and the only evidence of that is cargo saying there is no such subcommand.
///  Any other failure is a `cargo` that was found and is broken or older than the lock
///  (a launcher that cannot start its program,
/// an installed tool that lags the lock),
///  so it fails the run with what `cargo` printed and the install command:
///  skipping the rule with exit status zero would hide that nothing was checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProbeFailure = { kind: 'absent'; reason: string } | { kind: 'broken'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProbeFailure {
    /// `cargo` is not on the machine or `cargo-dylint` is not installed:
    /// skip the packages with this reason.
    Absent(
        /// Why the packages are skipped.
        String,
    ),
    /// `cargo` started and exited 126 or 127:
    /// fail the run with this explanation.
    Broken(
        /// What went wrong and what to do about it.
        String,
    ),
}

/// The methods of `ProbeFailure`.
impl ProbeFailure {
    /// The sentence that explains the failure.
    pub fn reason(&self) -> &str {
        return match self {
            ProbeFailure::Absent(reason) | ProbeFailure::Broken(reason) => reason.as_str(),
        };
    }
}

/// What:
///  Check that `cargo dylint` runs on this machine and return what `--version` printed.
/// Why:
///  A machine without `cargo-dylint` skips every package with one note instead of failing them one by one,
///  and the printed line carries the version that the pinned driver crate needs,
///  so one process answers both questions.
///  A `cargo` that exits 126 or 127 fails instead,
///  quoting its own standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dylintProbe(cargo: Path): string; // the version line; throws ProbeFailure
/// ```
pub fn dylint_probe(cargo: &Path) -> Result<String, ProbeFailure> {
    let output = match Command::new(cargo)
        .args(["dylint", "--version"])
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .stdin(Stdio::null())
        .output()
    {
        Ok(done) => done,
        Err(error) => {
            return Err(ProbeFailure::Absent(format!(
                "cargo does not run ({error}); install the Rust toolchain, cargo-dylint and dylint-link with mise install"
            )));
        }
    };
    if !output.status.success() {
        let standard_error: String = String::from_utf8_lossy(&output.stderr).into_owned();
        // Only cargo's own words for an unknown subcommand mean that cargo-dylint is not installed,
        //  the machine the owner's decision skips with a message.
        if standard_error.contains(NO_SUCH_COMMAND) && standard_error.contains("dylint") {
            return Err(ProbeFailure::Absent(format!(
                "`cargo dylint --version` failed ({}) because cargo-dylint is not installed; install cargo-dylint and dylint-link with `mise run toolchain:install`",
                output.status
            )));
        }
        let unstartable: bool = output.status.code().is_some_and(is_unstartable_status);
        let diagnosis: String = if unstartable {
            format!(
                "`{} dylint --version` exited with {}, the status of a program that exists and cannot be started, so this is a broken `cargo` link or launcher and not a missing cargo-dylint.",
                cargo.display(),
                output.status.code().unwrap_or_default()
            )
        } else {
            format!(
                "`{} dylint --version` failed ({}) without saying that cargo-dylint is missing, so this is a `cargo` that is broken or older than the lock and not a machine without cargo-dylint.",
                cargo.display(),
                output.status
            )
        };
        return Err(ProbeFailure::Broken(format!(
            "{diagnosis} Its standard error was:\n{}\nInstalled tools that lag toolchain.lock.json cause this; run `mise run toolchain:install` in this checkout.",
            standard_error.trim_end()
        )));
    }
    return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
}

/// What:
///  Explain a missing `rustc-dev` component in the compiler installed at a sysroot.
/// Why:
///  A Dylint library links the compiler's own crates,
/// which the component installs as `librustc_middle-*` files
///  in each target's library directory;
///  without them the library cannot build,
///  which is a gap of the machine and not a failure of any package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustcDevMissingIn(sysroot: Path): string | undefined;
/// ```
pub fn rustc_dev_missing_in(sysroot: &Path) -> Option<String> {
    let rustlib: PathBuf = sysroot.join("lib").join("rustlib");
    let Ok(targets) = std::fs::read_dir(&rustlib) else {
        return Some(format!(
            "the compiler's library directory {} cannot be read",
            rustlib.display()
        ));
    };
    for target in targets.flatten() {
        let Ok(libraries) = std::fs::read_dir(target.path().join("lib")) else {
            continue;
        };
        for library in libraries.flatten() {
            if library
                .file_name()
                .to_string_lossy()
                .starts_with("librustc_middle-")
            {
                return None;
            }
        }
    }
    return Some(String::from(
        "the active compiler lacks the rustc-dev component; add it with `rustup component add rustc-dev` or mise install",
    ));
}

/// What:
///  Explain a missing `rustc-dev` component in the active compiler,
///  unless a replacement `cargo` is in use.
/// Why:
///  The active compiler is the one `rustc --print sysroot` names.
///  A replacement `cargo` (anything but the bare program name) stands for the whole toolchain,
/// so it is not inspected;
///  the decision follows the program the step was given,
///  not the process environment,
///  so a test that passes a stub is independent of the machine's compiler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustcDevMissing(cargo: Path): string | undefined;
/// ```
pub fn rustc_dev_missing(cargo: &Path) -> Option<String> {
    if cargo != Path::new("cargo") {
        return None;
    }
    let output = match Command::new("rustc")
        .args(["--print", "sysroot"])
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .stdin(Stdio::null())
        .output()
    {
        Ok(done) => done,
        Err(error) => return Some(format!("rustc does not run ({error})")),
    };
    let sysroot: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
    return rustc_dev_missing_in(Path::new(&sysroot));
}

/// What:
///  Check that the package's dependencies,
/// for every platform in its lockfile,
/// are already in the cargo cache.
/// Why:
///  Dylint resolves the dependencies of every platform,
/// and this program never fetches.
///  A cold cache therefore skips the package with the command that fills it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependenciesMissing(cargo: Path, manifest: Path): string | undefined;
/// ```
pub fn dependencies_missing(
    cargo: &Path,
    manifest: &Path,
) -> Option<String> {
    let output = match Command::new(cargo)
        .args([
            "metadata",
            "--offline",
            "--locked",
            "--format-version",
            "1",
            "--manifest-path",
        ])
        .arg(manifest)
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
    {
        Ok(done) => done,
        Err(error) => return Some(format!("cargo does not run ({error})")),
    };
    if output.status.success() {
        return None;
    }
    let directory: String = manifest.parent().map_or_else(String::new, directory_text);
    return Some(format!(
        "its dependencies are not all in the cargo cache or its lockfile is stale (`cargo metadata --offline --locked` failed); run `cargo fetch --locked` in {directory}, which this linter does not do. First line of cargo's message: {}",
        String::from_utf8_lossy(&output.stderr)
            .lines()
            .next()
            .unwrap_or("none")
    ));
}

/// What:
///  Render a directory path as text for a message.
/// Why:
///  A named function is the mapping that `Option::map_or_else` takes without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directoryText(directory: Path): string;
/// ```
fn directory_text(directory: &Path) -> String {
    return directory.to_string_lossy().into_owned();
}

/// What:
///  Run `cargo dylint` for one package with the library at a path.
/// Why:
///  `--path` makes Dylint build the library with the active toolchain and load it,
///  and the arguments after `--` go to `cargo check`:
///  `--locked` refuses a lockfile change and the JSON message format gives positions in bytes.
///  The default targets (library and binaries) are checked,
///  so tests,
/// examples and benchmarks are not.
///  The run is offline;
///  `DYLINT_RUSTFLAGS` is set here and replaces any inherited value,
///  and every other variable is inherited,
///  so the caller's toolchain and build-directory settings reach the child cargo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runDylint(cargo: Path, library: Path, manifest: Path, setup: PackageSetup): DylintRun; // throws string
/// ```
pub fn run_dylint(
    cargo: &Path,
    library: &Path,
    manifest: &Path,
    setup: &PackageSetup,
) -> Result<DylintRun, String> {
    let mut command: Command = Command::new(cargo);
    command
        .arg("dylint")
        .arg("--path")
        .arg(library)
        .arg("--manifest-path")
        .arg(manifest)
        .args(["--", "--locked", "--message-format", "json"])
        .args(setup.arguments.as_slice())
        .env("CARGO_NET_OFFLINE", "true")
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .env("DYLINT_RUSTFLAGS", DYLINT_FLAGS)
        .stdin(Stdio::null());
    for (name, value) in &setup.environment {
        command.env(OsString::from(name), OsString::from(value));
    }
    let output = match command.output() {
        Ok(done) => done,
        Err(error) => return Err(format!("cargo dylint does not start: {error}")),
    };
    // What: the exit status as the number a shell reports, or the status's own description when a signal ended it.
    // Why: the messages that quote it read `exited with 101`, not `exited with exit status: 101`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = String(output.status ?? output.statusText);
    // ```
    let status: String = match output.status.code() {
        Some(code) => code.to_string(),
        None => output.status.to_string(),
    };
    return Ok(DylintRun {
        success: output.status.success(),
        status,
        stdout: output.stdout,
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    });
}

/// Process construction controls stay outside release artifacts.
#[cfg(test)]
#[path = "closure_cargo_tests.rs"]
mod tests;
