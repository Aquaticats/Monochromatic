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
///  so every process the linter starts through `rustup`,
///  `cargo` or `rustc` carries `0` in this variable:
///  a toolchain the machine lacks is then a state the linter reports,
///  never a download it starts.
///  The variable stops more than a missing toolchain:
///  rustup also adds the components and targets that a toolchain file lists,
///  when the toolchain itself is installed,
///  and the `dylint` crate's `internal/src/rustup.rs` starts its own `rustup show active-toolchain` (line 39) and
///  `rustup which rustc` (line 63) below `cargo dylint`,
///  so those inherit it too.
///  A toolchain that lacks a listed component is therefore reported by the build and never completed.
///  Two releases differ from that sentence and the tests run on current releases only:
///  1.28.0 never installs from `show`
///  (`src/cli/rustup_mode.rs`,
/// `show_active_toolchain`,
///  whose 1.28.0 body reads the selection alone),
///  so the variable changes nothing there,
///  and 1.27.1 and older install from `show`,
///  through `find_or_install_override_toolchain_or_default`,
///  and read no such variable at all,
///  so on those releases this probe can install what it names.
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
///  The first line of cargo's standard error that names the cause.
/// Why:
///  Cargo prints progress notes such as `Locking 81 packages` before its error,
///  so the first line is not the cause;
///  the first `error` line is,
///  and the fallback is the first line that is not empty,
///  which is what a `cargo` that failed quietly leaves.
///  The `error: ` prefix is dropped so a message can put the words in its own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cargoErrorLine(stderr: string): string;
/// ```
pub(crate) fn cargo_error_line(stderr: &str) -> String {
    let mut first: Option<&str> = None;
    for line in stderr.lines() {
        if line.is_empty() {
            continue;
        }
        if line.starts_with("error") {
            return without_error_prefix(line);
        }
        if first.is_none() {
            first = Some(line);
        }
    }
    return match first {
        Some(line) => without_error_prefix(line),
        None => String::from("none"),
    };
}

/// What:
///  One line of cargo's standard error without the `error: ` label it begins with.
/// Why:
///  The caller's sentence names cargo as the speaker,
///  so the label would say it twice;
///  a line that carries no label is returned as it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutErrorPrefix(line: string): string;
/// ```
fn without_error_prefix(line: &str) -> String {
    return String::from(line.strip_prefix("error: ").unwrap_or(line));
}

/// What:
///  Whether cargo's own line says that a crate or an index entry the offline resolution needs is not in the cache.
/// Why:
///  A cold cache is the one failed resolution the package's own directory fills offline,
///  so it is a missing prerequisite and a skip with the fetch command;
///  every other failure of the probe is a check that could not be made.
///  The phrases are cargo 1.102.0-nightly's own (`ede6cefea`):
///  `no matching package named` and `failed to select a version for the requirement`
///  (`src/resolver/errors.rs`),
///  and `failed to download` (`src/workspace/package.rs`).
///  Each was captured from a real offline failure in a throwaway cargo home
///  (`doc/cargo-offline-failure-answers-2026-11-28/`),
///  and neither the lockfile message nor a manifest error matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerReportsAColdCache(line: string): boolean;
/// ```
pub(crate) fn answer_reports_a_cold_cache(line: &str) -> bool {
    return line.contains("no matching package named")
        || line.contains("failed to select a version for the requirement")
        || line.contains("failed to download `");
}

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
///  Explain a missing `rustc-dev` component in the active compiler,
///  unless a replacement `cargo` is in use.
/// Why:
///  The active compiler is the one `rustc --print sysroot` names.
///  A replacement `cargo` (anything but the bare program name) stands for the whole toolchain,
/// so it is not inspected;
///  the decision follows the program the step was given,
///  not the process environment,
///  so a test that passes a stub is independent of the machine's compiler.
///  The program is `rustc` on `PATH`,
///  and the compiler is told not to install a toolchain the directory's file names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustcDevMissing(cargo: Path): CompilerCheck;
/// ```
pub fn rustc_dev_missing(cargo: &Path) -> CompilerCheck {
    return compiler_check(cargo, Path::new("rustc"));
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
///  and its own words are quoted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilerCheck(cargo: Path, rustc: Path): CompilerCheck;
/// ```
pub(crate) fn compiler_check(
    cargo: &Path,
    rustc: &Path,
) -> CompilerCheck {
    if cargo != Path::new("cargo") {
        return CompilerCheck::Ready;
    }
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
                "`{} --print sysroot` does not run ({error}); install the Rust toolchain with `mise run toolchain:install`",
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
        let said: String = cargo_error_line(String::from_utf8_lossy(&output.stderr).as_ref());
        return CompilerCheck::Unreadable(format!(
            "`{} --print sysroot` failed ({}): {said}",
            rustc.display(),
            output.status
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
///  What the offline dependency probe found.
/// Why:
///  Three answers want three outcomes:
///  a warm cache lets the package run,
///  a cold cache is the one failure the package's own directory fills offline,
///  so it is a missing prerequisite and a skip with the fetch command,
///  and any other failure is a check that could not be made,
///  because filling a cache changes nothing about a manifest cargo cannot parse,
///  or about a lockfile it refuses to update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Dependencies =
///   | { kind: 'warm' }
///   | { kind: 'cold'; reason: string }
///   | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Debug, Eq, PartialEq)]
pub enum Dependencies {
    /// Every dependency of every platform in the lockfile is in the cache.
    Warm,
    /// A crate or an index entry is not in the cache:
    ///  skip the package with the fetch command.
    Cold(
        /// Why the package is skipped and what fills the cache.
        String,
    ),
    /// Cargo failed without saying the cache is cold:
    ///  a check that could not be made.
    Unreadable(
        /// What cargo said and what to do about it.
        String,
    ),
}

/// What:
///  Check that the package's dependencies,
/// for every platform in its lockfile,
/// are already in the cargo cache.
/// Why:
///  Dylint resolves the dependencies of every platform,
/// and this program never fetches.
///  A cold cache therefore skips the package with the command that fills it,
///  and a failure that names no missing crate is quoted as the check that could not be made instead.
///  Cargo's own first error line decides which of the two a failure is,
///  so a manifest error,
///  a stale lockfile or a `cargo` that cannot start is never called a cold cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependenciesMissing(cargo: Path, manifest: Path): Dependencies;
/// ```
pub fn dependencies_missing(
    cargo: &Path,
    manifest: &Path,
) -> Dependencies {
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
        Err(error) => {
            return Dependencies::Unreadable(format!("cargo does not run ({error})"));
        }
    };
    if output.status.success() {
        return Dependencies::Warm;
    }
    let said: String = cargo_error_line(String::from_utf8_lossy(&output.stderr).as_ref());
    if !answer_reports_a_cold_cache(said.as_str()) {
        return Dependencies::Unreadable(format!(
            "`cargo metadata --offline --locked` failed ({}) without saying that the cache is cold, so this is not a dependency this machine can fetch: {said}",
            output.status
        ));
    }
    let directory: String = manifest.parent().map_or_else(String::new, directory_text);
    return Dependencies::Cold(format!(
        "its dependencies are not all in the cargo cache (`cargo metadata --offline --locked` failed); run `cargo fetch --locked` in {directory}, which this linter does not do. First line of cargo's message: {said}"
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
///  `DYLINT_RUSTFLAGS` and `RUSTUP_AUTO_INSTALL` are set here and replace any inherited value,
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
