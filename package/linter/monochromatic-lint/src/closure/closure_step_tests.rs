//! What:
//!  Controls of the closure step against a stub `cargo`.
//! Why:
//!  The step is where skip,
//! failure and findings are decided,
//! so each outcome is driven end to end with canned cargo answers:
//! no compiler,
//! nightly or network is involved.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a cold cache skips', () => expect(runClosureStepWith(plans, cwd, false, stub.cargo).skips).toEqual([...]));
//! ```

use super::{
    ClosureOutcome,
    run_closure_step_at,
    run_closure_step_at_with,
    run_closure_step_with,
};
use crate::closure::closure_findings::RULE;
use crate::run_failure::PROCESSING_FAILURE;
use crate::{
    closure::closure_driver::DriverSite,
    closure::closure_manifest::PREREQUISITES_FILE,
    closure::closure_shared::SHARED_UNAVAILABLE_PREFIX,
    closure::closure_stub_support::{
        Scenario,
        scenario,
        stub_cargo,
    },
    diagnostic::Severity,
    run_plan::FilePlan,
    run_test_support::{
        CONFIG,
        plan,
        write,
    },
    test_fs::Fixture,
};

/// The rule at warning level,
/// with the library next to the configuration.
const CONFIGURATION: &str = r#"[
  { "files": ["**/*.rs"], "rules": { "rust/avoidable-closure": { "severity": "warn", "library": "lib" } } }
]"#;

/// The source of the checked file,
/// with a closure starting at byte 23.
const SOURCE: &str = "fn a() -> bool {\n  run(|x| x)\n}\n";

/// One cargo record for `src/lib.rs`.
fn record(
    code: &str,
    start: u64,
) -> String {
    return format!(
        r#"{{"reason": "compiler-message", "message": {{"code": {{"code": "{code}", "explanation": null}}, "level": "warning", "message": "a closure", "spans": [{{"file_name": "src/lib.rs", "is_primary": true, "byte_start": {start}, "byte_end": {end}, "line_start": 2, "column_start": 7}}], "children": []}}}}"#,
        end = start + 7
    );
}

/// A fixture with the library,
/// a package whose directory has a space,
/// and the configuration.
fn fixture() -> Fixture {
    let fixture: Fixture = Fixture::new();
    write(&fixture.path, CONFIG, CONFIGURATION);
    write(&fixture.path, "lib/Cargo.toml", "[package]\n");
    write(&fixture.path, "my pkg/Cargo.toml", "[package]\n");
    write(&fixture.path, "my pkg/src/lib.rs", SOURCE);
    return fixture;
}

/// Plan the package's file.
fn plans(fixture: &Fixture) -> Vec<FilePlan> {
    return vec![plan(&fixture.path, "my pkg/src/lib.rs")];
}

/// Run the step with a scenario.
fn run(
    fixture: &Fixture,
    stub: &Scenario,
) -> ClosureOutcome {
    return run_closure_step_with(plans(fixture).as_slice(), &fixture.path, false, &stub.cargo);
}

/// The kinds of cargo call the stub saw,
/// in order.
fn kinds(stub: &Scenario) -> Vec<String> {
    let mut found: Vec<String> = Vec::<String>::new();
    for call in stub.calls() {
        found.push(String::from(call.split('|').next().unwrap_or("")));
    }
    return found;
}

/// A clean run produces no finding,
/// one note and the three calls in order.
#[test]
fn a_clean_package_is_checked_in_order() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[CHECKED]);
    let outcome = run(&fixture, &stub);
    assert!(outcome.findings.is_empty() && outcome.skips.is_empty());
    assert_eq!(kinds(&stub), vec!["dylint-version", "metadata", "dylint"]);
    assert!(
        outcome
            .notes
            .iter()
            .any(|note| return note.contains("checked my pkg")),
        "{:?}",
        outcome.notes
    );
}

/// A report becomes a finding at the byte position of the file,
/// with the configured severity.
#[test]
fn a_report_becomes_a_finding() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[(
        "dylint.stdout",
        format!("{}\n", record("avoidable_closure", 23)).as_str(),
    )]);
    let outcome = run(&fixture, &stub);
    assert_eq!(outcome.findings.len(), 1);
    let finding = &outcome.findings[0];
    assert_eq!(
        (finding.code.as_str(), finding.severity),
        (RULE, Severity::Warn)
    );
    assert_eq!(finding.filename, "my pkg/src/lib.rs");
    assert_eq!(
        (finding.labels[0].span.line, finding.labels[0].span.column),
        (2, 7)
    );
}

/// An expectation that suppressed nothing is reported like a closure.
#[test]
fn an_unfulfilled_expectation_is_reported() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[(
        "dylint.stdout",
        format!("{}\n", record("unfulfilled_lint_expectations", 23)).as_str(),
    )]);
    assert_eq!(run(&fixture, &stub).findings.len(), 1);
}

/// A cold cache skips with a warning finding at the package's manifest and runs nothing else.
/// The answer is cargo 1.102.0-nightly's own (`ae8f06eb4`),
/// captured from a real offline failure in a throwaway cargo home
/// (`doc/cargo-offline-failure-answers-2026-11-28/no-matching-package.stderr`,
/// line 1).
#[test]
fn a_cold_cache_skips_with_a_warning_finding() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[
        ("metadata.status", "101"),
        (
            "metadata.stderr",
            "error: no matching package named `libc` found\nlocation searched: crates.io index\n",
        ),
    ]);
    let outcome = run(&fixture, &stub);
    assert!(outcome.findings.is_empty());
    assert_eq!(outcome.skips.len(), 1);
    assert!(
        outcome.skips[0]
            .message
            .starts_with("rust/avoidable-closure skipped my pkg:"),
        "{:?}",
        outcome.skips
    );
    assert!(outcome.skips[0].message.contains("cargo fetch --locked"));
    assert_eq!(
        (
            outcome.skips[0].code.as_str(),
            outcome.skips[0].severity,
            outcome.skips[0].filename.as_str()
        ),
        (RULE, Severity::Warn, "my pkg/Cargo.toml")
    );
    // A package's own prerequisite is not a driver gap, so the run keeps the status a skip had.
    assert!(!outcome.skips[0].closure_driver_gap);
    assert_eq!(kinds(&stub), vec!["dylint-version", "metadata"]);
}

/// The sentence a check that could not be made carries is its own line,
///  so cargo's own tail is not joined by a full stop it already has,
///  nor by one after a caret line.
/// The two answers are the round's own captures
/// (`doc/cargo-offline-failure-answers-2026-11-28/stale-lock-file.stderr` and `manifest-parse-error.stderr`).
#[test]
fn an_unreadable_answer_ends_before_the_incompleteness_sentence() {
    let cases: [(&str, &str, &str); 2] = [
        (
            "a lockfile refusal, whose last line is cargo's remedy",
            "error: cannot update the lock file /w/my%20pkg/Cargo.lock because --locked was passed to prevent this\nhelp: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.\n",
            "use --offline instead.",
        ),
        (
            "a manifest error, whose last line is a caret line",
            "error: invalid float, expected `nan`\n --> Cargo.toml:3:11\n  |\n3 | version = not-a-version\n  |           ^^^^^^^^^^^^^\n",
            "^^^^^^^^^^^^^",
        ),
    ];
    for (label, answer, tail) in cases {
        let fixture: Fixture = fixture();
        let stub = scenario(&[("metadata.status", "101"), ("metadata.stderr", answer)]);
        let outcome = run(&fixture, &stub);
        assert_eq!(outcome.findings.len(), 1, "{label}");
        let message: &String = &outcome.findings[0].message;
        assert!(
            !message.contains(".."),
            "{label}: no doubled full stop: {message}"
        );
        assert!(
            !message.contains("^. The result"),
            "{label}: no full stop against a caret line: {message}"
        );
        assert!(
            message.contains(format!("{tail}\nThe result is incomplete").as_str()),
            "{label}: the sentence follows cargo's answer on its own line: {message}"
        );
    }
}

/// A missing prerequisite skips with the reason and never runs dylint.
#[test]
fn a_missing_prerequisite_skips() {
    let fixture: Fixture = fixture();
    write(
        &fixture.path,
        format!("my pkg/{PREREQUISITES_FILE}").as_str(),
        r#"{"executables": ["monochromatic-lint-absent-program"]}"#,
    );
    let stub = scenario(&[]);
    let outcome = run(&fixture, &stub);
    assert!(outcome.findings.is_empty());
    assert!(
        outcome.skips[0]
            .message
            .contains("monochromatic-lint-absent-program"),
        "{:?}",
        outcome.skips
    );
    // The package's own prerequisite keeps the run's status at `0`, so the skip carries no driver gap.
    assert!(!outcome.skips[0].closure_driver_gap);
    assert!(!kinds(&stub).contains(&String::from("dylint")));
}

/// An unknown prerequisite fails the run,
/// names the manifest and runs nothing.
#[test]
fn an_unknown_prerequisite_is_a_processing_failure() {
    let fixture: Fixture = fixture();
    write(
        &fixture.path,
        format!("my pkg/{PREREQUISITES_FILE}").as_str(),
        r#"{"shell": ["touch x"]}"#,
    );
    let stub = scenario(&[]);
    let outcome = run(&fixture, &stub);
    assert_eq!(outcome.findings.len(), 1);
    assert!(outcome.findings[0].processing_failure);
    assert_eq!(outcome.findings[0].filename, "my pkg/Cargo.toml");
    assert!(
        outcome.findings[0].message.contains("\"shell\""),
        "{}",
        outcome.findings[0].message
    );
    assert_eq!(kinds(&stub), vec!["dylint-version"]);
}

/// A library path without a Cargo.toml fails once and runs nothing.
#[test]
fn a_missing_library_is_a_processing_failure_and_runs_nothing() {
    let fixture: Fixture = fixture();
    std::fs::remove_file(fixture.path.join("lib/Cargo.toml")).expect("remove library manifest");
    let stub = scenario(&[]);
    let outcome = run(&fixture, &stub);
    assert_eq!(outcome.findings.len(), 1);
    assert!(outcome.findings[0].processing_failure);
    assert_eq!(outcome.findings[0].filename, CONFIG);
    // The refusal names the base the path is read from, so a reader of a `--config` run is not sent to the file's folder.
    for part in [
        "holds no Cargo.toml",
        "resolved against this configuration's base folder",
        "the working directory for `--config`",
    ] {
        assert!(
            outcome.findings[0].message.contains(part),
            "{part} missing in {}",
            outcome.findings[0].message
        );
    }
    assert!(stub.calls().is_empty());
}

/// A run that exits nonzero without a record is a processing failure quoting cargo's last messages.
#[test]
fn a_non_diagnostic_failure_is_a_processing_failure() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[
        ("dylint.status", "101"),
        (
            "dylint.stderr",
            "line one\nerror: could not find `cargo-dylint`\n",
        ),
    ]);
    let outcome = run(&fixture, &stub);
    assert_eq!(outcome.findings.len(), 1);
    let failure = &outcome.findings[0];
    assert!(failure.processing_failure && failure.severity == Severity::Error);
    assert_eq!(failure.filename, "my pkg/Cargo.toml");
    assert!(
        failure.message.contains("could not find `cargo-dylint`"),
        "{}",
        failure.message
    );
    assert!(
        failure.message.contains("incomplete"),
        "{}",
        failure.message
    );
}

/// A compiler error is quoted,
/// and the findings of the same run are kept beside the failure.
#[test]
fn a_compiler_error_is_quoted_and_findings_are_kept() {
    let fixture: Fixture = fixture();
    let error: &str = r#"{"reason": "compiler-message", "message": {"code": {"code": "E0425"}, "level": "error", "message": "cannot find value", "rendered": "error[E0425]: cannot find value `q`\n", "spans": [], "children": []}}"#;
    let stdout: String = format!("{}\n{error}\n", record("avoidable_closure", 23));
    let stub = scenario(&[("dylint.status", "101"), ("dylint.stdout", stdout.as_str())]);
    let outcome = run(&fixture, &stub);
    assert_eq!(outcome.findings.len(), 2);
    assert!(!outcome.findings[0].processing_failure);
    assert!(
        outcome.findings[1]
            .message
            .contains("cannot find value `q`"),
        "{}",
        outcome.findings[1].message
    );
}

/// A missing `cargo` skips every package,
/// with one warning finding per package.
#[test]
fn a_missing_cargo_skips_everything_with_one_warning_per_package() {
    let fixture: Fixture = fixture();
    let outcome = run_closure_step_with(
        plans(&fixture).as_slice(),
        &fixture.path,
        false,
        std::path::Path::new("/nonexistent/monochromatic-lint/cargo"),
    );
    assert!(outcome.findings.is_empty());
    assert_eq!(outcome.skips.len(), 1);
    assert!(
        outcome.skips[0]
            .message
            .starts_with("rust/avoidable-closure skipped my pkg:"),
        "{:?}",
        outcome.skips
    );
    // A `cargo` that is not on the machine is a machine-wide gap, and never a driver gap.
    assert!(!outcome.skips[0].closure_driver_gap);
}

/// A machine-wide gap names every package it skips,
/// so the report shows how much went unchecked.
#[test]
fn a_machine_wide_skip_names_each_package() {
    let fixture: Fixture = fixture();
    write(&fixture.path, "second/Cargo.toml", "[package]\n");
    write(&fixture.path, "second/src/lib.rs", SOURCE);
    let selected = vec![
        plan(&fixture.path, "second/src/lib.rs"),
        plan(&fixture.path, "my pkg/src/lib.rs"),
    ];
    let outcome = run_closure_step_with(
        selected.as_slice(),
        &fixture.path,
        false,
        std::path::Path::new("/nonexistent/monochromatic-lint/cargo"),
    );
    let mut files: Vec<&str> = Vec::<&str>::new();
    for skip in &outcome.skips {
        assert_eq!(skip.severity, Severity::Warn);
        assert!(
            !skip.closure_driver_gap,
            "a machine-wide gap is not a driver gap"
        );
        files.push(skip.filename.as_str());
    }
    files.sort_unstable();
    assert_eq!(files, vec!["my pkg/Cargo.toml", "second/Cargo.toml"]);
}

/// A `cargo` that says there is no such subcommand skips everything and runs no package,
///  the machine without cargo-dylint that the owner's decision of 2026-10-19 skips with a message.
#[test]
fn a_missing_dylint_skips_everything() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[
        ("dylint-version.status", "101"),
        (
            "dylint-version.stderr",
            "error: no such command: `dylint`\n",
        ),
    ]);
    let outcome = run(&fixture, &stub);
    assert!(
        outcome.skips[0].message.contains("cargo dylint --version"),
        "{:?}",
        outcome.skips
    );
    assert_eq!(kinds(&stub), vec!["dylint-version"]);
}

/// A `cargo` that starts and then exits 126 or 127 is a broken link or launcher (its real program is gone),
/// not a machine without cargo-dylint:
/// the run fails with what cargo printed instead of skipping the rule with exit 0.
#[test]
fn a_cargo_that_cannot_start_its_program_fails_the_run_instead_of_skipping() {
    for status in ["126", "127"] {
        let fixture: Fixture = fixture();
        let launcher_words: &str = "chromapm: could not start /gone/cargo-shadow: No such file or directory (os error 2)\nchromapm: cargo:demo is locked at 0.1.4 in this tree and its `current` link names 0.1.5, but no program named cargo-shadow was found under `current` or at the recorded path; run `chromapm install` in /tree to make this tree's links again\n";
        let stub = scenario(&[
            ("dylint-version.status", status),
            ("dylint-version.stderr", launcher_words),
        ]);
        let outcome = run(&fixture, &stub);
        assert!(
            outcome.skips.is_empty(),
            "no skip message hides the failure: {:?}",
            outcome.skips
        );
        assert_eq!(outcome.findings.len(), 1, "{:?}", outcome.findings);
        let message: &str = outcome.findings[0].message.as_str();
        assert!(
            message.contains(&format!("exited with {status}")),
            "{message}"
        );
        assert!(
            message.contains("could not start /gone/cargo-shadow"),
            "cargo's own words are quoted: {message}"
        );
        assert!(
            message.contains("`chromapm install` in /tree"),
            "the launcher's remedy is kept: {message}"
        );
        assert!(message.contains("instead of skipping"), "{message}");
        assert_eq!(kinds(&stub), vec!["dylint-version"], "no package ran");
    }
}

/// A tool that lags the lock fails `cargo dylint --version` in ways that are not 126 or 127,
///  and that failure must fail the run too:
///  skipping it exits 0 and a green run hides the stale install.
#[test]
fn a_stale_installed_cargo_fails_the_run_naming_the_install_command() {
    for status in ["1", "2", "101"] {
        let fixture: Fixture = fixture();
        let stub = scenario(&[
            ("dylint-version.status", status),
            (
                "dylint-version.stderr",
                "chromapm: this worktree locks cargo-shadow 0.1.5-alpha.3 but runs 0.1.5-alpha.1\n",
            ),
        ]);
        let outcome = run(&fixture, &stub);
        assert!(
            outcome.skips.is_empty(),
            "no skip message hides the failure: {:?}",
            outcome.skips
        );
        assert_eq!(outcome.findings.len(), 1, "{:?}", outcome.findings);
        let message: &str = outcome.findings[0].message.as_str();
        assert!(
            message.contains("chromapm: this worktree locks"),
            "{message}"
        );
        assert!(
            message.contains("pants --no-pantsd run //:chromapm.install"),
            "{message}"
        );
        assert!(message.contains("instead of skipping"), "{message}");
        assert_eq!(kinds(&stub), vec!["dylint-version"], "no package ran");
    }
}

/// `--fix` runs nothing.
#[test]
fn fix_mode_runs_nothing() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[]);
    let outcome =
        run_closure_step_with(plans(&fixture).as_slice(), &fixture.path, true, &stub.cargo);
    assert!(outcome.findings.is_empty() && outcome.skips.is_empty());
    assert!(outcome.notes[0].contains("--fix"));
    assert!(stub.calls().is_empty());
}

/// No selected package runs nothing,
/// not even the tool probe.
#[test]
fn no_package_runs_nothing() {
    let fixture: Fixture = Fixture::new();
    write(&fixture.path, CONFIG, CONFIGURATION);
    write(&fixture.path, "loose/script.rs", "");
    let stub = scenario(&[]);
    let selected = vec![plan(&fixture.path, "loose/script.rs")];
    let outcome = run_closure_step_with(selected.as_slice(), &fixture.path, false, &stub.cargo);
    assert!(outcome.findings.is_empty() && outcome.skips.is_empty());
    assert!(stub.calls().is_empty());
}

/// Two packages are checked independently:
/// a skip in one does not hide a finding in the other.
#[test]
fn packages_are_independent() {
    let fixture: Fixture = fixture();
    write(&fixture.path, "cold/Cargo.toml", "[package]\n");
    write(&fixture.path, "cold/src/lib.rs", SOURCE);
    let stub = scenario(&[
        ("metadata.cold.status", "101"),
        (
            "metadata.cold.stderr",
            "error: no matching package named `libc` found\nlocation searched: crates.io index\n",
        ),
        (
            "dylint.stdout",
            format!("{}\n", record("avoidable_closure", 23)).as_str(),
        ),
    ]);
    let selected = vec![
        plan(&fixture.path, "cold/src/lib.rs"),
        plan(&fixture.path, "my pkg/src/lib.rs"),
    ];
    let outcome = run_closure_step_with(selected.as_slice(), &fixture.path, false, &stub.cargo);
    assert_eq!(outcome.skips.len(), 1);
    assert!(
        outcome.skips[0].message.contains("cold"),
        "{:?}",
        outcome.skips
    );
    assert_eq!(outcome.findings.len(), 1);
    assert_eq!(outcome.findings[0].filename, "my pkg/src/lib.rs");
}

//region Dylint driver check

/// A `cargo-dylint` that prints its version,
/// so the driver check has a version to compare.
const VERSIONED: (&str, &str) = ("dylint-version.stdout", "cargo-dylint 6.3.0\n");

/// The one record a `cargo dylint` run leaves when it reached the compiler and finished.
/// `cargo check --message-format json` prints it even when every unit was already built,
/// which is why a run that prints no record at all never built this package.
/// Copied from the capture
/// `doc/closure-check-a-run-that-checked-nothing-2026-11-28/cargo-check/fresh-second-run.jsonl`,
/// line 2.
const CHECKED: (&str, &str) = (
    "dylint.stdout",
    "{\"reason\":\"build-finished\",\"success\":true}\n",
);

/// The answers that make the offline resolution of the throwaway driver crate fail.
const COLD_DRIVER: [(&str, &str); 2] = [
    ("metadata.dylint-driver-probe.status", "101"),
    (
        "metadata.dylint-driver-probe.stderr",
        "error: failed to select a version for the requirement `dylint_driver = \"=6.3.0\"`\n",
    ),
];

/// The facts of the machine for a stub `cargo`:
/// a `rustup` that names one toolchain,
/// and a driver directory and a scratch directory below the stub's scenario directory.
fn driver_site(
    stub: &Scenario,
    rustup: &Scenario,
) -> DriverSite {
    return DriverSite {
        rustup: rustup.cargo.clone(),
        drivers: Some(stub.directory.join("drivers")),
        scratch: Some(stub.directory.join("scratch")),
    };
}

/// A `rustup` stub that names the toolchain `nightly-fixture`.
fn toolchain_stub() -> Scenario {
    return scenario(&[("show.stdout", "nightly-fixture (default)\n")]);
}

/// Install a driver for the toolchain that reports the given version line.
fn install_driver(
    stub: &Scenario,
    version_line: &str,
) {
    let directory = stub.directory.join("drivers").join("nightly-fixture");
    std::fs::create_dir_all(&directory).expect("driver directory");
    std::fs::hard_link(stub_cargo(), directory.join("dylint-driver")).expect("driver link");
    std::fs::write(directory.join("-V.stdout"), version_line).expect("driver version");
}

/// Run the step with explicit machine facts.
fn run_at(
    fixture: &Fixture,
    stub: &Scenario,
    site: &DriverSite,
) -> ClosureOutcome {
    return run_closure_step_at(
        plans(fixture).as_slice(),
        &fixture.path,
        false,
        &stub.cargo,
        site,
    );
}

/// An outdated or absent driver with a cold cache skips the package with the warm command,
/// and neither the package's dependency probe nor the run starts.
#[test]
fn a_missing_driver_skips_with_the_warm_command() {
    let fixture: Fixture = fixture();
    let mut answers: Vec<(&str, &str)> = COLD_DRIVER.to_vec();
    answers.push(VERSIONED);
    let stub = scenario(answers.as_slice());
    let rustup = toolchain_stub();
    let outcome = run_at(&fixture, &stub, &driver_site(&stub, &rustup));
    assert!(outcome.findings.is_empty());
    assert_eq!(outcome.skips.len(), 1, "{:?}", outcome.skips);
    let message: &String = &outcome.skips[0].message;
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
    assert!(message.contains("is absent"), "{message}");
    assert!(message.ends_with('.'), "{message}");
    // What: the cause the run's status counts, carried on the finding and not in its words.
    // Why: the printed record is the one every skip printed, and the status reads this mark.
    assert!(outcome.skips[0].closure_driver_gap);
    assert_eq!(kinds(&stub), vec!["dylint-version", "metadata"]);
    assert!(
        stub.calls()[1].contains("driver-probe-"),
        "{:?}",
        stub.calls()
    );
}

/// A machine with no `rustup` cannot name a toolchain,
///  so no driver can exist there.
///  That makes the skip a driver gap,
///  which is the cause the run's status is keyed on,
///  and the message keeps the command that installs the tools.
#[test]
fn a_machine_without_rustup_is_a_driver_gap() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[VERSIONED]);
    let rustup = toolchain_stub();
    // What: the machine facts with a `rustup` that is not there.
    // Why: the driver check asks `rustup` first, so an absent program is the state this control stands in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absent = { ...driverSite(stub, rustup), rustup: '/nonexistent/monochromatic-lint/rustup' };
    // ```
    let absent: DriverSite = DriverSite {
        rustup: std::path::PathBuf::from("/nonexistent/monochromatic-lint/rustup"),
        ..driver_site(&stub, &rustup)
    };
    let outcome = run_at(&fixture, &stub, &absent);
    assert_eq!(outcome.skips.len(), 1, "{:?}", outcome.skips);
    let message: &String = &outcome.skips[0].message;
    assert!(
        message.contains("pants --no-pantsd run //:chromapm.install"),
        "{message}"
    );
    assert!(outcome.skips[0].closure_driver_gap);
}

/// A current driver is the control:
/// no resolution of the driver crate happens and the run goes ahead.
#[test]
fn a_current_driver_lets_the_package_run() {
    let fixture: Fixture = fixture();
    let mut answers: Vec<(&str, &str)> = COLD_DRIVER.to_vec();
    answers.push(VERSIONED);
    answers.push(CHECKED);
    let stub = scenario(answers.as_slice());
    install_driver(&stub, "dylint-driver 6.3.0\n");
    let rustup = toolchain_stub();
    let outcome = run_at(&fixture, &stub, &driver_site(&stub, &rustup));
    assert!(outcome.findings.is_empty() && outcome.skips.is_empty());
    assert_eq!(
        kinds(&stub),
        vec!["dylint-version", "metadata", "build", "dylint"]
    );
    assert!(
        !stub.calls()[1].contains("driver-probe-"),
        "{:?}",
        stub.calls()
    );
}

/// A stale driver is acceptable when the cargo cache resolves the pinned crate,
/// because `cargo dylint` then rebuilds it offline.
#[test]
fn a_stale_driver_with_a_warm_cache_lets_the_package_run() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[VERSIONED, CHECKED]);
    install_driver(&stub, "dylint-driver 6.2.0\n");
    let rustup = toolchain_stub();
    let outcome = run_at(&fixture, &stub, &driver_site(&stub, &rustup));
    assert!(outcome.findings.is_empty() && outcome.skips.is_empty());
    assert_eq!(
        kinds(&stub),
        vec![
            "dylint-version",
            "metadata",
            "metadata",
            "build",
            "dylint",
            "dylint"
        ]
    );
    assert!(
        stub.calls()[1].contains("driver-probe-"),
        "{:?}",
        stub.calls()
    );
}

/// A stale driver is built once for every package of one run.
/// Why:
///  `cargo-dylint` builds a driver before it copies it,
///  so concurrent runs on a new compiler each built one;
///  the second version check inside the per-compiler lock sees the first build
///  and later packages of the run never warm it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a stale driver is built once for the packages of one run', () => { ... });
/// ```
#[test]
fn a_stale_driver_is_built_once_for_the_packages_of_one_run() {
    let fixture: Fixture = fixture();
    write(&fixture.path, "second/Cargo.toml", "[package]\n");
    write(&fixture.path, "second/src/lib.rs", SOURCE);
    let stub = scenario(&[VERSIONED, CHECKED]);
    let driver: std::path::PathBuf = stub
        .directory
        .join("drivers")
        .join("nightly-fixture")
        .join("dylint-driver");
    write(
        &stub.directory,
        "warm-driver.path",
        driver.to_string_lossy().as_ref(),
    );
    write(
        &stub.directory,
        "warm-driver.version",
        "dylint-driver 6.3.0\n",
    );
    install_driver(&stub, "dylint-driver 6.2.0\n");
    let rustup = toolchain_stub();
    let selected = vec![
        plan(&fixture.path, "my pkg/src/lib.rs"),
        plan(&fixture.path, "second/src/lib.rs"),
    ];
    let outcome = run_closure_step_at(
        selected.as_slice(),
        &fixture.path,
        false,
        &stub.cargo,
        &driver_site(&stub, &rustup),
    );
    assert!(outcome.findings.is_empty() && outcome.skips.is_empty());
    let mut warm_calls: usize = 0;
    for call in stub.calls() {
        if call.starts_with("dylint|") && call.contains(" --help") {
            warm_calls += 1;
        }
    }
    assert_eq!(warm_calls, 1, "{:?}", stub.calls());
}

/// A version that cannot be read,
/// or facts that cannot be found,
/// do not skip anything:
/// the check is noted for `--debug` and the run decides.
#[test]
fn a_driver_check_that_cannot_be_made_is_a_note_and_the_run_proceeds() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[CHECKED]);
    let rustup = toolchain_stub();
    let outcome = run_at(&fixture, &stub, &driver_site(&stub, &rustup));
    assert!(outcome.skips.is_empty());
    assert!(outcome.findings.is_empty(), "{:?}", outcome.findings);
    assert!(
        outcome
            .notes
            .iter()
            .any(|note| return note.contains("printed no readable version")),
        "{:?}",
        outcome.notes
    );
    assert_eq!(kinds(&stub), vec!["dylint-version", "metadata", "dylint"]);
    let located = scenario(&[VERSIONED, CHECKED]);
    let unlocated: DriverSite = DriverSite {
        drivers: None,
        ..driver_site(&located, &rustup)
    };
    let second = run_at(&fixture, &located, &unlocated);
    assert!(second.skips.is_empty());
    assert!(second.findings.is_empty(), "{:?}", second.findings);
    assert!(
        second
            .notes
            .iter()
            .any(|note| return note.contains("did not run: no driver directory")),
        "{:?}",
        second.notes
    );
    assert!(kinds(&located).contains(&String::from("dylint")));
}

/// A run that exited successfully without printing one record is a failure:
/// the compiler never saw the package,
/// so a run without findings would say nothing about its closures.
#[test]
fn a_run_that_printed_no_record_is_a_processing_failure() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[VERSIONED]);
    install_driver(&stub, "dylint-driver 6.3.0\n");
    let rustup = toolchain_stub();
    let outcome = run_at(&fixture, &stub, &driver_site(&stub, &rustup));
    assert!(outcome.skips.is_empty());
    assert_eq!(outcome.findings.len(), 1, "{:?}", outcome.findings);
    let finding = &outcome.findings[0];
    assert_eq!(
        (finding.code.as_str(), finding.severity),
        (PROCESSING_FAILURE, Severity::Error)
    );
    assert_eq!(finding.filename, "my pkg/Cargo.toml");
    assert!(
        finding.message.contains("could not check my pkg"),
        "{}",
        finding.message
    );
    assert!(
        finding.message.contains("printed none of cargo's records"),
        "{}",
        finding.message
    );
    assert!(
        finding
            .message
            .ends_with("The end of cargo's messages was:\nnone"),
        "{}",
        finding.message
    );
    assert_eq!(
        kinds(&stub),
        vec!["dylint-version", "metadata", "build", "dylint"]
    );
}

/// The answer the installed `rustup show active-toolchain` gives in a directory whose toolchain file
/// names a toolchain the machine has not installed,
/// with `RUSTUP_AUTO_INSTALL=0`.
/// Copied from the capture
/// `doc/closure-check-a-run-that-checked-nothing-2026-11-28/arm-a-before/active-toolchain.txt`,
/// line 1.
const TOOLCHAIN_NOT_INSTALLED: &str = "error: override toolchain 'nightly-2026-11-21-x86_64-unknown-linux-gnu' is not installed: the toolchain file at '/work/repo/lint-closure/rust-toolchain.toml' specifies an uninstalled toolchain\n";

/// The toolchain a library's own directory selects but this machine lacks is a missing prerequisite,
/// so the packages of that library are skipped with the command that installs it,
/// and `cargo dylint` never runs.
#[test]
fn a_toolchain_that_is_not_installed_skips_the_library() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[VERSIONED, CHECKED]);
    let refused = scenario(&[
        ("show.status", "1"),
        ("show.stderr", TOOLCHAIN_NOT_INSTALLED),
    ]);
    let outcome = run_at(&fixture, &stub, &driver_site(&stub, &refused));
    assert!(outcome.findings.is_empty(), "{:?}", outcome.findings);
    assert_eq!(outcome.skips.len(), 1, "{:?}", outcome.skips);
    let message: &String = &outcome.skips[0].message;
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
    // No driver can exist for a toolchain this machine has not installed, so this is a driver gap.
    assert!(outcome.skips[0].closure_driver_gap);
    assert_eq!(kinds(&stub), vec!["dylint-version"]);
}

/// A `rustup` answer that does not say a toolchain is not installed is not a skip:
/// the package runs,
/// and a run that printed no record is a failure that quotes `rustup`'s answer,
/// which is the status the record keeps for a cause that is not a missing prerequisite.
#[test]
fn a_rustup_answer_that_names_no_toolchain_and_a_silent_run_is_a_failure() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[VERSIONED]);
    let failed = scenario(&[
        ("show.status", "1"),
        ("show.stderr", "error: no active toolchain\n"),
    ]);
    let outcome = run_at(&fixture, &stub, &driver_site(&stub, &failed));
    assert!(outcome.skips.is_empty(), "{:?}", outcome.skips);
    assert_eq!(outcome.findings.len(), 1, "{:?}", outcome.findings);
    let finding = &outcome.findings[0];
    assert_eq!(
        (finding.code.as_str(), finding.filename.as_str()),
        (PROCESSING_FAILURE, "my pkg/Cargo.toml")
    );
    assert!(
        finding.message.contains("error: no active toolchain"),
        "{}",
        finding.message
    );
    assert!(
        !finding.message.contains("`rustup toolchain install`"),
        "a cause that is not an uninstalled toolchain offers no install command: {}",
        finding.message
    );
    assert_eq!(kinds(&stub), vec!["dylint-version", "metadata", "dylint"]);
}

/// An unreadable `cargo dylint --version` fails a package the run then leaves unchecked,
/// and the failure names that cause.
#[test]
fn a_run_that_printed_nothing_names_the_driver_check() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[]);
    let rustup = toolchain_stub();
    let outcome = run_at(&fixture, &stub, &driver_site(&stub, &rustup));
    assert!(outcome.skips.is_empty(), "{:?}", outcome.skips);
    assert_eq!(outcome.findings.len(), 1, "{:?}", outcome.findings);
    let message: &String = &outcome.findings[0].message;
    assert!(
        message.contains("The Dylint driver check could not be made: `cargo dylint --version` printed no readable version"),
        "{message}"
    );
    assert!(
        outcome
            .notes
            .iter()
            .any(|note| return note.contains("printed no readable version")),
        "{:?}",
        outcome.notes
    );
}

/// A package whose run printed no record is not a package that was checked:
/// the `--debug` note about the check is written only for a run that reached the compiler.
#[test]
fn a_silent_run_prints_no_checked_note() {
    let silent: Fixture = fixture();
    let stub = scenario(&[VERSIONED]);
    install_driver(&stub, "dylint-driver 6.3.0\n");
    let rustup = toolchain_stub();
    let outcome = run_at(&silent, &stub, &driver_site(&stub, &rustup));
    assert_eq!(outcome.findings.len(), 1, "{:?}", outcome.findings);
    assert!(
        !outcome
            .notes
            .iter()
            .any(|note| return note.contains("checked my pkg")),
        "nothing was checked, so no note may say it was: {:?}",
        outcome.notes
    );
    let checked: Fixture = fixture();
    let reaching = scenario(&[VERSIONED, CHECKED]);
    install_driver(&reaching, "dylint-driver 6.3.0\n");
    let control = run_at(&checked, &reaching, &driver_site(&reaching, &rustup));
    assert!(
        control
            .notes
            .iter()
            .any(|note| return note.contains("checked my pkg: 0 report(s)")),
        "the control reaches the compiler and keeps its note: {:?}",
        control.notes
    );
}

/// A cache directory that is not known is not a missing prerequisite:
/// the packages are run,
/// and one that prints no record is a failure that names that cause.
#[test]
fn a_missing_cache_directory_and_a_silent_run_is_a_failure() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[VERSIONED]);
    let rustup = toolchain_stub();
    let no_cache: DriverSite = DriverSite {
        scratch: None,
        ..driver_site(&stub, &rustup)
    };
    let outcome = run_at(&fixture, &stub, &no_cache);
    assert!(outcome.skips.is_empty());
    assert_eq!(outcome.findings.len(), 1, "{:?}", outcome.findings);
    let finding = &outcome.findings[0];
    assert_eq!(
        (finding.code.as_str(), finding.filename.as_str()),
        (PROCESSING_FAILURE, "my pkg/Cargo.toml")
    );
    assert!(
        finding.message.contains("no cache directory is known"),
        "{}",
        finding.message
    );
    assert_eq!(kinds(&stub), vec!["dylint-version", "metadata", "dylint"]);
}

/// An unavailable shared cache falls back to the old `--path` way,
///  says so once for the whole run,
///  and keeps every finding and status the package's check had.
/// Why:
///  The shared place is an optimization only;
///  a cache that cannot be made must never fail or duplicate the note per package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('no writable cache leads to the old way with one sentence', () => { ... });
/// ```
#[test]
fn an_unwritable_shared_cache_falls_back_to_the_old_way_with_one_sentence() {
    let fixture: Fixture = fixture();
    write(&fixture.path, "second/Cargo.toml", "[package]\n");
    write(&fixture.path, "second/src/lib.rs", SOURCE);
    let stub = scenario(&[VERSIONED, CHECKED]);
    install_driver(&stub, "dylint-driver 6.3.0\n");
    let rustup = toolchain_stub();
    let blocked: std::path::PathBuf = stub.directory.join("not-a-folder");
    std::fs::write(&blocked, "a file where the cache root would be\n")
        .expect("the blocked cache path is a file");
    let site = DriverSite {
        scratch: Some(blocked),
        ..driver_site(&stub, &rustup)
    };
    let selected = vec![
        plan(&fixture.path, "my pkg/src/lib.rs"),
        plan(&fixture.path, "second/src/lib.rs"),
    ];
    let outcome = run_closure_step_at(
        selected.as_slice(),
        &fixture.path,
        false,
        &stub.cargo,
        &site,
    );
    assert!(
        outcome.findings.is_empty() && outcome.skips.is_empty(),
        "{:?} {:?}",
        outcome.findings,
        outcome.skips
    );
    let mut sentences: usize = 0;
    for note in &outcome.notes {
        if note.starts_with(SHARED_UNAVAILABLE_PREFIX) {
            sentences += 1;
        }
    }
    assert_eq!(sentences, 1, "{:?}", outcome.notes);
    let mut dylint_calls: usize = 0;
    for call in stub.calls() {
        if call.starts_with("dylint|") {
            dylint_calls += 1;
            assert!(call.contains("--path "), "{call}");
            assert!(!call.contains("--lib-path "), "{call}");
        }
    }
    assert_eq!(dylint_calls, 2, "{:?}", stub.calls());
}

//endregion

//region The compiler check

/// A compiler that exists and cannot answer is a check that could not be made,
/// so the package is still run and a run that prints no record names that cause.
/// The refusal is rustup 1.29.3's own (`src/errors.rs`,
/// `ToolchainNotInstalled`,
/// whose active-toolchain arm prints the help line).
#[test]
fn a_compiler_that_cannot_answer_is_named_by_a_run_that_prints_no_record() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[VERSIONED]);
    install_driver(&stub, "dylint-driver 6.3.0\n");
    let rustup = toolchain_stub();
    let compiler = scenario(&[
        ("sysroot.status", "1"),
        (
            "sysroot.stderr",
            "error: toolchain 'nightly-fixture' is not installed\nhelp: run `rustup toolchain install` to install it\n",
        ),
    ]);
    let outcome = run_closure_step_at_with(
        plans(&fixture).as_slice(),
        &fixture.path,
        false,
        &stub.cargo,
        &driver_site(&stub, &rustup),
        Some(compiler.cargo.as_path()),
    );
    assert_eq!(outcome.findings.len(), 1, "{:?}", outcome.findings);
    let message: &String = &outcome.findings[0].message;
    assert!(
        message.contains("The compiler check could not be made:"),
        "{message}"
    );
    assert!(
        message.contains("help: run `rustup toolchain install` to install it"),
        "the remedy the compiler printed is kept: {message}"
    );
    assert!(
        outcome
            .notes
            .iter()
            .any(|note| return note.contains("the compiler check did not run")),
        "{:?}",
        outcome.notes
    );
    assert_eq!(
        kinds(&stub),
        vec!["dylint-version", "metadata", "build", "dylint"]
    );
}

/// A replacement `cargo` stands for the whole toolchain,
/// so no compiler is asked and the package is checked as the machine's toolchain would.
#[test]
fn a_replacement_cargo_leaves_the_compiler_unasked() {
    let fixture: Fixture = fixture();
    let stub = scenario(&[VERSIONED, CHECKED]);
    install_driver(&stub, "dylint-driver 6.3.0\n");
    let rustup = toolchain_stub();
    let outcome = run_closure_step_at(
        plans(&fixture).as_slice(),
        &fixture.path,
        false,
        &stub.cargo,
        &driver_site(&stub, &rustup),
    );
    assert!(outcome.findings.is_empty() && outcome.skips.is_empty());
    assert_eq!(
        kinds(&stub),
        vec!["dylint-version", "metadata", "build", "dylint"]
    );
}

//endregion
