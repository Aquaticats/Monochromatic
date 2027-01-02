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
//!  Where each part lives:
//!  `closure_cargo_dependencies` holds the offline dependency probe,
//!  re-exported here so a caller asks this module for every cargo answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function cargoProgram(): Path;
//! function dylintProbe(cargo: Path): string; // the version line; throws ProbeFailure
//! function dependenciesMissing(cargo: Path, manifest: Path): string | undefined;
//! function runDylint(cargo: Path, library: Path, manifest: Path, setup: PackageSetup, search: OsStr): Output; // throws string
//! ```

/// Import the offline dependency probe,
///  whose own file holds what a cold cache says,
///  the command that fills it,
///  and the variable that keeps rustup from installing a toolchain.
pub use crate::closure::closure_cargo_dependencies::{
    Dependencies,
    RUSTUP_INSTALLS_NOTHING,
    dependencies_missing,
};
/// Import the reading of a whole cargo answer that is neither a cold cache nor an unreadable one.
use crate::closure::closure_offline_answer::whole_answer;
/// Import the package setup that adds variables and arguments to the run.
use crate::closure::closure_probe::PackageSetup;
/// Import the shared folder hold and the rustup proxy PATH helper,
///  which the library build and the check share.
pub(crate) use crate::closure::closure_shared::path_with_rustup_proxy_first;
/// Import the shared target folder and built library a prepared run holds.
use crate::closure::closure_shared_library::SharedRun;
/// Import native paths and process types.
use std::{
    ffi::{
        OsStr,
        OsString,
    },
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
                "cargo does not run ({error}); install the Rust toolchain, cargo-dylint and dylint-link with `pants --no-pantsd run //:chromapm.install`"
            )));
        }
    };
    if !output.status.success() {
        let standard_error: String = String::from_utf8_lossy(&output.stderr).into_owned();
        // Only cargo's own words for an unknown subcommand mean that cargo-dylint is not installed,
        //  the machine the owner's decision skips with a message.
        if standard_error.contains(NO_SUCH_COMMAND) && standard_error.contains("dylint") {
            return Err(ProbeFailure::Absent(format!(
                "`cargo dylint --version` failed ({}) because cargo-dylint is not installed; install cargo-dylint and dylint-link with `pants --no-pantsd run //:chromapm.install`",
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
            "{diagnosis} Its standard error was:\n{}\nInstalled tools that lag chromapm.lock.json cause this; run `pants --no-pantsd run //:chromapm.install` in this checkout.",
            standard_error.trim_end()
        )));
    }
    return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
}

/// What:
///  Explain a missing `rustc-dev` component in the compiler installed at a sysroot.
/// Why:
///  A Dylint library links the compiler's own crates,
/// which the component installs as `librustc_middle-*` files in each target's library directory;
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
        "the active compiler lacks the rustc-dev component; add it with `rustup component add rustc-dev` or run `pants --no-pantsd run //:chromapm.install`",
    ));
}

/// What:
///  What the check of the active compiler found.
/// Why:
///  Three answers want three outcomes:
///  a compiler with the component is ready,
///  a compiler that is absent or lacks the component is a missing prerequisite the machine's install task fills,
///  and a compiler the check could not read is a check that could not be made.
///  Only the first two are a skip;
///  the third keeps its package in the run and fails if nothing then checked it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CompilerCheck =
///   | { kind: 'ready' }
///   | { kind: 'missing'; reason: string }
///   | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub enum CompilerCheck {
    /// The compiler has the `rustc-dev` component.
    Ready,
    /// The compiler is not installed,
    ///  or lacks the component:
    ///  skip the packages with this reason.
    Missing(
        /// Why the packages are skipped and what fills the gap.
        String,
    ),
    /// The compiler could not be asked,
    ///  so nothing says a component is absent:
    ///  a check that could not be made.
    Unreadable(
        /// What went wrong and what to do about it.
        String,
    ),
}

/// What:
///  The check of the active compiler found a component or not.
/// Why:
///  A named type keeps the three answers apart at the caller,
///  which decides between a skip and a check that could not be made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see CompilerCheck above
/// ```
/// What:
///  The compiler program whose component the closure check reads,
///  or nothing when a replacement `cargo` is in use.
/// Why:
///  A replacement `cargo` (anything but the bare program name) stands for the whole toolchain,
///  so the machine's compiler says nothing about it;
///  the bare `cargo` name means the machine's own toolchain,
///  whose compiler is `rustc` on `PATH`.
///  The decision follows the program the step was given and not the process environment,
///  so a control that passes a stand-in compiler is independent of this machine's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilerProgramFor(cargo: Path): Path | undefined;
/// ```
pub fn compiler_program_for(cargo: &Path) -> Option<&'static Path> {
    if cargo == Path::new("cargo") {
        return Some(Path::new("rustc"));
    }
    return None;
}

/// What:
///  Ask one named compiler for its sysroot and read the component it holds.
/// Why:
///  The program is a parameter so a control can point it at a stand-in
///  and read what the variable reached the child with,
///  without changing a process-wide variable.
///  A compiler that is not installed is a gap the repository's install task fills;
///  a compiler that exists and fails,
///  or prints no sysroot,
///  is a check that could not be made,
///  and the whole of its own answer is quoted,
///  because the remedy a toolchain refusal prints stands on the line after its error
///  (`help: run `rustup toolchain install` to install it`,
///  rustup 1.29.3's `src/errors.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilerCheck(rustc: Path): CompilerCheck;
/// ```
pub(crate) fn compiler_check(rustc: &Path) -> CompilerCheck {
    // What: the compiler's own answer, with the variable that keeps rustup from installing a toolchain.
    // Why: rustup 1.28.1 and later install the toolchain the directory's file names from a proxy,
    // so a lint of a directory whose toolchain file names an absent toolchain would otherwise download it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = run(rustc, ['--print', 'sysroot'], { env: { RUSTUP_AUTO_INSTALL: '0' } });
    // ```
    let output = match Command::new(rustc)
        .args(["--print", "sysroot"])
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .stdin(Stdio::null())
        .output()
    {
        Ok(done) => done,
        // What: a compiler that is not on this machine at all.
        // Why: that is the one start failure the toolchain install task fills,
        // and every other one says a program the machine has could not be started.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'ENOENT') return { kind: 'missing', reason: '...' };
        // ```
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return CompilerCheck::Missing(format!(
                "`{} --print sysroot` does not run ({error}); install the Rust toolchain with `pants --no-pantsd run //:chromapm.install`",
                rustc.display()
            ));
        }
        Err(error) => {
            return CompilerCheck::Unreadable(format!(
                "`{} --print sysroot` did not start ({error})",
                rustc.display()
            ));
        }
    };
    if !output.status.success() {
        // What: the compiler's whole refusal, whose second line is the command that fills the gap.
        // Why: a first-line-only quote drops the remedy a rustup proxy prints below its error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return unreadable(`\`${rustc} --print sysroot\` failed (${status}):\n${wholeAnswer(stderr)}`);
        // ```
        return CompilerCheck::Unreadable(format!(
            "`{} --print sysroot` failed ({}):\n{}",
            rustc.display(),
            output.status,
            whole_answer(String::from_utf8_lossy(&output.stderr).as_ref())
        ));
    }
    let sysroot: String = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if sysroot.is_empty() {
        return CompilerCheck::Unreadable(format!(
            "`{} --print sysroot` exited 0 and printed no sysroot, so the compiler in use is unknown",
            rustc.display()
        ));
    }
    // What: the component check itself.
    // Why: a compiler directory with no readable libraries, or without `librustc_middle`, is the component gap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reason = rustcDevMissingIn(sysroot);
    // return reason === undefined ? { kind: 'ready' } : { kind: 'missing', reason };
    // ```
    return match rustc_dev_missing_in(Path::new(&sysroot)) {
        Some(reason) => CompilerCheck::Missing(reason),
        None => CompilerCheck::Ready,
    };
}

/// What:
///  Run `cargo dylint` for one package with the library at a path.
/// Why:
///  `--path` makes Dylint build the library with the active toolchain and load it,
///  and this wrapper is the old way a run without a usable shared place keeps.
///  The shared way passes its built library and folder through `run_dylint_with`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runDylint(cargo: Path, library: Path, manifest: Path, setup: PackageSetup, search: OsStr): DylintRun; // throws string
/// ```
#[cfg(test)]
pub fn run_dylint(
    cargo: &Path,
    library: &Path,
    manifest: &Path,
    setup: &PackageSetup,
    search: &OsStr,
) -> Result<DylintRun, String> {
    return run_dylint_with(cargo, library, manifest, setup, search, None);
}

/// What:
///  Run `cargo dylint` for one package,
///  with the shared library and target folder when one was prepared.
/// Why:
///  With a shared run,
///  `--lib-path` loads the library built once under its hash folder
///  and `CARGO_TARGET_DIR` and `CARGO_BUILD_BUILD_DIR` point at the numbered shared folder,
///  unless the package's own setup already chose a build folder for its build script.
///  Without one,
///  `--path` and every inherited variable behave as before.
///  The arguments after `--` go to `cargo check`:
///  `--locked` refuses a lockfile change and the JSON message format gives positions in bytes.
///  The default targets (library and binaries) are checked,
///  so tests,
/// examples and benchmarks are not.
///  The run is offline;
///  `DYLINT_RUSTFLAGS` and `RUSTUP_AUTO_INSTALL` are set here and replace any inherited value.
///  When a directory on `search` holds `rustup`,
///  the child's `PATH` puts it first so Dylint's internal `cargo build` runs the rustup proxy
///  and that proxy restores `RUSTUP_TOOLCHAIN` for `dylint-link`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runDylintWith(cargo: Path, library: Path, manifest: Path, setup: PackageSetup, search: OsStr, shared: SharedRun | undefined): DylintRun; // throws string
/// ```
pub fn run_dylint_with(
    cargo: &Path,
    library: &Path,
    manifest: &Path,
    setup: &PackageSetup,
    search: &OsStr,
    shared: Option<&SharedRun>,
) -> Result<DylintRun, String> {
    let mut command: Command = Command::new(cargo);
    command.arg("dylint");
    match shared {
        Some(run) => {
            command.arg("--lib-path").arg(&run.library_path);
        }
        None => {
            command.arg("--path").arg(library);
        }
    }
    command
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
    if let Some(run) = shared {
        command.env("CARGO_TARGET_DIR", &run.target_folder);
        let build_chosen_by_setup: bool = build_directory_chosen_by(setup);
        if !build_chosen_by_setup {
            command.env("CARGO_BUILD_BUILD_DIR", &run.target_folder);
        }
    }
    if let Some(path) = path_with_rustup_proxy_first(search) {
        command.env("PATH", path);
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

/// What:
///  Whether a package's setup already names its own Cargo build directory.
/// Why:
///  The IDE preparation puts links into its own build folder for its build script;
///  a shared build directory would hide those links,
///  so its chosen directory stays while `CARGO_TARGET_DIR` still points at the shared folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildDirectoryChosenBy(setup: PackageSetup): boolean;
/// ```
fn build_directory_chosen_by(setup: &PackageSetup) -> bool {
    for (name, _value) in &setup.environment {
        if name == "CARGO_BUILD_BUILD_DIR" {
            return true;
        }
    }
    return false;
}

/// What:
///  Ask `cargo dylint` to build a missing driver without checking the package.
/// Why:
///  `cargo-dylint` builds its driver before it starts `cargo check`,
///  so `cargo check --help` reaches the driver build and returns without compiling the package.
///  The caller holds the per-compiler driver lock,
///  so only one run does this after a compiler change;
///  the status is ignored because the real run that follows reports any failure it still meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function warmDylintDriver(cargo: Path, libraryPath: Path, manifest: Path, search: OsStr): void; // throws when cargo does not start
/// ```
pub(crate) fn warm_dylint_driver(
    cargo: &Path,
    library_path: &Path,
    manifest: &Path,
    search: &OsStr,
) -> Result<(), String> {
    let mut command: Command = Command::new(cargo);
    command
        .arg("dylint")
        .arg("--lib-path")
        .arg(library_path)
        .arg("--manifest-path")
        .arg(manifest)
        .args(["--", "--help"])
        .env("CARGO_NET_OFFLINE", "true")
        .env(RUSTUP_INSTALLS_NOTHING, "0")
        .stdin(Stdio::null());
    if let Some(path) = path_with_rustup_proxy_first(search) {
        command.env("PATH", path);
    }
    let _output = match command.output() {
        Ok(done) => done,
        Err(error) => {
            return Err(format!(
                "the driver warm `cargo dylint` does not start: {error}"
            ));
        }
    };
    return Ok(());
}

/// Process construction controls stay outside release artifacts.
#[cfg(test)]
#[path = "closure_cargo_tests.rs"]
mod tests;
