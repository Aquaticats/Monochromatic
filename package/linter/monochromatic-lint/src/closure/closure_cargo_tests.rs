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
    compiler_program_for,
    dependencies_missing,
    dylint_probe,
    path_with_rustup_proxy_first,
    run_dylint,
    rustc_dev_missing_in,
};
use crate::closure::closure_offline_answer::{
    OfflineCause,
    OfflineStop,
    cargo_error_line,
    offline_stop,
    whole_answer,
    without_ansi_escapes,
};
use crate::{
    closure::closure_probe::PackageSetup,
    closure::closure_stub_support::{
        Scenario,
        scenario,
    },
    test_fs::Fixture,
};
use std::{
    ffi::OsStr,
    path::{
        Path,
        PathBuf,
    },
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
/// and the failure names `pants --no-pantsd run //:chromapm.install`.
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
            failure
                .reason()
                .contains("pants --no-pantsd run //:chromapm.install"),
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
            failure
                .reason()
                .contains("pants --no-pantsd run //:chromapm.install"),
            "{status}: {failure:?}"
        );
    }
}

/// The captured cargo answers whose paths lie under a test fixture home.
struct CapturedAnswers {
    /// The answer of a package that has no `Cargo.lock` at all,
    ///  under `--locked`.
    /// Copied from the capture `doc/cargo-offline-failure-answers-2026-11-28/no-lockfile.stderr`,
    /// both lines,
    ///  made with cargo 1.102.0-nightly (`ae8f06eb4`).
    no_lockfile: String,
    /// The answer of a lockfile the requirements raised past,
    ///  where the needed version is available
    /// and only the lockfile stands in the way.
    /// Copied from the capture `doc/cargo-offline-failure-answers-2026-11-28/lock-would-change.stderr`,
    /// both lines.
    lock_would_change: String,
    /// The answer of a git dependency whose database the cargo home does not hold.
    /// Copied from the capture `doc/cargo-offline-failure-answers-2026-11-28/git-checkout-offline.stderr`,
    /// every line.
    git_checkout_offline: String,
    /// The answer of a git reference the warm database does not hold,
    ///  which is the only state that prints the lookup phrase.
    /// Copied from the capture this round made
    /// (`doc/cargo-offline-failure-answers-2026-11-28/git-lookup-offline.stderr`),
    /// every line,
    ///  made with cargo 1.102.0-nightly (`39eba940b`) on 2026-11-29.
    git_lookup_offline_answer: String,
    /// The answer of a lockfile that pins a version the cached index no longer lists,
    ///  whose first line is the `(locked to <version>)` marker.
    /// Copied from the capture this round made
    /// (`doc/cargo-offline-failure-answers-2026-11-28/locked-to-a-missing-version.stderr`),
    /// every line,
    ///  made with cargo 1.102.0-nightly (`39eba940b`) on 2026-11-29.
    locked_to_a_missing_version: String,
    /// The answer of a requirement raised past the vendored versions.
    /// Copied from the capture `doc/cargo-offline-failure-answers-2026-11-28/raised-requirement.stderr`,
    /// every line.
    raised_requirement: String,
    /// The same cold registry answer with `CARGO_TERM_COLOR=always`,
    ///  so the `error` label stands behind two escape sequences.
    /// Copied from the capture `doc/cargo-offline-failure-answers-2026-11-28/coloured-cold-registry.stderr`,
    /// every line.
    coloured_cold_registry: String,
    /// The answer of a package that sits below a workspace it is no member of.
    /// Copied from the capture `doc/cargo-offline-failure-answers-2026-11-28/workspace-outsider.stderr`,
    /// every line.
    workspace_outsider: String,
    /// The answer of a crate name no index holds,
    ///  which is the same sentence cargo prints for a name the cold index has no entry for.
    /// Copied from the answer this round measured 2026-11-29 in a throwaway home whose index held `libc`
    ///  and whose manifest asked for `libcc`
    ///  (`doc/cargo-offline-failure-answers-2026-11-28/a-name-no-index-holds.stderr`),
    ///  every line,
    ///  with cargo 1.102.0-nightly (`39eba940b`).
    a_name_no_index_holds: String,
}

impl CapturedAnswers {
    /// Build every captured answer with its paths under the given fixture home.
    /// What:
    ///  Replace only the captured account home with the disposable home the test makes.
    /// Why:
    ///  The path is input text the parser reads,
    /// and a test may not name a real account home.
    fn under(home: &Path) -> CapturedAnswers {
        let home_text = home.display();
        return CapturedAnswers {
            no_lockfile: format!(
                "error: cannot create the lock file {home_text}/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/app-nolock/Cargo.lock because --locked was passed to prevent this\nhelp: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.\n"
            ),
            lock_would_change: format!(
                "error: cannot update the lock file {home_text}/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/app-index/Cargo.lock because --locked was passed to prevent this\nhelp: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.\n"
            ),
            git_checkout_offline: format!(
                "error: failed to get `gdep` as a dependency of package `app-git v0.1.0 ({home_text}/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/app-git)`\n\nCaused by:\n  failed to load source for dependency `gdep`\n\nCaused by:\n  unable to update file://{home_text}/temp/agent/alpha29-scratch/cargo-fixtures/gitdep?rev={GIT_SOURCE_REVISION}\n\nCaused by:\n  can't checkout from 'file://{home_text}/temp/agent/alpha29-scratch/cargo-fixtures/gitdep': you are in the offline mode (--offline)\n"
            ),
            git_lookup_offline_answer: format!(
                "error: failed to get `gdep` as a dependency of package `app-branch-git v0.1.0 ({home_text}/temp/agent/monochromatic-lint-alpha-31-read-a-skip-names-a-command-that-can-finish-it-and-every-finding-is-fixed-or-answered-scratch/cap/work/app-branch-git)`\n\nCaused by:\n  failed to load source for dependency `gdep`\n\nCaused by:\n  unable to update file://{home_text}/temp/agent/monochromatic-lint-alpha-31-read-a-skip-names-a-command-that-can-finish-it-and-every-finding-is-fixed-or-answered-scratch/cap/gitdep?branch=side\n\nCaused by:\n  failed to lookup reference in preexisting repository, and can't check for updates in offline mode (--offline)\n\nCaused by:\n  failed to find branch `side`\n\nCaused by:\n  cannot locate remote-tracking branch 'origin/side'; class=Reference (4); code=NotFound (-3)\n"
            ),
            locked_to_a_missing_version: format!(
                "error: failed to select a version for the requirement `libc = \"^0.2\"` (locked to 0.2.191)\ncandidate versions found which didn't match: 1.0.0-alpha.5, 1.0.0-alpha.4, 1.0.0-alpha.3, ...\nlocation searched: crates.io index\nrequired by package `app-index v0.1.0 ({home_text}/temp/agent/monochromatic-lint-alpha-31-read-a-skip-names-a-command-that-can-finish-it-and-every-finding-is-fixed-or-answered-scratch/cap/work/app-index)`\nhelp: if you are looking for the prerelease package it needs to be specified explicitly\n    libc = {{ version = \"1.0.0-alpha.5\" }}\nnote: offline mode (via `--offline`) can sometimes cause surprising resolution failures\nhelp: if this error is too confusing you may wish to retry without `--offline`\n"
            ),
            raised_requirement: format!(
                "error: failed to select a version for the requirement `foo = \">=1.5\"`\ncandidate versions found which didn't match: 1.0.0\nlocation searched: directory source `{home_text}/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/app-vend/vendor` (which is replacing registry `crates-io`)\nrequired by package `app-vend v0.1.0 ({home_text}/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/app-vend)`\nnote: perhaps a crate was updated and forgotten to be re-vendored?\nnote: offline mode (via `--offline`) can sometimes cause surprising resolution failures\nhelp: if this error is too confusing you may wish to retry without `--offline`\n"
            ),
            coloured_cold_registry: format!(
                "\u{1b}[1m\u{1b}[91merror\u{1b}[0m: no matching package named `libc` found\nlocation searched: crates.io index\nrequired by package `app-reg v0.1.0 ({home_text}/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/app-reg)`\nnote: offline mode (via `--offline`) can sometimes cause surprising resolution failures\nhelp: if this error is too confusing you may wish to retry without `--offline`\n"
            ),
            workspace_outsider: format!(
                "error: current package believes it's in a workspace when it's not:\ncurrent:   {home_text}/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/ws/outsider/Cargo.toml\nworkspace: {home_text}/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/ws/Cargo.toml\n\nthis may be fixable by adding `outsider` to the `workspace.members` array of the manifest located at: {home_text}/temp/agent/monochromatic-lint-alpha-29-read-a-cold-git-source-is-a-cold-cache-and-a-check-that-could-not-be-made-names-its-remedy-scratch/cargo-fixtures/ws/Cargo.toml\nAlternatively, to keep it out of the workspace, add the package to the `workspace.exclude` array, or add an empty `[workspace]` table to the package's manifest.\n"
            ),
            a_name_no_index_holds: format!(
                "error: no matching package named `libcc` found\nlocation searched: crates.io index\nrequired by package `app-typo v0.1.0 ({home_text}/temp/agent/monochromatic-lint-alpha-31-read-a-skip-names-a-command-that-can-finish-it-and-every-finding-is-fixed-or-answered-scratch/cap/typo-work)`\nnote: offline mode (via `--offline`) can sometimes cause surprising resolution failures\nhelp: if this error is too confusing you may wish to retry without `--offline`\n"
            ),
        };
    }
}

/// The answer of a crate whose index entry the cache holds and whose archive it does not.
/// Copied from the capture `doc/cargo-offline-failure-answers-2026-11-28/failed-to-download.stderr`,
/// every line.
const ARCHIVE_ABSENT: &str = "error: failed to download `libc v0.2.191`\n\nCaused by:\n  attempting to make an HTTP request, but --offline was specified\n";

/// A cold registry names the directory and the fetch command,
/// and runs offline and locked.
/// The answer is cargo 1.102.0-nightly's own (`ae8f06eb4`),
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

/// A package with no `Cargo.lock`,
///  and one whose lockfile no longer matches its manifest,
/// are checks that could not be made,
/// and each names the state and the command that writes the lockfile,
/// and quotes cargo's whole message,
/// whose `help:` line is cargo's own remedy.
#[test]
fn a_lockfile_state_names_the_command_that_writes_it() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let cases: [(&str, &str, &str); 2] = [
        (
            "no lockfile",
            answers.no_lockfile.as_str(),
            "cargo generate-lockfile --offline",
        ),
        (
            "lockfile the requirements outgrew",
            answers.lock_would_change.as_str(),
            "cargo metadata --offline",
        ),
    ];
    for (label, answer, command) in cases {
        let stub = scenario(&[("metadata.status", "101"), ("metadata.stderr", answer)]);
        let manifest: PathBuf = stub.directory.join("pkg with space").join("Cargo.toml");
        let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
            panic!("{label}: a lockfile the command may not write must not skip");
        };
        assert!(reason.contains(command), "{label}: {reason}");
        assert!(
            reason.contains("pkg with space"),
            "{label}: the directory the command runs in is named: {reason}"
        );
        assert!(
            reason.contains("help: to generate the lock file without accessing the network"),
            "{label}: cargo's own remedy is kept: {reason}"
        );
        assert!(
            !reason.contains("cargo fetch --locked"),
            "{label}: fetching fills neither state: {reason}"
        );
        // What: the commands the message may not name, and the one it must.
        // Why: `cargo update --offline` and `cargo generate-lockfile --offline` move a version the manifest
        // did not ask to change, and `cargo metadata --offline` writes the lockfile and keeps every pin
        // (measured 2026-11-29: 0.2.189 to 0.2.191 under the first two, 0.2.189 kept by the third).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(reason).not.toContain('cargo update --offline');
        // expect(reason).toContain('cargo metadata --offline');
        // ```
        if label == "lockfile the requirements outgrew" {
            assert!(
                !reason.contains("cargo update --offline"),
                "{label}: a command that moves an unrelated pin is not named: {reason}"
            );
            assert!(
                !reason.contains("cargo generate-lockfile --offline"),
                "{label}: the rewrite that moves every pin is not named: {reason}"
            );
            assert!(
                reason.contains("cargo metadata --offline"),
                "{label}: the command that keeps the pins is named: {reason}"
            );
        }
    }
}

/// A manifest cargo cannot read is a check that could not be made,
/// and the whole of cargo's report is quoted,
/// including the position it gives.
/// The answer is cargo 1.102.0-nightly's own,
/// captured from a real offline failure in a throwaway cargo home
/// (`doc/cargo-offline-failure-answers-2026-11-28/manifest-parse-error.stderr`).
#[test]
fn a_manifest_cargo_cannot_parse_is_a_check_that_could_not_be_made() {
    let answer: &str = "error: invalid float, expected `nan`\n --> Cargo.toml:3:11\n  |\n3 | version = not-a-version\n  |           ^^^^^^^^^^^^^\n";
    let stub = scenario(&[("metadata.status", "101"), ("metadata.stderr", answer)]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a manifest cargo cannot read must not skip");
    };
    assert!(reason.contains("invalid float, expected `nan`"), "{reason}");
    assert!(
        reason.contains(" --> Cargo.toml:3:11"),
        "cargo's position is kept: {reason}"
    );
    assert!(!reason.contains("cargo fetch --locked"), "{reason}");
}

/// A workspace a package is no member of is a check that could not be made,
/// and the remedy cargo printed below its error is kept.
#[test]
fn a_workspace_error_keeps_the_remedy_cargo_printed() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let stub = scenario(&[
        ("metadata.status", "101"),
        ("metadata.stderr", answers.workspace_outsider.as_str()),
    ]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a workspace error must not skip");
    };
    assert!(
        reason
            .contains("this may be fixable by adding `outsider` to the `workspace.members` array"),
        "{reason}"
    );
    assert!(!reason.contains("cargo fetch --locked"), "{reason}");
}

/// A git checkout the offline mode refused is the same gap a cold registry is
/// when the lockfile pins the revision the manifest names,
/// because `cargo fetch --locked` fills the git database then
/// (measured 2026-11-29:
/// status 0,
/// and the probe then exited 0 in the same home),
/// and the line that says so is the checkout line and not the answer's first line.
#[test]
fn a_git_checkout_a_lock_pins_stays_a_cold_cache() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let url: String = git_source_url(fixture.path.as_path(), GIT_SOURCE_REVISION);
    let stub = scenario(&[
        ("metadata.status", "101"),
        ("metadata.stderr", answers.git_checkout_offline.as_str()),
        (
            "Cargo.lock",
            lock_with_source(git_lock_source(url.as_str(), GIT_SOURCE_REVISION).as_str()).as_str(),
        ),
    ]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Cold(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a git database a lockfile pins the revision of is the gap a fetch fills");
    };
    assert!(reason.contains("cargo fetch --locked"), "{reason}");
    assert!(
        reason.contains("you are in the offline mode (--offline)"),
        "the line that names the cause is quoted: {reason}"
    );
    assert!(
        !reason.contains("failed to get `gdep` as a dependency"),
        "the answer's first line names no cause: {reason}"
    );
    assert!(
        !reason.contains("error: can't checkout"),
        "the quoted line carries no `error: ` label: {reason}"
    );
}

/// A git dependency whose lockfile pins another revision,
///  which is this repository's own shape when a `rev` moves in `Cargo.toml` alone,
///  is a check that could not be made:
///  cargo resolves before it fetches,
///  so `--locked` refuses to write the lock
///  and the command the skip named cannot end it
///  (measured 2026-11-29:
///  `cargo fetch --locked` exited 101 with
///  `cannot update the lock file ... because --locked was passed to prevent this`,
///  and `cargo fetch` without it exited 0).
#[test]
fn a_git_checkout_a_lock_pins_another_revision_is_no_cold_cache() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let other: String = String::from("1").repeat(GIT_SOURCE_REVISION.len());
    let other_url: String = git_source_url(fixture.path.as_path(), other.as_str());
    let stub = scenario(&[
        ("metadata.status", "101"),
        ("metadata.stderr", answers.git_checkout_offline.as_str()),
        (
            "Cargo.lock",
            lock_with_source(git_lock_source(other_url.as_str(), other.as_str()).as_str()).as_str(),
        ),
    ]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a lockfile that pins another revision is not a gap a fetch fills");
    };
    assert!(
        reason.contains("run `cargo fetch` in"),
        "the command that writes the lock is named: {reason}"
    );
    assert!(
        reason.contains("without `--locked`"),
        "the flag that blocks it is named: {reason}"
    );
    assert!(
        reason.contains("pins no revision"),
        "the lockfile state is named: {reason}"
    );
    assert!(
        reason.contains("Cargo.lock"),
        "the file to write is named: {reason}"
    );
}

/// A lockfile written before the git dependency was added pins no source at all,
///  which is the second shape the read found,
///  and it is the same check that could not be made.
#[test]
fn a_git_checkout_a_lock_without_the_source_is_no_cold_cache() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let stub = scenario(&[
        ("metadata.status", "101"),
        ("metadata.stderr", answers.git_checkout_offline.as_str()),
        (
            "Cargo.lock",
            "# This file is automatically @generated by Cargo.\nversion = 4\n\n[[package]]\nname = \"app-git\"\nversion = \"0.1.0\"\n",
        ),
    ]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a lockfile that pins no source is not a gap a fetch fills");
    };
    assert!(reason.contains("run `cargo fetch` in"), "{reason}");
    assert!(reason.contains("pins no revision"), "{reason}");
}

/// The same answer with no lockfile at all is a check that could not be made,
///  and it names the file to write rather than a bigger cache.
#[test]
fn a_git_checkout_with_no_lockfile_is_no_cold_cache() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let stub = scenario(&[
        ("metadata.status", "101"),
        ("metadata.stderr", answers.git_checkout_offline.as_str()),
    ]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a package whose lock is missing is not a gap a fetch fills");
    };
    assert!(reason.contains("no Cargo.lock"), "{reason}");
    assert!(reason.contains("cargo metadata --offline"), "{reason}");
}

/// A branch the lockfile pins no revision for,
///  which is the one state that prints the lookup phrase,
///  is the same check that could not be made.
#[test]
fn a_git_reference_a_lock_does_not_pin_is_no_cold_cache() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let stub = scenario(&[
        ("metadata.status", "101"),
        (
            "metadata.stderr",
            answers.git_lookup_offline_answer.as_str(),
        ),
        (
            "Cargo.lock",
            "# This file is automatically @generated by Cargo.\nversion = 4\n\n[[package]]\nname = \"app-branch-git\"\nversion = \"0.1.0\"\n",
        ),
    ]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a reference no lock pins is not a gap a fetch fills");
    };
    assert!(reason.contains("run `cargo fetch` in"), "{reason}");
    assert!(
        reason.contains("failed to lookup reference in preexisting repository"),
        "the line that names the cause is quoted: {reason}"
    );
}

/// The lockfile line of a git dependency the answer named,
///  built the way cargo writes it
///  (`source = "git+<url>?<ref>#<revision>"`,
///  measured on 2026-11-29 in a throwaway cargo home with cargo 1.102.0-nightly (`39eba940b`)).
/// The url is the one the answer's own `unable to update <url>` line names,
///  and the revision is the commit the lock pins.
fn git_lock_source(
    url: &str,
    revision: &str,
) -> String {
    return format!("source = \"git+{url}#{revision}\"\n");
}

/// A `Cargo.lock` for a package with one git dependency,
///  so a scenario holds the file the answer is measured against.
fn lock_with_source(source: &str) -> String {
    return format!(
        "# This file is automatically @generated by Cargo.\nversion = 4\n\n[[package]]\nname = \"app-git\"\nversion = \"0.1.0\"\ndependencies = [\n \"gdep\",\n]\n\n[[package]]\nname = \"gdep\"\nversion = \"0.1.0\"\n{source}"
    );
}

/// The url of the captured git source,
///  with the test's fixture home in place of the account home.
fn git_source_url(
    home: &Path,
    revision: &str,
) -> String {
    return format!(
        "file://{}/temp/agent/alpha29-scratch/cargo-fixtures/gitdep?rev={revision}",
        home.display()
    );
}

/// The revision that url pins in the capture the answer was made against.
const GIT_SOURCE_REVISION: &str = "2a7cf9e04dfea971316a2ec9512b015eaad074b9";

/// A mistyped crate name answers with the cold-index sentence,
///  which no classifier can tell apart from a cold index,
///  so the skip says that its command fills only the cache
///  and that a name no index holds is a state a fetch cannot end.
#[test]
fn a_name_no_index_holds_is_named_beside_the_cold_index() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let stub = scenario(&[
        ("metadata.status", "101"),
        ("metadata.stderr", answers.a_name_no_index_holds.as_str()),
    ]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Cold(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("the answer for a name no index holds is the cold-index sentence");
    };
    assert!(reason.contains("cargo fetch --locked"), "{reason}");
    assert!(
        reason.contains("not one any index holds")
            && reason.contains("a mistyped dependency reads"),
        "the arm a fetch cannot fill is named: {reason}"
    );
    assert!(
        reason.contains("`libcc`"),
        "the crate cargo could not find is quoted: {reason}"
    );
}

/// A crate whose index entry the cache holds and whose archive it does not is a cold cache:
/// the third phrase the classifier reads,
///  and the one this machine's own driver cache prints.
#[test]
fn an_archive_the_cache_lacks_is_a_cold_cache() {
    let stub = scenario(&[
        ("metadata.status", "101"),
        ("metadata.stderr", ARCHIVE_ABSENT),
    ]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Cold(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("an archive the cache lacks is no unreadable answer");
    };
    assert!(reason.contains("cargo fetch --locked"), "{reason}");
    assert!(
        reason.contains("failed to download `libc v0.2.191`"),
        "{reason}"
    );
}

/// A requirement the offline copy has no version for,
///  with no `(locked to <version>)` in cargo's line,
///  names both of its causes and both of their commands,
///  because that answer does not say which one it is.
#[test]
fn a_requirement_the_offline_copy_has_no_version_for_names_both_causes_and_both_commands() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let stub = scenario(&[
        ("metadata.status", "101"),
        ("metadata.stderr", answers.raised_requirement.as_str()),
    ]);
    let manifest: PathBuf = stub.directory.join("pkg").join("Cargo.toml");
    let Dependencies::Cold(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a requirement no cached version matches is a skip, as it was before this round");
    };
    assert!(reason.contains("cargo fetch --locked"), "{reason}");
    assert!(reason.contains("cargo update --offline"), "{reason}");
    assert!(
        reason.contains("the requirement is newer than the lockfile"),
        "{reason}"
    );
    assert!(
        reason.contains("names no locked version the cache lacks"),
        "the answer is read as the arm that names neither: {reason}"
    );
}

/// The same phrase with `(locked to <version>)` in cargo's own line is the cache arm,
///  which the read of alpha.31 found the message did not say,
///  so only the command that fills a cache is named.
#[test]
fn a_locked_version_the_cache_lacks_names_the_cache_arm_alone() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let stub = scenario(&[
        ("metadata.status", "101"),
        (
            "metadata.stderr",
            answers.locked_to_a_missing_version.as_str(),
        ),
    ]);
    let manifest: PathBuf = stub.directory.join("pkg").join("Cargo.toml");
    let Dependencies::Cold(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a locked version the offline copy lacks is a gap a fetch fills");
    };
    assert!(reason.contains("cargo fetch --locked"), "{reason}");
    assert!(
        !reason.contains("cargo update"),
        "the requirement arm is not offered for an answer that names the cache: {reason}"
    );
    assert!(
        reason.contains("(locked to 0.2.191)"),
        "cargo's own marker is quoted: {reason}"
    );
}

/// The phrases a line may hold and still be no sentence of cargo's.
/// What holds them is the shape of cargo's own answer,
/// measured in this round's captures:
///  a wrapper's `warning:` line,
///  a manifest line cargo quotes in a parse report,
///  a path inside a lockfile refusal,
///  and a path inside a manifest cargo cannot parse.
///  So these strings are made up:
///  each is composed from cargo's own sentences around a boundary this check reads,
///  and no claim about real cargo output rests on one.
const A_WRAPPER_LINE_HOLDING_THE_LOOKUP_PHRASE: &str = "warning: can't check for updates in offline mode (--offline)\nerror: invalid float, expected `nan`\n --> Cargo.toml:3:11\n  |\n3 | version = not-a-version\n  |           ^^^^^^^^^^^^^\n";
const A_QUOTED_MANIFEST_LINE_HOLDING_THE_CHECKOUT_PHRASE: &str = "error: invalid float, expected `nan`\n --> Cargo.toml:3:41\n  |\n3 | version = not-a-version # you are in the offline mode (--offline)\n  |                          ^^^^^^^^^^^^^\n";
const A_LOCK_REFUSAL_IN_A_FOLDER_HOLDING_THE_CHECKOUT_PHRASE: &str = "error: cannot update the lock file /w/you are in the offline mode (x)/Cargo.lock because --locked was passed to prevent this\nhelp: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.\n";
const A_LOCK_REFUSAL_IN_A_FOLDER_HOLDING_A_COLD_PHRASE: &str = "error: cannot update the lock file /w/failed to download `x`/Cargo.lock because --locked was passed to prevent this\nhelp: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.\n";
const A_MANIFEST_ERROR_IN_A_FOLDER_HOLDING_A_COLD_PHRASE: &str = "error: failed to parse manifest at `/w/no matching package named x/Cargo.toml`\n\nCaused by:\n  TOML parse error at line 3, column 11\n";

/// A phrase on a line cargo did not print as a cause is no cause:
///  a wrapper's warning line and a manifest line cargo quotes leave the answer the failure it is,
///  where alpha.31 read either as a cold git checkout.
#[test]
fn a_phrase_on_a_line_cargo_did_not_print_is_no_cause() {
    let cases: [(&str, &str); 2] = [
        (
            "a wrapper line before a manifest error",
            A_WRAPPER_LINE_HOLDING_THE_LOOKUP_PHRASE,
        ),
        (
            "a manifest line cargo quotes",
            A_QUOTED_MANIFEST_LINE_HOLDING_THE_CHECKOUT_PHRASE,
        ),
    ];
    for (label, answer) in cases {
        let stub = scenario(&[("metadata.status", "101"), ("metadata.stderr", answer)]);
        let manifest: PathBuf = stub.directory.join("Cargo.toml");
        let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
            panic!("{label}: a line cargo did not print as a cause is no cold cache");
        };
        assert!(reason.contains("invalid float"), "{label}: {reason}");
        assert!(
            !reason.contains("cargo fetch --locked"),
            "{label}: {reason}"
        );
    }
}

/// A lockfile refusal wins over a phrase in a folder's name,
///  whether the phrase names a git checkout or a cache gap,
///  because the lockfile is what cargo refused.
#[test]
fn a_lockfile_refusal_wins_over_a_phrase_in_a_path() {
    let cases: [&str; 2] = [
        A_LOCK_REFUSAL_IN_A_FOLDER_HOLDING_THE_CHECKOUT_PHRASE,
        A_LOCK_REFUSAL_IN_A_FOLDER_HOLDING_A_COLD_PHRASE,
    ];
    for answer in cases {
        let stub = scenario(&[("metadata.status", "101"), ("metadata.stderr", answer)]);
        let manifest: PathBuf = stub.directory.join("Cargo.toml");
        let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
            panic!("a lockfile this command may not write is no cold cache: {answer}");
        };
        assert!(
            reason.contains("no longer matches Cargo.toml"),
            "the lockfile state is named: {reason}"
        );
        assert!(!reason.contains("cargo fetch --locked"), "{reason}");
    }
}

/// A cold phrase inside a path in cargo's own error line is no cold cache either,
///  because cargo prints the phrase with a name in backticks and a path has none.
#[test]
fn a_cold_phrase_in_a_path_is_no_cold_cache() {
    let stub = scenario(&[
        ("metadata.status", "101"),
        (
            "metadata.stderr",
            A_MANIFEST_ERROR_IN_A_FOLDER_HOLDING_A_COLD_PHRASE,
        ),
    ]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Unreadable(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a folder named after a cold phrase is no cold cache");
    };
    assert!(reason.contains("failed to parse manifest"), "{reason}");
}

/// A coloured answer is read like a plain one,
/// and a `cargo` wrapper's warning line before it does not become the cause.
#[test]
fn a_coloured_answer_is_read_like_a_plain_one() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let coloured: &str = answers.coloured_cold_registry.as_str();
    assert_eq!(
        without_ansi_escapes("\u{1b}[1m\u{1b}[91merror\u{1b}[0m: no"),
        "error: no"
    );
    let plain: OfflineStop = offline_stop(coloured);
    assert_eq!(plain.cause, OfflineCause::Missing, "{plain:?}");
    assert_eq!(plain.line, "no matching package named `libc` found");
    assert_eq!(
        cargo_error_line(
            "cargo-shadow: warning: ignoring RUSTUP_TOOLCHAIN=/x\nerror: no matching package named `libc` found\n"
        ),
        "no matching package named `libc` found"
    );
    let stub = scenario(&[("metadata.status", "101"), ("metadata.stderr", coloured)]);
    let manifest: PathBuf = stub.directory.join("Cargo.toml");
    let Dependencies::Cold(reason) = dependencies_missing(&stub.cargo, &manifest) else {
        panic!("a coloured cold answer is the same cold answer");
    };
    assert!(reason.contains("cargo fetch --locked"), "{reason}");
    assert!(
        !reason.contains("\u{1b}"),
        "the message carries no colour escape: {reason}"
    );
}

/// Every cause `offline_stop` names,
///  read from the answer that names it.
#[test]
fn each_cause_is_read_from_its_own_answer() {
    let fixture: Fixture = Fixture::new();
    let answers: CapturedAnswers = CapturedAnswers::under(fixture.path.as_path());
    let cases: [(&str, OfflineCause); 5] = [
        (answers.no_lockfile.as_str(), OfflineCause::LockFileAbsent),
        (
            answers.lock_would_change.as_str(),
            OfflineCause::LockFileStale,
        ),
        (ARCHIVE_ABSENT, OfflineCause::Missing),
        (
            answers.raised_requirement.as_str(),
            OfflineCause::NoVersionMatches,
        ),
        (answers.workspace_outsider.as_str(), OfflineCause::Other),
    ];
    for (answer, cause) in cases {
        assert_eq!(offline_stop(answer).cause, cause, "{answer}");
    }
    assert_eq!(
        offline_stop(answers.git_checkout_offline.as_str()).cause,
        OfflineCause::Missing
    );
    // What: the coloured answer behind a wrapper's own line, which is the state the strip exists for.
    // Why: alpha.30 and alpha.31 both read a line before cargo's unless the escapes come off first,
    // and no control held that until this round.
    let wrapped: String = format!(
        "cargo-shadow: warning: ignoring RUSTUP_TOOLCHAIN=/x\n{}",
        answers.coloured_cold_registry
    );
    let stopped: OfflineStop = offline_stop(wrapped.as_str());
    assert_eq!(stopped.cause, OfflineCause::Missing, "{stopped:?}");
    assert_eq!(
        stopped.line, "no matching package named `libc` found",
        "the coloured error line is the cause, not the wrapper's line"
    );
    // What: the lookup phrase alone, which only a reference no lockfile pins prints.
    // Why: removing it from the classifier would leave every other control green.
    assert_eq!(
        offline_stop(answers.git_lookup_offline_answer.as_str()).cause,
        OfflineCause::Missing
    );
}

/// A whole answer is quoted without its colour escapes and without trailing spaces,
/// and an empty one says so rather than reading as a cause.
#[test]
fn a_whole_answer_is_quoted_without_its_escapes() {
    assert_eq!(
        whole_answer("\u{1b}[91merror\u{1b}[0m: x\nhelp: y  \n"),
        "error: x\nhelp: y"
    );
    assert_eq!(whole_answer("  \n"), "none");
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
    let proxy: PathBuf = fixture_proxy(&stub);
    let shadow: PathBuf = stub.directory.join("shadow-bin");
    std::fs::create_dir_all(&shadow).expect("shadow directory");
    let search: std::ffi::OsString =
        std::env::join_paths([shadow.as_path(), proxy.as_path()]).expect("search path");
    let run =
        run_dylint(&stub.cargo, &library, &manifest, &setup, search.as_os_str()).expect("starts");
    assert!(run.success);
    assert_eq!(run.stdout, b"{\"reason\":\"build-finished\"}\n");
    assert_eq!(run.stderr, "progress\n");
    let expected_path: std::ffi::OsString =
        std::env::join_paths([proxy.as_path(), shadow.as_path(), proxy.as_path()])
            .expect("expected path");
    let expected_prefix: String = format!(
        "dylint|dylint --path {} --manifest-path {} -- --locked --message-format json --target aarch64-linux-android|",
        library.display(),
        manifest.display()
    );
    let calls: Vec<String> = stub.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    let line: &String = &calls[0];
    assert!(line.starts_with(&expected_prefix), "{line}");
    for required in [
        format!("DYLINT_RUSTFLAGS={DYLINT_FLAGS}"),
        String::from("CARGO_NET_OFFLINE=true"),
        format!("{RUSTUP_INSTALLS_NOTHING}=0"),
        inherited_environment(),
        String::from("STUB_MARKER=a value with spaces"),
        format!("PATH={}", expected_path.to_string_lossy()),
        String::from(" DYLINT_LIBRARIES_DIR="),
        String::from(" CARGO_TARGET_DIR="),
    ] {
        assert!(line.contains(&required), "{line} misses {required}");
    }
}

/// What:
///  A directory holding an executable `rustup` that the PATH search can find.
/// Why:
///  The controls need a rustup proxy directory of their own,
///  so they never depend on the host's own `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureProxy(stub: Scenario): Path;
/// ```
fn fixture_proxy(stub: &Scenario) -> PathBuf {
    let proxy: PathBuf = stub.directory.join("proxy-bin");
    std::fs::create_dir_all(&proxy).expect("proxy directory");
    std::fs::hard_link(&stub.cargo, proxy.join("rustup")).expect("rustup link");
    return proxy;
}

/// What:
///  The PATH list put a rustup proxy directory first when one is on the search path.
/// Why:
///  `cargo-dylint` removes `RUSTUP_TOOLCHAIN` before building the library and `dylint-link` reads it;
///  the proxy `cargo` restores it from the library's `rust-toolchain.toml`.
///  A search path without `rustup` is left for the inherited environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('pathWithRustupProxyFirst', ...);
/// ```
#[test]
fn a_rustup_proxy_directory_is_put_first_when_the_search_path_has_one() {
    let stub = scenario(&[]);
    let proxy: PathBuf = fixture_proxy(&stub);
    let shadow: PathBuf = stub.directory.join("shadow-bin");
    std::fs::create_dir_all(&shadow).expect("shadow directory");
    let after: std::ffi::OsString =
        std::env::join_paths([shadow.as_path(), proxy.as_path()]).expect("search path");
    let widened: std::ffi::OsString =
        std::env::join_paths([proxy.as_path(), shadow.as_path(), proxy.as_path()])
            .expect("widened path");
    assert_eq!(
        path_with_rustup_proxy_first(after.as_os_str()),
        Some(widened)
    );
    let first: std::ffi::OsString =
        std::env::join_paths([proxy.as_path(), shadow.as_path()]).expect("search path");
    assert_eq!(
        path_with_rustup_proxy_first(first.as_os_str()),
        Some(first.clone())
    );
    assert_eq!(path_with_rustup_proxy_first(OsStr::new("")), None);
}

/// What:
///  A dylint run puts the rustup proxy directory first in its child's PATH.
/// Why:
///  The child is the process whose own `cargo` calls rebuild the Dylint library;
///  a `cargo-shadow` first on the caller's PATH otherwise stands in front of the proxy and loses `RUSTUP_TOOLCHAIN`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a dylint run widens PATH with the rustup proxy first', ...);
/// ```
#[test]
fn a_dylint_run_puts_a_rustup_proxy_directory_before_the_caller_search_path() {
    let stub = scenario(&[("dylint.stdout", "{\"reason\":\"build-finished\"}\n")]);
    let proxy: PathBuf = fixture_proxy(&stub);
    let shadow: PathBuf = stub.directory.join("shadow-bin");
    std::fs::create_dir_all(&shadow).expect("shadow directory");
    let search: std::ffi::OsString =
        std::env::join_paths([shadow.as_path(), proxy.as_path()]).expect("search path");
    run_dylint(
        &stub.cargo,
        Path::new("/lib"),
        Path::new("/p/Cargo.toml"),
        &PackageSetup::default(),
        search.as_os_str(),
    )
    .expect("starts");
    let expected_path: std::ffi::OsString =
        std::env::join_paths([proxy.as_path(), shadow.as_path(), proxy.as_path()])
            .expect("expected path");
    let line: &String = &stub.calls()[0];
    assert!(
        line.ends_with(&format!(" PATH={}", expected_path.to_string_lossy())),
        "{line}"
    );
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
        OsStr::new(""),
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
        OsStr::new(""),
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
        OsStr::new(""),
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
/// so the compiler of the machine is not inspected for it,
/// and the bare program name is the one that asks this machine's `rustc`.
#[test]
fn a_replacement_cargo_is_not_asked_about_the_machine_compiler() {
    assert_eq!(compiler_program_for(Path::new("/some/stub/cargo")), None);
    assert_eq!(compiler_program_for(Path::new("cargo-nightly")), None);
    assert_eq!(
        compiler_program_for(Path::new("cargo")),
        Some(Path::new("rustc"))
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
    assert_eq!(compiler_check(&stub.cargo), CompilerCheck::Ready);
    let calls: Vec<String> = stub.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0], "sysroot|--print sysroot| RUSTUP_AUTO_INSTALL=0");
}

/// A compiler that fails,
/// or exits `0` saying nothing,
/// is a check that could not be made,
/// and the whole of its answer is quoted,
/// including the `help:` line a rustup proxy prints below its error.
#[test]
fn a_compiler_that_cannot_answer_is_a_check_that_could_not_be_made() {
    let failed = scenario(&[
        ("sysroot.status", "1"),
        (
            "sysroot.stderr",
            "error: toolchain 'nightly-fixture' is not installed\nhelp: run `rustup toolchain install` to install it\n",
        ),
    ]);
    let CompilerCheck::Unreadable(reason) = compiler_check(&failed.cargo) else {
        panic!("a failing compiler is no missing component");
    };
    assert!(
        reason.contains("toolchain 'nightly-fixture' is not installed"),
        "rustc's own words are quoted: {reason}"
    );
    assert!(
        reason.contains("help: run `rustup toolchain install` to install it"),
        "the remedy below the error is kept: {reason}"
    );
    assert!(!reason.contains("rustc-dev"), "{reason}");
    let silent = scenario(&[("sysroot.stdout", "")]);
    let CompilerCheck::Unreadable(nothing) = compiler_check(&silent.cargo) else {
        panic!("an empty sysroot is no missing component");
    };
    assert!(nothing.contains("printed no sysroot"), "{nothing}");
}

/// A compiler that is not installed is the gap the repository's toolchain task fills,
/// and one that exists and cannot be started is a check that could not be made.
#[test]
fn a_compiler_that_is_absent_or_unstartable_is_told_apart() {
    let absent = compiler_check(Path::new("/nonexistent/monochromatic-lint/rustc"));
    assert!(
        matches!(&absent, CompilerCheck::Missing(reason) if reason.contains("pants --no-pantsd run //:chromapm.install")),
        "{absent:?}"
    );
    let directory: Fixture = Fixture::new();
    let unstartable = compiler_check(&directory.path);
    assert!(
        matches!(&unstartable, CompilerCheck::Unreadable(reason) if reason.contains("did not start")),
        "{unstartable:?}"
    );
}
