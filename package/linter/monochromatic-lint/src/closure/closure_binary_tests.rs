//! What:
//!  Black-box controls of the closure check through the built `monochromatic-lint` executable.
//! Why:
//!  The check is wired through an environment variable,
//! a configuration option,
//! standard error and exit statuses;
//!  only a child process shows all of them together.
//!  The orchestration runs against a stub `cargo`,
//! so the tests need no network,
//! nightly toolchain or `cargo-dylint`
//!  and run in the bounded test container.
//!  The one test that runs the real tools is ignored by default and runs on the host (`pants --no-pantsd export-codegen //package/linter/monochromatic-lint:test.host`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { status, stdout, stderr } = spawnSync(binary, args, { cwd, env: { MONOCHROMATIC_LINT_CARGO: stub } });
//! ```

use monochromatic_empty_home as _;

#[path = "closure_stub_support.rs"]
mod closure_stub_support;

use closure_stub_support::{
    Scenario,
    calls_beside,
    scenario,
};
use monochromatic_lint::CLOSURE_RULE;
use monochromatic_lint::run_failure::PROCESSING_FAILURE;
use monochromatic_lint::run_output::DRIVER_GAP_STATUS;
use serde_json::Value;
use std::{
    path::{
        Path,
        PathBuf,
    },
    process::{
        Command,
        Output,
        Stdio,
    },
    sync::atomic::{
        AtomicU64,
        Ordering,
    },
};

/// The executable that Cargo built for this test run.
const BINARY: &str = env!("CARGO_BIN_EXE_monochromatic-lint");

/// A process-wide sequence for unique fixture directory names.
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// The rule at warning level,
/// with the library at `lib`,
/// and off for tests.
const CONFIGURATION: &str = r#"[
  { "files": ["**/*.rs"], "rules": { "rust/avoidable-closure": { "severity": "warn", "library": "lib" } } },
  { "files": ["**/tests/**/*.rs"], "rules": { "rust/avoidable-closure": { "severity": "off" } } }
]"#;

/// A directory owned by one test.
struct Fixture {
    /// The root of the disposable tree.
    path: PathBuf,
}

impl Fixture {
    /// Create the root and the library,
    /// the package `my pkg` with its manifest and one source file.
    fn new() -> Fixture {
        let sequence: u64 = SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let created: PathBuf = crate::test_scratch::scratch_root().join(format!(
            "monochromatic-lint-closure-{}-{sequence}",
            std::process::id()
        ));
        std::fs::create_dir(&created).expect("fixture root");
        let fixture: Fixture = Fixture {
            path: std::fs::canonicalize(&created).expect("resolved fixture root"),
        };
        fixture.write("monochromatic-lint.config.jsonc", CONFIGURATION);
        fixture.write("lib/Cargo.toml", "[package]\n");
        fixture.write("my pkg/Cargo.toml", "[package]\n");
        fixture.write("my pkg/src/lib.rs", "fn a() -> bool {\n  run(|x| x)\n}\n");
        return fixture;
    }

    /// Write a file below the root.
    fn write(
        &self,
        relative: &str,
        text: &str,
    ) {
        let path: PathBuf = self.path.join(relative);
        std::fs::create_dir_all(path.parent().expect("a parent")).expect("directories");
        std::fs::write(path, text).expect("file");
    }
}

impl Drop for Fixture {
    /// Remove the tree,
    /// including after a failed assertion.
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.path).expect("remove fixture");
    }
}

/// What one run produced.
struct Run {
    /// The exit status.
    status: i32,
    /// Standard output.
    stdout: String,
    /// Standard error.
    stderr: String,
}

/// Run the executable in the fixture with the stub as `cargo`.
fn run(
    fixture: &Fixture,
    stub: &Scenario,
    arguments: &[&str],
) -> Run {
    return run_with(fixture, Some(stub.cargo.as_path()), arguments);
}

/// Run the executable with a chosen `cargo` program,
/// or with the variable unset.
fn run_with(
    fixture: &Fixture,
    cargo: Option<&Path>,
    arguments: &[&str],
) -> Run {
    let mut command: Command = Command::new(BINARY);
    command
        .args(arguments)
        .current_dir(&fixture.path)
        .stdin(Stdio::null());
    match cargo {
        Some(program) => command.env("MONOCHROMATIC_LINT_CARGO", program),
        None => command.env_remove("MONOCHROMATIC_LINT_CARGO"),
    };
    let output: Output = command.output().expect("the executable runs");
    return Run {
        status: output.status.code().expect("the executable exits"),
        stdout: String::from_utf8(output.stdout).expect("UTF-8 output"),
        stderr: String::from_utf8(output.stderr).expect("UTF-8 error"),
    };
}

/// The records of a JSONL text.
fn records(text: &str) -> Vec<Value> {
    return text.lines().map(parse_line).collect::<Vec<Value>>();
}

/// One JSON line.
fn parse_line(line: &str) -> Value {
    return serde_json::from_str::<Value>(line).expect("one JSON object per line");
}

/// A cargo record for a file at a byte range.
fn record(
    code: &str,
    file: &str,
    start: u64,
) -> String {
    return format!(
        r#"{{"reason": "compiler-message", "message": {{"code": {{"code": "{code}", "explanation": null}}, "level": "warning", "message": "a closure", "spans": [{{"file_name": "{file}", "is_primary": true, "byte_start": {start}, "byte_end": {end}, "line_start": 2, "column_start": 7}}], "children": [{{"level": "help", "message": "use a function", "spans": [], "children": [], "code": null}}]}}}}
"#,
        end = start + 7
    );
}

/// A finding in a package with a space in its name is reported at warning level with exit status 0.
#[test]
fn a_report_is_a_warning_finding_and_exit_zero() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[(
        "dylint.stdout",
        record("avoidable_closure", "src/lib.rs", 23).as_str(),
    )]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 0, "{}", output.stderr);
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["code"], CLOSURE_RULE);
    assert_eq!(found[0]["severity"], "warn");
    assert_eq!(found[0]["filename"], "my pkg/src/lib.rs");
    assert_eq!(found[0]["labels"][0]["span"]["line"], 2);
    assert_eq!(found[0]["labels"][0]["span"]["column"], 7);
    assert_eq!(found[0]["help"], "use a function");
    assert_eq!(output.stderr, "");
}

/// The warning count is subject to `--max-warnings` like any other warning.
#[test]
fn max_warnings_applies() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[(
        "dylint.stdout",
        record("avoidable_closure", "src/lib.rs", 23).as_str(),
    )]);
    assert_eq!(
        run(&fixture, &stub, &["--max-warnings", "0", "my pkg"]).status,
        1
    );
    assert_eq!(
        run(&fixture, &stub, &["--max-warnings", "1", "my pkg"]).status,
        0
    );
}

/// A later block can raise the severity of one tree to error,
/// and the exit status follows.
#[test]
fn a_path_block_can_raise_the_severity_to_error() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "monochromatic-lint.config.jsonc",
        r#"[
          { "files": ["**/*.rs"], "rules": { "rust/avoidable-closure": { "severity": "warn", "library": "lib" } } },
          { "files": ["my pkg/**/*.rs"], "rules": { "rust/avoidable-closure": { "severity": "error" } } }
        ]"#,
    );
    let stub = scenario(&[(
        "dylint.stdout",
        record("avoidable_closure", "src/lib.rs", 23).as_str(),
    )]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 1);
    assert_eq!(records(&output.stdout)[0]["severity"], "error");
}

/// A report in an exempt directory or in a file outside the run is dropped.
#[test]
fn reports_in_exempt_or_unlisted_files_are_dropped() {
    let fixture: Fixture = Fixture::new();
    fixture.write("my pkg/tests/it.rs", "fn a() { run(|x| x); }\n");
    fixture.write("my pkg/src/other.rs", "fn a() { run(|x| x); }\n");
    let stdout: String = format!(
        "{}{}{}",
        record("avoidable_closure", "tests/it.rs", 11),
        record("avoidable_closure", "src/other.rs", 11),
        record("avoidable_closure", "src/lib.rs", 23)
    );
    let stub = scenario(&[("dylint.stdout", stdout.as_str())]);
    let output: Run = run(
        &fixture,
        &stub,
        &["my pkg/src/lib.rs", "my pkg/tests/it.rs"],
    );
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["filename"], "my pkg/src/lib.rs");
}

/// A stale expectation is a finding of the same rule.
#[test]
fn an_unfulfilled_expectation_is_reported() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[(
        "dylint.stdout",
        record("unfulfilled_lint_expectations", "src/lib.rs", 23).as_str(),
    )]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(records(&output.stdout)[0]["code"], CLOSURE_RULE);
}

/// A fuzz or bench crate is never run,
/// even when its files select the rule.
#[test]
fn fuzz_and_bench_crates_run_nothing() {
    let fixture: Fixture = Fixture::new();
    for directory in ["my pkg.fuzz", "my pkg.bench"] {
        fixture.write(format!("{directory}/Cargo.toml").as_str(), "[package]\n");
        fixture.write(format!("{directory}/src/lib.rs").as_str(), "fn a() {}\n");
    }
    let stub = scenario(&[]);
    let output: Run = run(&fixture, &stub, &["my pkg.fuzz", "my pkg.bench"]);
    assert_eq!(
        (
            output.status,
            output.stdout.as_str(),
            output.stderr.as_str()
        ),
        (0, "", "")
    );
    assert!(stub.calls().is_empty());
}

/// A Rust file with no Cargo.toml above it is not an error and runs nothing.
#[test]
fn a_package_without_cargo_toml_runs_nothing() {
    let fixture: Fixture = Fixture::new();
    fixture.write("loose/script.rs", "fn a() {}\n");
    let stub = scenario(&[]);
    let output: Run = run(&fixture, &stub, &["loose"]);
    assert_eq!(
        (
            output.status,
            output.stdout.as_str(),
            output.stderr.as_str()
        ),
        (0, "", "")
    );
    assert!(stub.calls().is_empty());
    let debug: Run = run(&fixture, &stub, &["--debug", "loose"]);
    assert!(
        debug
            .stderr
            .contains("loose/script.rs: not checked by rust/avoidable-closure"),
        "{}",
        debug.stderr
    );
}

/// A cold cache is a warning finding that names the package and the command that fills the cache,
/// counts against `--max-warnings` like any warning,
/// and nothing is fetched.
/// The answer is cargo 1.102.0-nightly's own (`ae8f06eb4`),
/// captured from a real offline failure in a throwaway cargo home
/// (`doc/cargo-offline-failure-answers-2026-11-28/no-matching-package.stderr`,
/// line 1).
#[test]
fn a_cold_cache_is_a_warning_finding_and_exit_zero() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[
        ("metadata.status", "101"),
        (
            "metadata.stderr",
            "error: no matching package named `libc` found\nlocation searched: crates.io index\n",
        ),
    ]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 0, "a warning alone is not an error");
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["code"], CLOSURE_RULE);
    assert_eq!(found[0]["severity"], "warn");
    assert_eq!(found[0]["filename"], "my pkg/Cargo.toml");
    let message: &str = found[0]["message"].as_str().expect("text");
    assert!(
        message.starts_with("rust/avoidable-closure skipped my pkg:"),
        "{message}"
    );
    assert!(message.contains("cargo fetch --locked"), "{message}");
    assert!(
        !stub
            .calls()
            .iter()
            .any(|call| return call.contains("fetch")),
        "the linter never fetches"
    );
    assert_eq!(
        run(&fixture, &stub, &["--max-warnings", "0", "my pkg"]).status,
        1,
        "the skip counts as a warning"
    );
    assert_eq!(
        run(&fixture, &stub, &["--max-warnings", "1", "my pkg"]).status,
        0
    );
    assert!(
        output
            .stderr
            .contains("monochromatic-lint: rust/avoidable-closure could not run: "),
        "{}",
        output.stderr
    );
    assert!(
        output.stderr.contains("cargo fetch --locked"),
        "{}",
        output.stderr
    );
    let silent: Run = run(&fixture, &stub, &["--silent", "my pkg"]);
    assert_eq!((silent.status, silent.stdout.as_str()), (0, ""));
    assert!(
        silent
            .stderr
            .contains("monochromatic-lint: rust/avoidable-closure could not run: "),
        "{}",
        silent.stderr
    );
}

/// A dependency probe that fails without naming a crate the cache lacks is a check that could not be made:
/// the run fails with status `2` at the package's `Cargo.toml`,
/// quotes cargo's own line and offers no fetch.
/// The answer is cargo 1.102.0-nightly's own (`ae8f06eb4`),
/// captured from a real offline failure in a throwaway cargo home
/// (`doc/cargo-offline-failure-answers-2026-11-28/manifest-parse-error.stderr`,
/// line 1).
#[test]
fn a_dependency_probe_that_names_no_missing_crate_exits_two() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[
        ("metadata.status", "101"),
        (
            "metadata.stderr",
            "error: invalid float, expected `nan`\n --> /w/my pkg/Cargo.toml:3:11\n",
        ),
    ]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 2, "{}", output.stderr);
    assert!(
        !output.stdout.contains(" skipped "),
        "a cause that is not a missing prerequisite must not skip: {}",
        output.stdout
    );
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["code"], PROCESSING_FAILURE);
    assert_eq!(found[0]["filename"], "my pkg/Cargo.toml");
    let message: &str = found[0]["message"].as_str().expect("text");
    assert!(
        message.contains("invalid float, expected `nan`"),
        "{message}"
    );
    assert!(!message.contains("cargo fetch --locked"), "{message}");
}

/// A missing prerequisite is a warning finding that names the program and exit status 0.
#[test]
fn a_missing_prerequisite_is_a_warning_finding_and_exit_zero() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "my pkg/monochromatic-lint.prerequisites.jsonc",
        r#"{"executables": ["no-such-program-xyz"], "qmake": true}"#,
    );
    let stub = scenario(&[]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 0);
    assert!(
        output.stdout.contains("no-such-program-xyz"),
        "{}",
        output.stdout
    );
    assert_eq!(records(&output.stdout)[0]["severity"], "warn");
    assert!(
        !stub
            .calls()
            .iter()
            .any(|call| return call.starts_with("dylint|"))
    );
}

/// A manifest that names an unknown prerequisite fails the run with a finding that names the manifest.
#[test]
fn an_unknown_prerequisite_exits_two() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "my pkg/monochromatic-lint.prerequisites.jsonc",
        r#"{"run": ["rm -rf /"]}"#,
    );
    let stub = scenario(&[]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 2);
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found[0]["code"], PROCESSING_FAILURE);
    assert_eq!(found[0]["filename"], "my pkg/Cargo.toml");
    assert!(
        found[0]["message"]
            .as_str()
            .expect("text")
            .contains("\"run\"")
    );
    assert!(
        !stub
            .calls()
            .iter()
            .any(|call| return call.starts_with("dylint|"))
    );
}

/// A library path that does not exist fails the run.
#[test]
fn a_missing_library_exits_two() {
    let fixture: Fixture = Fixture::new();
    std::fs::remove_file(fixture.path.join("lib/Cargo.toml")).expect("remove");
    let stub = scenario(&[]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 2);
    assert_eq!(
        records(&output.stdout)[0]["filename"],
        "monochromatic-lint.config.jsonc"
    );
    assert!(stub.calls().is_empty());
}

/// A cargo failure with no diagnostic fails the run and quotes cargo's last messages.
#[test]
fn a_non_diagnostic_cargo_failure_exits_two() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[
        ("dylint.status", "101"),
        (
            "dylint.stderr",
            "error: failed to run custom build command\n",
        ),
    ]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 2);
    let message: String = String::from(
        records(&output.stdout)[0]["message"]
            .as_str()
            .expect("text"),
    );
    assert!(
        message.contains("failed to run custom build command"),
        "{message}"
    );
}

/// A machine-wide gap skips every package with one warning finding each and exit status 0.
/// The record of 2026-11-29 names no status for this cause,
/// and this round reads the decision narrowly:
/// the driver gap is the status of its own,
/// and a machine with no `cargo-dylint` keeps the status it has.
#[test]
fn a_machine_without_cargo_dylint_skips_everything() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[
        ("dylint-version.status", "101"),
        (
            "dylint-version.stderr",
            "error: no such command: `dylint`\n",
        ),
    ]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 0);
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["severity"], "warn");
    assert_eq!(found[0]["filename"], "my pkg/Cargo.toml");
    assert!(
        found[0]["message"]
            .as_str()
            .expect("text")
            .starts_with("rust/avoidable-closure skipped my pkg:"),
        "{}",
        output.stdout
    );
    assert!(
        output
            .stderr
            .contains("monochromatic-lint: rust/avoidable-closure could not run: "),
        "{}",
        output.stderr
    );
    assert!(
        output.stderr.contains("cargo-dylint is not installed"),
        "{}",
        output.stderr
    );
    assert!(
        output
            .stderr
            .contains("pants --no-pantsd run //:chromapm.install"),
        "{}",
        output.stderr
    );
}

/// A machine gap prints its closing line once for every package it skipped.
#[test]
fn a_machine_gap_repeats_its_closing_line_once_for_every_package_skipped() {
    let fixture: Fixture = Fixture::new();
    fixture.write("other pkg/Cargo.toml", "[package]\n");
    fixture.write("other pkg/src/lib.rs", "fn b() {}\n");
    let stub = scenario(&[
        ("dylint-version.status", "101"),
        (
            "dylint-version.stderr",
            "error: no such command: `dylint`\n",
        ),
    ]);
    let output: Run = run(&fixture, &stub, &["my pkg", "other pkg"]);
    assert_eq!(output.status, 0, "{}", output.stderr);
    assert_eq!(records(&output.stdout).len(), 2, "{}", output.stdout);
    assert_eq!(
        output
            .stderr
            .matches("monochromatic-lint: rust/avoidable-closure could not run: ")
            .count(),
        1,
        "{}",
        output.stderr
    );
}

/// A machine with no cargo-dylint still lints the other rules and says at the end what it left out.
#[test]
fn a_machine_without_cargo_dylint_still_lints_and_names_the_omission() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "monochromatic-lint.config.jsonc",
        r#"[
          { "files": ["**/*.rs"], "rules": { "rust/avoidable-closure": { "severity": "warn", "library": "lib" } } },
          { "files": ["**/*.md"], "rules": { "markdown/single-h1": { "severity": "error" } } }
        ]"#,
    );
    fixture.write("doc/a.md", "# One\n\n# Two.\n");
    let stub = scenario(&[
        ("dylint-version.status", "101"),
        (
            "dylint-version.stderr",
            "error: no such command: `dylint`\n",
        ),
    ]);
    let output: Run = run(&fixture, &stub, &["my pkg", "doc/a.md"]);
    assert_eq!(output.status, 1, "{}", output.stderr);
    assert!(
        output.stdout.contains("markdown/single-h1"),
        "{}",
        output.stdout
    );
    assert!(
        output.stdout.contains("rust/avoidable-closure"),
        "{}",
        output.stdout
    );
    assert!(
        output
            .stderr
            .contains("monochromatic-lint: rust/avoidable-closure could not run: "),
        "{}",
        output.stderr
    );
    assert!(
        output
            .stderr
            .contains("pants --no-pantsd run //:chromapm.install"),
        "{}",
        output.stderr
    );
}

/// A tool that lags the lock fails the probe with some other status and its own words:
///  the executable exits 2 and names the install command,
///  where a skip would exit 0 and hide the stale install.
#[test]
fn a_stale_installed_cargo_fails_the_run_with_status_two() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[
        ("dylint-version.status", "1"),
        ("dylint-version.stderr", "a tool that lags the lock\n"),
    ]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 2, "{}", output.stderr);
    assert!(
        !output.stdout.contains("skipped my pkg"),
        "{}",
        output.stdout
    );
    assert!(
        output
            .stdout
            .contains("pants --no-pantsd run //:chromapm.install"),
        "{}",
        output.stdout
    );
}

/// The answers that make the offline resolution of the throwaway driver crate fail.
const COLD_DRIVER: [(&str, &str); 3] = [
    ("dylint-version.stdout", "cargo-dylint 6.3.0\n"),
    ("metadata.dylint-driver-probe.status", "101"),
    (
        "metadata.dylint-driver-probe.stderr",
        "error: failed to select a version for the requirement `dylint_driver = \"=6.3.0\"`\n",
    ),
];

/// The one record a `cargo dylint` run leaves when it reached the compiler and finished,
/// which `cargo check --message-format json` prints even when every unit was already built.
/// Copied from the capture
/// `doc/closure-check-a-run-that-checked-nothing-2026-11-28/cargo-check/fresh-second-run.jsonl`,
/// line 2.
const CHECKED: (&str, &str) = (
    "dylint.stdout",
    "{\"reason\":\"build-finished\",\"success\":true}\n",
);

/// The answer the installed `rustup show active-toolchain` gives in a directory whose toolchain file
/// names a toolchain the machine has not installed,
/// with `RUSTUP_AUTO_INSTALL=0`.
/// Copied from the capture
/// `doc/closure-check-a-run-that-checked-nothing-2026-11-28/arm-a-before/active-toolchain.txt`,
/// line 1.
const TOOLCHAIN_NOT_INSTALLED: &str = "error: override toolchain 'nightly-2026-11-21-x86_64-unknown-linux-gnu' is not installed: the toolchain file at '/work/repo/lint-closure/rust-toolchain.toml' specifies an uninstalled toolchain\n";

/// What:
///  The `rustup` stand-in that `run_on_machine` puts first on `PATH`.
/// Why:
///  The stand-in keeps the record of its calls beside the program it was started through,
///  so the `show` probe's line is in `programs/calls.log` and never in the scenario's own record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustupStub(stub: Scenario): string; // <scenario>/programs/rustup
/// ```
fn rustup_stub(stub: &Scenario) -> PathBuf {
    return stub.directory.join("programs").join("rustup");
}

/// Run the executable on a machine whose driver cache,
/// scratch location and `rustup` are the stub's directories.
/// `driver_version_line` installs a driver for the toolchain `nightly-fixture` that reports that line,
/// and `rustup_failure` makes that stub `rustup` exit with that status and that standard error
/// instead of naming a toolchain.
/// The variables are set on the child only.
fn run_on_machine(
    fixture: &Fixture,
    stub: &Scenario,
    driver_version_line: Option<&str>,
    rustup_failure: Option<(&str, &str)>,
    arguments: &[&str],
) -> Run {
    let drivers: PathBuf = stub.directory.join("drivers");
    std::fs::create_dir_all(&drivers).expect("driver directory");
    if let Some(line) = driver_version_line {
        let installed: PathBuf = drivers.join("nightly-fixture");
        std::fs::create_dir_all(&installed).expect("toolchain driver directory");
        if !installed.join("dylint-driver").exists() {
            std::fs::hard_link(
                closure_stub_support::stub_cargo(),
                installed.join("dylint-driver"),
            )
            .expect("driver link");
        }
        std::fs::write(installed.join("-V.stdout"), line).expect("driver version");
    }
    let programs: PathBuf = stub.directory.join("programs");
    std::fs::create_dir_all(&programs).expect("program directory");
    let rustup: PathBuf = rustup_stub(stub);
    // A second run on the same machine finds the stub installed already.
    if !rustup.exists() {
        std::fs::hard_link(closure_stub_support::stub_cargo(), &rustup).expect("rustup link");
    }
    std::fs::write(programs.join("show.stdout"), "nightly-fixture (default)\n")
        .expect("toolchain name");
    if let Some((status, stderr)) = rustup_failure {
        std::fs::write(programs.join("show.status"), status).expect("toolchain status");
        std::fs::write(programs.join("show.stderr"), stderr).expect("toolchain words");
    }
    let mut search: Vec<PathBuf> = vec![programs];
    search.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let output: Output = Command::new(BINARY)
        .args(arguments)
        .current_dir(&fixture.path)
        .stdin(Stdio::null())
        .env("MONOCHROMATIC_LINT_CARGO", &stub.cargo)
        .env("DYLINT_DRIVER_PATH", &drivers)
        .env("XDG_CACHE_HOME", stub.directory.join("cache"))
        .env("PATH", std::env::join_paths(search).expect("a search path"))
        .output()
        .expect("the executable runs");
    return Run {
        status: output.status.code().expect("the executable exits"),
        stdout: String::from_utf8(output.stdout).expect("UTF-8 output"),
        stderr: String::from_utf8(output.stderr).expect("UTF-8 error"),
    };
}

/// A missing Dylint driver that the cargo cache cannot build is a warning finding with the warm command,
/// as a cold dependency cache is,
/// and the run ends with the status the owner gave that cause on 2026-11-29,
/// rather than `0`,
/// because the rule checked nothing at all.
/// What the run prints is unchanged,
/// and nothing is fetched or run.
#[test]
fn a_missing_driver_is_a_warning_finding_with_a_status_of_its_own() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&COLD_DRIVER);
    let output: Run = run_on_machine(&fixture, &stub, None, None, &["my pkg"]);
    assert_eq!(
        output.status,
        i32::from(DRIVER_GAP_STATUS),
        "{}",
        output.stderr
    );
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["severity"], "warn");
    assert_eq!(found[0]["filename"], "my pkg/Cargo.toml");
    let message: &str = found[0]["message"].as_str().expect("text");
    assert!(
        message.starts_with("rust/avoidable-closure skipped my pkg:"),
        "{message}"
    );
    assert!(
        message.contains(
            "`env --unset=CARGO_NET_OFFLINE cargo dylint --path lib --manifest-path my pkg/Cargo.toml -- --locked`"
        ),
        "{message}"
    );
    assert!(
        message.contains("which this linter does not do"),
        "{message}"
    );
    let calls: Vec<String> = stub.calls();
    assert!(
        !calls
            .iter()
            .any(|call| return call.starts_with("dylint|") || call.contains("fetch")),
        "{calls:?}"
    );
    // What: the two runs that hide the record.
    // Why: quiet and silent change what is printed and never the status,
    // and the status is the only thing a gate reads from a quiet run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual([quiet.status, quiet.stdout], [3, '']);
    // ```
    let quiet: Run = run_on_machine(&fixture, &stub, None, None, &["--quiet", "my pkg"]);
    assert_eq!(
        (quiet.status, quiet.stdout.as_str()),
        (i32::from(DRIVER_GAP_STATUS), "")
    );
    let silent: Run = run_on_machine(&fixture, &stub, None, None, &["--silent", "my pkg"]);
    assert_eq!(
        (silent.status, silent.stdout.as_str()),
        (i32::from(DRIVER_GAP_STATUS), "")
    );
    assert!(
        output
            .stderr
            .contains("monochromatic-lint: rust/avoidable-closure could not run: "),
        "{}",
        output.stderr
    );
    assert!(
        output.stderr.contains("Dylint driver for toolchain"),
        "{}",
        output.stderr
    );
    assert!(
        quiet
            .stderr
            .contains("monochromatic-lint: rust/avoidable-closure could not run: "),
        "{}",
        quiet.stderr
    );
    assert!(
        silent
            .stderr
            .contains("monochromatic-lint: rust/avoidable-closure could not run: "),
        "{}",
        silent.stderr
    );
}

/// The compiler error of a Dylint library that did not build on a new compiler.
/// Copied from `doc/troubleshooting/dylint-linting-6-6-0-does-not-compile-on-nightly-2026-12-15.md`,
/// passage "Symptom",
/// which records the run of 2026-12-15,
/// with its paths under the test's fixture home.
fn library_compile_error(home: &Path) -> String {
    return format!(
        "error: unexpected end of macro invocation\n   --> {home}/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dylint_linting-6.6.0/src/lib.rs:322:69\n    |\n322 |         $crate::declare_lint!($(#[$attr])* $vis $NAME, $Level, $desc);\n    |                                                                     ^ missing tokens in macro arguments\n    |\nnote: while trying to match `,`\n   --> {home}/.rustup/toolchains/nightly-2026-12-15-x86_64-unknown-linux-gnu/lib/rustlib/rustc-src/rust/compiler/rustc_lint_defs/src/lib.rs:822:74\n    |\n822 |     ($(#[$attr:meta])* $vis: vis $NAME: ident, $Level: ident, $desc: expr,\n    |                                                                          ^\n\nerror: could not compile `monochromatic-lint-closure` (lib) due to 1 previous error\n",
        home = home.display()
    );
}

/// A rule whose library cannot be built fails the run and says so at the end,
/// naming the rule,
/// the plain cause and the remedy.
#[test]
fn a_library_that_cannot_be_built_names_the_rule_at_the_end_and_is_no_pass() {
    let fixture: Fixture = Fixture::new();
    let compile_error: String = library_compile_error(fixture.path.as_path());
    let stub = scenario(&[
        ("dylint-version.stdout", "cargo-dylint 6.3.0\n"),
        ("dylint.status", "101"),
        ("dylint.stderr", compile_error.as_str()),
    ]);
    let output: Run = run_on_machine(
        &fixture,
        &stub,
        Some("dylint-driver 6.3.0\n"),
        None,
        &["--debug", "my pkg"],
    );
    assert_eq!(output.status, 2, "{}", output.stderr);
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["code"], PROCESSING_FAILURE);
    assert_eq!(found[0]["filename"], "my pkg/Cargo.toml");
    let last: &str = output.stderr.lines().last().expect("a closing line");
    assert!(
        last.starts_with("monochromatic-lint: rust/avoidable-closure could not run: "),
        "{}",
        output.stderr
    );
    assert!(
        output.stderr.contains("could not be built"),
        "{}",
        output.stderr
    );
    assert!(
        output.stderr.contains("core/processing-failure"),
        "{}",
        output.stderr
    );
    assert!(
        output.stderr.contains("rerun the linter"),
        "{}",
        output.stderr
    );
}

/// The control:
/// the same machine with a library that builds reports its finding and no omission line.
#[test]
fn a_library_that_builds_reports_its_finding_without_an_omission_line() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[
        ("dylint-version.stdout", "cargo-dylint 6.3.0\n"),
        (
            "dylint.stdout",
            record("avoidable_closure", "src/lib.rs", 23).as_str(),
        ),
    ]);
    let output: Run = run_on_machine(
        &fixture,
        &stub,
        Some("dylint-driver 6.3.0\n"),
        None,
        &["my pkg"],
    );
    assert_eq!(output.status, 0, "{}", output.stderr);
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["code"], CLOSURE_RULE);
    assert_eq!(found[0]["severity"], "warn");
    assert_eq!(
        output.stderr, "",
        "a library that built and ran leaves no omission line: {}",
        output.stderr
    );
}

/// With a current driver on the same machine the run goes ahead,
/// which proves the skip above is caused by the driver and not by the fixture.
#[test]
fn a_current_driver_is_not_skipped() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[COLD_DRIVER[0], COLD_DRIVER[1], COLD_DRIVER[2], CHECKED]);
    let output: Run = run_on_machine(
        &fixture,
        &stub,
        Some("dylint-driver 6.3.0\n"),
        None,
        &["my pkg"],
    );
    assert_eq!((output.status, output.stdout.as_str()), (0, ""));
    assert!(!output.stderr.contains("skipped"), "{}", output.stderr);
    assert!(
        stub.calls()
            .iter()
            .any(|call| return call.starts_with("dylint|")),
        "{:?}",
        stub.calls()
    );
}

/// A `cargo dylint` that exits `0` and prints none of cargo's records checked nothing,
/// so the run fails with status `2` at the package's `Cargo.toml` instead of reporting it clean.
#[test]
fn a_cargo_dylint_that_printed_no_record_exits_two() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[]);
    let output: Run = run_on_machine(
        &fixture,
        &stub,
        Some("dylint-driver 6.3.0\n"),
        None,
        &["my pkg"],
    );
    assert_eq!(output.status, 2, "{}", output.stderr);
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["code"], PROCESSING_FAILURE);
    assert_eq!(found[0]["severity"], "error");
    assert_eq!(found[0]["filename"], "my pkg/Cargo.toml");
    let message: &str = found[0]["message"].as_str().expect("text");
    assert!(
        message.contains("printed none of cargo's records"),
        "{message}"
    );
    assert!(message.contains("could not check my pkg"), "{message}");
}

/// The control:
/// one record of a finished build is a package the compiler saw,
/// and a run without findings stays clean.
#[test]
fn a_cargo_dylint_that_printed_a_record_is_a_checked_package() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[CHECKED]);
    let output: Run = run_on_machine(
        &fixture,
        &stub,
        Some("dylint-driver 6.3.0\n"),
        None,
        &["my pkg"],
    );
    assert_eq!(
        (output.status, output.stdout.as_str()),
        (0, ""),
        "{}",
        output.stderr
    );
}

/// The state the issue was measured in:
/// the library's own toolchain file names a toolchain this machine has not installed,
/// so the packages of that library are skipped with the command that installs it,
/// `cargo dylint` never runs,
/// and the record is a warning.
/// It is one of the driver gaps the record of 2026-11-29 gives a status of its own:
/// no driver can exist for a toolchain the machine has not installed.
#[test]
fn a_toolchain_that_is_not_installed_skips_the_package() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[("dylint-version.stdout", "cargo-dylint 6.3.0\n")]);
    let output: Run = run_on_machine(
        &fixture,
        &stub,
        None,
        Some(("1", TOOLCHAIN_NOT_INSTALLED)),
        &["my pkg"],
    );
    assert_eq!(
        output.status,
        i32::from(DRIVER_GAP_STATUS),
        "{}",
        output.stderr
    );
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["code"], CLOSURE_RULE);
    assert_eq!(found[0]["severity"], "warn");
    assert_eq!(found[0]["filename"], "my pkg/Cargo.toml");
    let message: &str = found[0]["message"].as_str().expect("text");
    assert!(
        message.starts_with("rust/avoidable-closure skipped my pkg:"),
        "{message}"
    );
    assert!(
        message.contains("`rustup toolchain install` in lib"),
        "{message}"
    );
    assert!(
        message.contains("specifies an uninstalled toolchain"),
        "rustup's own words are quoted: {message}"
    );
    assert!(
        !stub
            .calls()
            .iter()
            .any(|call| return call.starts_with("dylint|")),
        "{:?}",
        stub.calls()
    );
    // What: the record of the `rustup` stand-in, which sits beside that program in `programs/`.
    // Why: the scenario's own `calls.log` holds only the calls made through its `cargo` link,
    //  so the probe's line has to be read where the program wrote it.
    let rustup_calls: Vec<String> = calls_beside(&rustup_stub(&stub));
    assert!(
        rustup_calls
            .iter()
            .any(|call| return call.starts_with("show|") && call.contains("RUSTUP_AUTO_INSTALL=0")),
        "the probe tells rustup not to install the toolchain it names: {rustup_calls:?}"
    );
}

/// A `rustup` answer that does not say a toolchain is not installed is not a skip:
/// the package runs,
/// and a run that printed no record fails at the package's `Cargo.toml` with status `2`,
/// quoting `rustup` and offering no install command.
#[test]
fn a_rustup_answer_that_names_no_toolchain_exits_two() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[("dylint-version.stdout", "cargo-dylint 6.3.0\n")]);
    let output: Run = run_on_machine(
        &fixture,
        &stub,
        None,
        Some(("1", "error: no active toolchain\n")),
        &["my pkg"],
    );
    assert_eq!(output.status, 2, "{}", output.stderr);
    assert!(
        !output.stdout.contains(" skipped "),
        "a cause that is not a missing prerequisite must not skip: {}",
        output.stdout
    );
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    assert_eq!(found[0]["code"], PROCESSING_FAILURE);
    assert_eq!(found[0]["filename"], "my pkg/Cargo.toml");
    let message: &str = found[0]["message"].as_str().expect("text");
    assert!(message.contains("error: no active toolchain"), "{message}");
    assert!(!message.contains("`rustup toolchain install`"), "{message}");
}

/// An unreadable `cargo dylint --version` leaves the package in the run,
/// and the silent run that follows fails with the cause already known.
#[test]
fn an_unreadable_version_and_a_silent_run_names_the_cause() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[]);
    let output: Run = run_on_machine(&fixture, &stub, None, None, &["my pkg"]);
    assert_eq!(output.status, 2, "{}", output.stderr);
    let found: Vec<Value> = records(&output.stdout);
    assert_eq!(found.len(), 1, "{}", output.stdout);
    let message: &str = found[0]["message"].as_str().expect("text");
    assert!(
        message.contains(
            "The Dylint driver check could not be made: `cargo dylint --version` printed no readable version"
        ),
        "{message}"
    );
}

/// `--debug` says nothing about checking a package that printed no record.
#[test]
fn a_silent_run_prints_no_checked_note() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[]);
    let output: Run = run_on_machine(
        &fixture,
        &stub,
        Some("dylint-driver 6.3.0\n"),
        None,
        &["--debug", "my pkg"],
    );
    assert_eq!(output.status, 2, "{}", output.stderr);
    assert!(
        !output.stderr.contains("checked my pkg"),
        "a package nothing checked must not get a checked note: {}",
        output.stderr
    );
}

/// The compile flags and the offline posture reach the process.
#[test]
fn the_process_gets_the_flags_and_the_offline_posture() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[]);
    run(&fixture, &stub, &["my pkg"]);
    let calls: Vec<String> = stub.calls();
    let dylint: &String = calls
        .iter()
        .find(|call| return call.starts_with("dylint|"))
        .expect("a dylint call");
    assert!(
        dylint.contains("DYLINT_RUSTFLAGS=-W avoidable_closure -W unfulfilled_lint_expectations"),
        "{dylint}"
    );
    assert!(dylint.contains("CARGO_NET_OFFLINE=true"), "{dylint}");
    assert!(
        dylint.contains("RUSTUP_AUTO_INSTALL=0"),
        "the run may not install a toolchain: {dylint}"
    );
    assert!(dylint.contains("--path "), "{dylint}");
    assert!(
        dylint.contains(&format!("{}", fixture.path.join("lib").display())),
        "{dylint}"
    );
}

/// `--fix` and `--stdin` start no process.
#[test]
fn fix_and_stdin_start_no_process() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[]);
    assert_eq!(run(&fixture, &stub, &["--fix", "my pkg"]).status, 0);
    let mut command: Command = Command::new(BINARY);
    command
        .args(["--stdin", "--stdin-filename", "my pkg/src/lib.rs"])
        .current_dir(&fixture.path)
        .env("MONOCHROMATIC_LINT_CARGO", &stub.cargo)
        .stdin(Stdio::null());
    assert_eq!(command.output().expect("runs").status.code(), Some(0));
    assert!(stub.calls().is_empty());
}

/// A configuration without the rule starts no process.
#[test]
fn a_configuration_without_the_rule_starts_no_process() {
    let fixture: Fixture = Fixture::new();
    fixture.write(
        "monochromatic-lint.config.jsonc",
        r#"[{ "files": ["**/*.rs"], "rules": { "rust/max-lines": { "severity": "error" } } }]"#,
    );
    let stub = scenario(&[]);
    assert_eq!(run(&fixture, &stub, &["my pkg"]).status, 0);
    assert!(stub.calls().is_empty());
}

/// A selected rule without a library is a configuration error before anything runs.
#[test]
fn a_rule_without_a_library_exits_two_before_running_anything() {
    let fixture: Fixture = Fixture::new();
    fixture.write("monochromatic-lint.config.jsonc", r#"[{ "files": ["**/*.rs"], "rules": { "rust/avoidable-closure": { "severity": "warn" } } }]"#);
    let stub = scenario(&[]);
    let output: Run = run(&fixture, &stub, &["my pkg"]);
    assert_eq!(output.status, 2);
    assert!(
        output.stderr.contains("needs the option library"),
        "{}",
        output.stderr
    );
    assert!(stub.calls().is_empty());
}

/// The rule is listed,
/// takes no suppression directive,
/// and an empty library is refused.
#[test]
fn the_rule_is_listed_as_unsuppressible_with_a_library_option() {
    let fixture: Fixture = Fixture::new();
    let listing: Run = run_with(&fixture, None, &["--rules"]);
    let rule: Value = records(&listing.stdout)
        .into_iter()
        .find(|value| return value["id"] == CLOSURE_RULE)
        .expect("listed");
    assert_eq!(rule["suppressible"], false);
    assert_eq!(rule["options"].to_string(), r#"["library"]"#);
    fixture.write("monochromatic-lint.config.jsonc", r#"[{ "files": ["**/*.rs"], "rules": { "rust/avoidable-closure": { "severity": "warn", "library": "" } } }]"#);
    assert_eq!(run_with(&fixture, None, &["my pkg"]).status, 2);
}

/// `--debug` explains what was checked.
#[test]
fn debug_notes_name_the_checked_package() {
    let fixture: Fixture = Fixture::new();
    let stub = scenario(&[(
        "dylint.stdout",
        record("avoidable_closure", "src/lib.rs", 23).as_str(),
    )]);
    let output: Run = run(&fixture, &stub, &["--debug", "my pkg"]);
    assert!(
        output
            .stderr
            .contains("rust/avoidable-closure checked my pkg: 1 report(s)"),
        "{}",
        output.stderr
    );
}

/// Host-only:
/// the real tools over the real `package/wg/cli-quicker-exempt`,
/// compared with an `--all-targets` run of
/// the same library so that the absence of test findings is shown by a probe that could have found them.
#[test]
#[ignore = "needs cargo-dylint, the rustc-dev nightly and a warm cargo cache; run with `pants --no-pantsd export-codegen //package/linter/monochromatic-lint:test.host`"]
fn host_real_run_over_wg_quicker_exempt() {
    let root: PathBuf =
        std::fs::canonicalize(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.."))
            .expect("repository root");
    let package: PathBuf = root.join("package/wg/cli-quicker-exempt");
    let linted: Output = Command::new(BINARY)
        .arg("package/wg/cli-quicker-exempt")
        .current_dir(&root)
        .env_remove("MONOCHROMATIC_LINT_CARGO")
        .output()
        .expect("the executable runs");
    let stderr: String = String::from_utf8_lossy(&linted.stderr).into_owned();
    assert_eq!(linted.status.code(), Some(0), "{stderr}");
    let findings: Vec<Value> = records(&String::from_utf8(linted.stdout).expect("UTF-8"));
    for finding in &findings {
        assert!(
            !finding["message"]
                .as_str()
                .expect("text")
                .contains(" skipped "),
            "the package was skipped: {finding}"
        );
    }
    assert!(!findings.is_empty(), "the real lint reported nothing");
    for finding in &findings {
        assert_eq!(finding["code"], CLOSURE_RULE);
        let name: &str = finding["filename"].as_str().expect("text");
        assert!(
            !name.contains("_tests.rs") && !name.contains("/tests/"),
            "{name} is a test file"
        );
    }
    // Positive control: with every target compiled, the same library does report test code.
    let everything: Output = Command::new("cargo")
        .args(["dylint", "--path"])
        .arg(root.join("package/linter/monochromatic-lint-closure"))
        .arg("--manifest-path")
        .arg(package.join("Cargo.toml"))
        .args([
            "--",
            "--locked",
            "--all-targets",
            "--message-format",
            "json",
        ])
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("cargo dylint runs");
    let in_tests: bool = String::from_utf8_lossy(&everything.stdout).contains("_tests.rs");
    assert!(
        in_tests,
        "the --all-targets probe found no test finding, so it cannot show their absence"
    );
}

/// The unit-test scratch root,
/// shared with the library test build and placed in the build directory.
#[path = "../test_scratch.rs"]
mod test_scratch;
