//! What:
//!  Controls of the processes the closure check starts.
//! Why:
//!  The arguments and variables are the whole interface to cargo,
//! so the exact vector,
//! the offline posture,
//! the flags
//!  and the failure of each probe are checked against a stub that records what it receives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('dylint arguments', () => { runDylint(stub, lib, manifest, setup); expect(stub.calls()).toEqual([...]); });
//! ```

use super::{
    CARGO_VARIABLE,
    CompilerCheck,
    DYLINT_FLAGS,
    Dependencies,
    ProbeFailure,
    RUSTUP_INSTALLS_NOTHING,
    cargo_program,
    compiler_check,
    dependencies_missing,
    dylint_probe,
    run_dylint,
    rustc_dev_missing,
    rustc_dev_missing_in,
};
use crate::{
    closure_probe::PackageSetup,
    closure_stub_support::scenario,
    test_fs::Fixture,
};
use std::path::{
    Path,
    PathBuf,
};

/// The default program is `cargo`,
/// and the variable's name is the documented one.
#[test]
fn the_variable_is_documented_and_the_default_is_cargo() {
    assert_eq!(CARGO_VARIABLE, "MONOCHROMATIC_LINT_CARGO");
    if std::env::var_os(CARGO_VARIABLE).is_none() {
        assert_eq!(cargo_program(), PathBuf::from("cargo"));
    }
}

/// A working `cargo dylint --version` passes and returns its line,
/// a failing one and a missing program are reasons to skip.
#[test]
fn dylint_availability_has_three_outcomes() {
    let working = scenario(&[("dylint-version.stdout", "cargo-dylint 6.3.0\n")]);
    assert_eq!(
        dylint_probe(&working.cargo),
        Ok(String::from("cargo-dylint 6.3.0\n"))
    );
    assert_eq!(
        working.calls(),
        vec![String::from(
            "dylint-version|dylint --version| RUSTUP_AUTO_INSTALL=0"
        )]
    );
    let broken = scenario(&[("dylint-version.status", "101")]);
    assert!(
        dylint_probe(&broken.cargo)
            .expect_err("a reason")
            .reason()
            .contains("cargo dylint --version")
    );
    let no_subcommand = scenario(&[
        ("dylint-version.status", "101"),
        (
            "dylint-version.stderr",
            "error: no such command: `dylint`\n\n\tView all installed commands with `cargo --list`\n",
        ),
    ]);
    assert!(
        matches!(
            dylint_probe(&no_subcommand.cargo),
            Err(ProbeFailure::Absent(_))
        ),
        "cargo's own words for an unknown subcommand are the only absence"
    );
    let missing =
        dylint_probe(Path::new("/nonexistent/monochromatic-lint/cargo")).expect_err("a reason");
    assert!(matches!(missing, ProbeFailure::Absent(_)), "{missing:?}");
    assert!(
        missing.reason().contains("cargo does not run"),
        "{missing:?}"
    );
}

/// A `cargo` that starts and exits 126 or 127 is broken,
/// not absent,
/// and so is any other failure that does not say there is no such subcommand:
/// a stale installed tool answers like that,
/// and the failure names `mise run toolchain:install`.
#[test]
fn a_cargo_that_fails_without_saying_no_such_command_is_broken() {
    for status in ["126", "127"] {
        let stub = scenario(&[
            ("dylint-version.status", status),
            ("dylint-version.stderr", "its own words\n"),
        ]);
        let failure = dylint_probe(&stub.cargo).expect_err("a failure");
        assert!(
            matches!(failure, ProbeFailure::Broken(_)),
            "{status}: {failure:?}"
        );
        assert!(
            failure.reason().contains(&format!("exited with {status}")),
            "{failure:?}"
        );
        assert!(failure.reason().contains("its own words"), "{failure:?}");
        assert!(
            failure.reason().contains("mise run toolchain:install"),
            "{failure:?}"
        );
    }
    for status in ["1", "2", "101", "255"] {
        let stale = scenario(&[
            ("dylint-version.status", status),
            ("dylint-version.stderr", "its own words\n"),
        ]);
        let failure = dylint_probe(&stale.cargo).expect_err("a failure");
        assert!(
            matches!(failure, ProbeFailure::Broken(_)),
            "{status}: {failure:?}"
        );
        assert!(failure.reason().contains("its own words"), "{failure:?}");
        assert!(
            failure.reason().contains("mise run toolchain:install"),
            "{status}: {failure:?}"
        );
    }
}

/// A cold registry names the directory and the fetch command,
/// and runs offline and locked.
/// The answer is cargo 1.102.0-nightly's own (`ede6cefea`),
/// captured from a real offline failure in a throwaway cargo home
/// (`doc/cargo-offline-failure-answers-2026-11-28/no-matching-package.stderr`,
/// line 1).
#[test]
fn a_cold_cache_names_the_fetch_command_and_the_directory() {
    let stub = scenario(&[
        ("metadata.status", "101"),
        (
            "metadata.stderr",
            "error: no matching package named `libc` found\nlocation searched: crates.io index\nrequired by package `no-index v0.1.0 (/w/no-index)`\n",
        ),
    ]);
    let manifest: PathBuf = stub.directory.join("pkg with space").join("Cargo.toml");
    let Dependencies::Cold(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a crate the offline index lacks is a cold cache");
    };
    assert!(reason.contains("cargo fetch --locked"), "{reason}");
    assert!(reason.contains("pkg with space"), "{reason}");
    assert!(
        reason.contains("no matching package named `libc` found"),
        "{reason}"
    );
    assert!(
        !reason.contains("location searched"),
        "only the first line of cargo's message is quoted"
    );
    let calls: Vec<String> = stub.calls();
    assert_eq!(calls.len(), 1);
    assert!(
        calls[0].starts_with(
            "metadata|metadata --offline --locked --format-version 1 --manifest-path "
        ),
        "{}",
        calls[0]
    );
    assert!(
        calls[0].contains("pkg with space/Cargo.toml"),
        "{}",
        calls[0]
    );
}

/// A failure that names no missing crate is a check that could not be made:
/// a stale lockfile and a manifest cargo cannot parse each keep their own words,
/// and neither is offered the fetch command,
/// which changes nothing about them.
/// Both answers are cargo 1.102.0-nightly's own (`ede6cefea`),
/// captured from real offline failures in a throwaway cargo home
/// (`doc/cargo-offline-failure-answers-2026-11-28/stale-lock-file.stderr`,
/// and `manifest-parse-error.stderr`,
/// each line 1).
#[test]
fn a_failure_that_names_no_missing_crate_is_a_check_that_could_not_be_made() {
    let cases: [(&str, &str); 2] = [
        (
            "stale lockfile",
            "error: cannot update the lock file /w/stale/Cargo.lock because --locked was passed to prevent this\nhelp: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.\n",
        ),
        (
            "manifest parse error",
            "error: invalid float, expected `nan`\n --> /w/manifest/Cargo.toml:3:11\n",
        ),
    ];
    for (label, answer) in cases {
        let stub = scenario(&[("metadata.status", "101"), ("metadata.stderr", answer)]);
        let manifest: PathBuf = stub.directory.join("Cargo.toml");
        let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
            panic!("{label}: a failure that names no missing crate must not skip");
        };
        let first: &str = answer.lines().next().expect("a first line");
        assert!(
            reason.contains(first.trim_start_matches("error: ")),
            "{label}: {reason}"
        );
        assert!(
            !reason.contains("cargo fetch --locked"),
            "{label}: fetching cannot fix this: {reason}"
        );
        assert!(
            !reason.contains("help:"),
            "{label}: only the first line of cargo's message is quoted: {reason}"
        );
    }
}

/// A warm cache passes.
#[test]
fn a_warm_cache_passes() {
    let stub = scenario(&[]);
    assert_eq!(
        dependencies_missing(&stub.cargo, &stub.directory.join("Cargo.toml")),
        Dependencies::Warm
    );
}

/// A missing program is a check that could not be made,
/// not a panic,
/// and not a fetch that fills a cache.
#[test]
fn a_missing_cargo_is_a_reason_for_the_cache_probe() {
    let answer = dependencies_missing(
        Path::new("/nonexistent/monochromatic-lint/cargo"),
        Path::new("/x/Cargo.toml"),
    );
    let Dependencies::Unreadable(reason) = answer else {
        panic!("a cargo that does not run is no cold cache");
    };
    assert!(reason.contains("cargo does not run"), "{reason}");
}

/// The dependency probe tells `rustup` not to install a toolchain.
/// Without that line the stand-in refuses the call,
/// because a proxy that is not told installs the toolchain the directory's file names.
#[test]
fn the_dependency_probe_tells_rustup_not_to_install() {
    let stub = scenario(&[]);
    dependencies_missing(&stub.cargo, &stub.directory.join("Cargo.toml"));
    let calls: Vec<String> = stub.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(
        calls[0].ends_with("| RUSTUP_AUTO_INSTALL=0"),
        "the probe tells cargo not to install a toolchain: {}",
        calls[0]
    );
}

/// The `cargo dylint --version` probe tells `rustup` not to install a toolchain.
#[test]
fn the_version_probe_tells_rustup_not_to_install() {
    let stub = scenario(&[("dylint-version.stdout", "cargo-dylint 6.3.0\n")]);
    dylint_probe(&stub.cargo).expect("the version");
    let calls: Vec<String> = stub.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(
        calls[0].ends_with("| RUSTUP_AUTO_INSTALL=0"),
        "the probe tells cargo not to install a toolchain: {}",
        calls[0]
    );
}

/// The dylint run has the exact argument vector,
/// offline posture,
/// toolchain-install posture and lint flags,
/// the setup is appended,
/// and the rest of the environment is inherited unchanged.
#[test]
fn the_dylint_run_has_the_documented_arguments_and_environment() {
    let stub = scenario(&[
        ("dylint.stdout", "{\"reason\":\"build-finished\"}\n"),
        ("dylint.stderr", "progress\n"),
    ]);
    let setup: PackageSetup = PackageSetup {
        environment: vec![(
            String::from("STUB_MARKER"),
            String::from("a value with spaces"),
        )],
        arguments: vec![
            String::from("--target"),
            String::from("aarch64-linux-android"),
        ],
    };
    let library: PathBuf = stub.directory.join("lib dir");
    let manifest: PathBuf = stub.directory.join("pkg dir").join("Cargo.toml");
    let run = run_dylint(&stub.cargo, &library, &manifest, &setup).expect("starts");
    assert!(run.success);
    assert_eq!(run.stdout, b"{\"reason\":\"build-finished\"}\n");
    assert_eq!(run.stderr, "progress\n");
    let expected: String = format!(
        "dylint|dylint --path {} --manifest-path {} -- --locked --message-format json --target aarch64-linux-android| DYLINT_RUSTFLAGS={DYLINT_FLAGS} CARGO_NET_OFFLINE=true {RUSTUP_INSTALLS_NOTHING}=0{} STUB_MARKER=a value with spaces",
        library.display(),
        manifest.display(),
        inherited_environment()
    );
    assert_eq!(stub.calls(), vec![expected]);
}

/// What:
///  This test process's values for the two variables the stub observes that no setup here sets,
///  in the order the stub logs them.
/// Why:
///  The run overrides `DYLINT_RUSTFLAGS` and `CARGO_NET_OFFLINE`,
///  appends the setup and hands every other variable on unchanged,
///  so an inherited value reaches the child cargo,
/// and the harness decides which of them exist:
///  mise's `cargo-shadow` sets `CARGO_BUILD_BUILD_DIR` for its child,
///  a plain `cargo` does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inheritedEnvironment(): string;
/// ```
fn inherited_environment() -> String {
    let mut text: String = String::new();
    for name in ["CARGO_BUILD_BUILD_DIR", "QMAKE"] {
        if let Ok(value) = std::env::var(name) {
            text.push_str(format!(" {name}={value}").as_str());
        }
    }
    return text;
}

/// The run does not use `--all-targets`,
/// so tests,
/// examples and benchmarks are not compiled.
#[test]
fn the_dylint_run_does_not_ask_for_all_targets() {
    let stub = scenario(&[]);
    run_dylint(
        &stub.cargo,
        Path::new("/lib"),
        Path::new("/p/Cargo.toml"),
        &PackageSetup::default(),
    )
    .expect("starts");
    assert!(!stub.calls()[0].contains("--all-targets"));
    assert!(!stub.calls()[0].contains("--tests"));
}

/// A failing run reports its status and still returns what it printed.
#[test]
fn a_failing_run_is_returned_with_its_status() {
    let stub = scenario(&[("dylint.status", "3"), ("dylint.stderr", "boom\n")]);
    let run = run_dylint(
        &stub.cargo,
        Path::new("/lib"),
        Path::new("/p/Cargo.toml"),
        &PackageSetup::default(),
    )
    .expect("starts");
    assert!(!run.success);
    assert!(run.status.contains('3'), "{}", run.status);
    assert_eq!(run.stderr, "boom\n");
}

/// A program that does not start is an error with a reason.
#[test]
fn a_program_that_does_not_start_is_an_error() {
    let error = run_dylint(
        Path::new("/nonexistent/monochromatic-lint/cargo"),
        Path::new("/lib"),
        Path::new("/p/Cargo.toml"),
        &PackageSetup::default(),
    )
    .expect_err("no program");
    assert!(error.contains("does not start"), "{error}");
}

/// The compiler check looks for `librustc_middle-*` in any target's library directory.
#[test]
fn rustc_dev_is_recognized_by_its_library_files() {
    let fixture: Fixture = Fixture::new();
    let sysroot: PathBuf = fixture.path.join("sysroot with space");
    assert!(
        rustc_dev_missing_in(&sysroot)
            .expect("no rustlib")
            .contains("cannot be read")
    );
    let library: PathBuf = sysroot
        .join("lib")
        .join("rustlib")
        .join("x86_64-unknown-linux-gnu")
        .join("lib");
    std::fs::create_dir_all(&library).expect("library directory");
    std::fs::create_dir_all(sysroot.join("lib").join("rustlib").join("etc"))
        .expect("a target without a lib directory");
    std::fs::write(library.join("libstd-1234.rlib"), "").expect("std only");
    assert!(
        rustc_dev_missing_in(&sysroot)
            .expect("missing")
            .contains("rustc-dev")
    );
    std::fs::write(library.join("librustc_middle-abcd.rmeta"), "").expect("rustc-dev file");
    assert_eq!(rustc_dev_missing_in(&sysroot), None);
}

/// A replacement `cargo` stands for the whole toolchain,
/// so the compiler of the machine is not inspected for it.
#[test]
fn a_replacement_cargo_is_not_asked_about_the_machine_compiler() {
    assert_eq!(
        rustc_dev_missing(Path::new("/some/stub/cargo")),
        CompilerCheck::Ready
    );
    assert_eq!(
        rustc_dev_missing(Path::new("cargo-nightly")),
        CompilerCheck::Ready
    );
}

/// A sysroot whose libraries hold `librustc_middle` is ready,
/// and the compiler is told not to install a toolchain.
/// Without that line the stand-in refuses the call,
/// because a proxy that is not told installs the toolchain the directory's file names.
#[test]
fn the_compiler_probe_tells_rustup_not_to_install() {
    let fixture: Fixture = Fixture::new();
    let sysroot: PathBuf = fixture.path.join("sysroot");
    let library: PathBuf = sysroot
        .join("lib")
        .join("rustlib")
        .join("x86_64-unknown-linux-gnu")
        .join("lib");
    std::fs::create_dir_all(&library).expect("library directory");
    std::fs::write(library.join("librustc_middle-abcd.rmeta"), "").expect("rustc-dev file");
    let stub = scenario(&[(
        "sysroot.stdout",
        format!("{}\n", sysroot.display()).as_str(),
    )]);
    assert_eq!(
        compiler_check(Path::new("cargo"), &stub.cargo),
        CompilerCheck::Ready
    );
    let calls: Vec<String> = stub.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0], "sysroot|--print sysroot| RUSTUP_AUTO_INSTALL=0");
}

/// A compiler that fails,
/// or exits `0` saying nothing,
/// is a check that could not be made,
/// and its own words are quoted.
#[test]
fn a_compiler_that_cannot_answer_is_a_check_that_could_not_be_made() {
    let failed = scenario(&[
        ("sysroot.status", "1"),
        (
            "sysroot.stderr",
            "error: the compiler's sysroot cannot be read\n",
        ),
    ]);
    let CompilerCheck::Unreadable(reason) = compiler_check(Path::new("cargo"), &failed.cargo)
    else {
        panic!("a failing compiler is no missing component");
    };
    assert!(
        reason.contains("the compiler's sysroot cannot be read"),
        "rustc's own words are quoted: {reason}"
    );
    assert!(!reason.contains("rustc-dev"), "{reason}");
    let silent = scenario(&[("sysroot.stdout", "")]);
    let CompilerCheck::Unreadable(nothing) = compiler_check(Path::new("cargo"), &silent.cargo)
    else {
        panic!("an empty sysroot is no missing component");
    };
    assert!(nothing.contains("printed no sysroot"), "{nothing}");
}

/// A compiler that is not installed is the gap the repository's toolchain task fills,
/// and one that exists and cannot be started is a check that could not be made.
#[test]
fn a_compiler_that_is_absent_or_unstartable_is_told_apart() {
    let absent = compiler_check(
        Path::new("cargo"),
        Path::new("/nonexistent/monochromatic-lint/rustc"),
    );
    assert!(
        matches!(&absent, CompilerCheck::Missing(reason) if reason.contains("mise run toolchain:install")),
        "{absent:?}"
    );
    let directory: Fixture = Fixture::new();
    let unstartable = compiler_check(Path::new("cargo"), &directory.path);
    assert!(
        matches!(&unstartable, CompilerCheck::Unreadable(reason) if reason.contains("did not start")),
        "{unstartable:?}"
    );
}
