//! What:
//!  Controls of the offline Dylint driver check against stub programs.
//! Why:
//!  The check decides between a skip and a run from three machine facts:
//!  the driver's version,
//!  the cargo cache and the active toolchain.
//!  Each fact is a stub's answer,
//!  so every branch runs without a network,
//!  a nightly toolchain or `cargo-dylint`:
//!  the stub `cargo` answers the offline resolution,
//!  another copy of the stub answers `rustup`,
//!  and a third copy sits in the driver directory as `dylint-driver`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a stale driver and a cold cache is missing', () => expect(driverState(cargo, site, lib, [6, 3, 0], warm)).toMatchObject({ kind: 'missing' }));
//! ```

use super::{
    DriverSite,
    DriverState,
    driver_state,
    probe_manifest,
    warm_command,
};
use crate::{
    closure::closure_driver_gaps::driver_gaps,
    closure::closure_driver_probe::parse_version,
    closure::closure_packages::ClosurePackage,
    closure::closure_stub_support::{
        Scenario,
        scenario,
        stub_cargo,
    },
    test_fs::Fixture,
};
use std::path::{
    Path,
    PathBuf,
};

/// The toolchain name that the `rustup` stub reports.
const TOOLCHAIN: &str = "nightly-fixture-toolchain";

/// How the caller shows the library directory in a reason.
const LIBRARY_NAME: &str = "lib-fixture";

/// The version of `cargo-dylint` in the controls.
const NEEDED: (u64, u64, u64) = (6, 3, 0);

/// The stub's answer files that make the offline resolution of the driver crate fail.
const COLD: [(&str, &str); 2] = [
    ("metadata.dylint-driver-probe.status", "101"),
    (
        "metadata.dylint-driver-probe.stderr",
        "     Locking 81 packages to highest compatible versions\nerror: failed to select a version for the requirement `dylint_driver = \"=6.3.0\"`\nmore\n",
    ),
];

/// The machine of one control:
/// a `cargo` stub,
/// a `rustup` stub and the directories below the `cargo` stub's scenario directory.
struct Machine {
    /// The stub that answers `cargo metadata`.
    cargo: Scenario,
    /// The stub that answers `rustup show active-toolchain`.
    rustup: Scenario,
    /// The library directory that `rustup` runs in.
    library: Fixture,
}

impl Machine {
    /// A machine whose `cargo` stub has the given answers and whose `rustup` names the fixture toolchain.
    fn new(cargo_answers: &[(&str, &str)]) -> Machine {
        return Machine {
            cargo: scenario(cargo_answers),
            rustup: scenario(&[("show.stdout", format!("{TOOLCHAIN} (default)\n").as_str())]),
            library: Fixture::new(),
        };
    }

    /// The driver directory.
    fn drivers(&self) -> PathBuf {
        return self.cargo.directory.join("drivers");
    }

    /// The scratch directory for the throwaway crate.
    fn scratch(&self) -> PathBuf {
        return self.cargo.directory.join("scratch");
    }

    /// The machine facts with every directory known.
    fn site(&self) -> DriverSite {
        return DriverSite {
            rustup: self.rustup.cargo.clone(),
            drivers: Some(self.drivers()),
            scratch: Some(self.scratch()),
        };
    }

    /// Install a driver for the fixture toolchain that answers `-V` with the given files.
    fn install_driver(
        &self,
        answers: &[(&str, &str)],
    ) {
        let directory: PathBuf = self.drivers().join(TOOLCHAIN);
        std::fs::create_dir_all(&directory).expect("driver directory");
        std::fs::hard_link(stub_cargo(), directory.join("dylint-driver")).expect("driver link");
        for (file, text) in answers {
            std::fs::write(directory.join(file), text).expect("driver answer");
        }
    }

    /// A package of the grouping below the library fixture's directory;
    /// the library directory exists,
    /// because `rustup` runs in it.
    fn package(
        &self,
        directory: &str,
        library: &str,
    ) -> ClosurePackage {
        std::fs::create_dir_all(self.library.path.join(library)).expect("library directory");
        return ClosurePackage {
            manifest: self.library.path.join(directory).join("Cargo.toml"),
            library: self.library.path.join(library),
            configuration: String::from("monochromatic-lint.config.jsonc"),
        };
    }

    /// Ask for the state of the driver with the machine's own facts.
    fn state(&self) -> DriverState {
        return driver_state(
            &self.cargo.cargo,
            &self.site(),
            &self.library.path,
            LIBRARY_NAME,
            NEEDED,
            "WARM",
        );
    }
}

/// A plain dotted version is read from the last word,
/// and anything else is not a version.
#[test]
fn versions_are_read_from_the_last_word() {
    assert_eq!(parse_version("cargo-dylint 6.3.0\n"), Some((6, 3, 0)));
    assert_eq!(parse_version("dylint-driver 10.20.30"), Some((10, 20, 30)));
    assert_eq!(parse_version("6.3.0"), Some((6, 3, 0)));
    assert_eq!(parse_version(""), None);
    assert_eq!(parse_version("   \n"), None);
    assert_eq!(parse_version("cargo-dylint"), None);
    assert_eq!(parse_version("cargo-dylint 6.3"), None);
    assert_eq!(parse_version("cargo-dylint 6.3.0.1"), None);
    assert_eq!(parse_version("cargo-dylint 6.3.0-rc.1"), None);
    assert_eq!(parse_version("cargo-dylint 6.x.0"), None);
    assert_eq!(parse_version("cargo-dylint -6.3.0"), None);
}

/// The throwaway crate pins the version exactly,
/// as `cargo-dylint` does,
/// and stays out of any enclosing workspace.
#[test]
fn the_probe_crate_pins_the_driver_exactly() {
    let manifest: String = probe_manifest("6.3.0");
    assert!(
        manifest.contains("dylint_driver = { version = \"=6.3.0\" }"),
        "{manifest}"
    );
    assert!(manifest.contains("\n[workspace]\n"), "{manifest}");
    assert!(manifest.contains("anyhow = \"1.0\""), "{manifest}");
    assert!(manifest.contains("env_logger = \"0.11\""), "{manifest}");
}

/// The warm command unsets the offline variable and checks one package with the library.
#[test]
fn the_warm_command_runs_without_the_offline_variable() {
    assert_eq!(
        warm_command("lint lib", "my pkg/Cargo.toml"),
        "env --unset=CARGO_NET_OFFLINE cargo dylint --path lint lib --manifest-path my pkg/Cargo.toml -- --locked"
    );
}

/// A driver as new as `cargo-dylint` is reused:
/// nothing is resolved,
/// and the toolchain comes from `rustup show active-toolchain` run in the library.
#[test]
fn a_current_driver_is_ready_without_resolving_anything() {
    let machine: Machine = Machine::new(&COLD);
    machine.install_driver(&[("-V.stdout", "dylint-driver 6.3.0\n")]);
    assert_eq!(machine.state(), DriverState::Ready);
    assert!(
        machine.cargo.calls().is_empty(),
        "{:?}",
        machine.cargo.calls()
    );
    assert_eq!(
        machine.rustup.calls(),
        vec![String::from(
            "show|show active-toolchain| RUSTUP_AUTO_INSTALL=0"
        )]
    );
}

/// A driver newer than `cargo-dylint` is also reused.
#[test]
fn a_newer_driver_is_ready() {
    let machine: Machine = Machine::new(&COLD);
    machine.install_driver(&[("-V.stdout", "dylint-driver 6.10.0\n")]);
    assert_eq!(machine.state(), DriverState::Ready);
}

/// An outdated driver with a cold cache is missing,
/// and the reason names the toolchain,
/// both versions,
/// the driver path,
/// the warm command and the first error line of cargo's message only.
#[test]
fn an_outdated_driver_and_a_cold_cache_are_missing() {
    let machine: Machine = Machine::new(&COLD);
    machine.install_driver(&[("-V.stdout", "dylint-driver 6.2.0\n")]);
    let DriverState::Missing(reason) = machine.state() else {
        panic!("the driver should be missing");
    };
    assert!(reason.contains(TOOLCHAIN), "{reason}");
    assert!(reason.contains("reports version 6.2.0"), "{reason}");
    assert!(reason.contains("6.3.0 of cargo-dylint"), "{reason}");
    assert!(reason.contains("`dylint_driver` 6.3.0"), "{reason}");
    assert!(reason.contains("`WARM`"), "{reason}");
    assert!(reason.contains("which this linter does not do"), "{reason}");
    assert!(
        reason.contains(
            machine
                .drivers()
                .join(TOOLCHAIN)
                .join("dylint-driver")
                .to_string_lossy()
                .as_ref()
        ),
        "{reason}"
    );
    assert!(
        reason.contains("failed to select a version for the requirement"),
        "{reason}"
    );
    assert!(
        reason.contains("Cargo's error: failed to select")
            && !reason.contains("more")
            && !reason.contains("Locking"),
        "only the first error line of cargo's message is quoted, not its progress notes: {reason}"
    );
}

/// A refusal whose message carries no `error` line is quoted whole,
/// and one with no output at all says so;
/// neither names a crate the cache lacks,
/// so both are checks that could not be made.
#[test]
fn a_probe_failure_without_an_error_line_quotes_what_there_is() {
    let plain: Machine = Machine::new(&[
        ("metadata.dylint-driver-probe.status", "101"),
        ("metadata.dylint-driver-probe.stderr", "plain words\nmore\n"),
    ]);
    let DriverState::Unknown(reason) = plain.state() else {
        panic!("a failure that names no missing crate is no skip");
    };
    assert!(reason.ends_with("fetch:\nplain words\nmore"), "{reason}");
    let silent: Machine = Machine::new(&[("metadata.dylint-driver-probe.status", "101")]);
    let DriverState::Unknown(none) = silent.state() else {
        panic!("a silent failure is no skip");
    };
    assert!(none.ends_with(":\nnone"), "{none}");
}

/// A missing driver with a cold cache is missing,
/// and the reason says the driver is absent.
#[test]
fn an_absent_driver_and_a_cold_cache_are_missing() {
    let machine: Machine = Machine::new(&COLD);
    let DriverState::Missing(reason) = machine.state() else {
        panic!("the driver should be missing");
    };
    assert!(
        reason.contains("is absent (cargo-dylint is 6.3.0)"),
        "{reason}"
    );
}

/// A driver that fails to report its version counts as outdated,
/// as it does for `cargo-dylint`.
#[test]
fn a_driver_that_fails_or_prints_no_version_is_outdated() {
    let failing: Machine = Machine::new(&COLD);
    failing.install_driver(&[("-V.status", "1"), ("-V.stdout", "dylint-driver 9.9.9\n")]);
    assert!(matches!(failing.state(), DriverState::Missing(_)));
    let silent: Machine = Machine::new(&COLD);
    silent.install_driver(&[]);
    assert!(matches!(silent.state(), DriverState::Missing(_)));
    let garbled: Machine = Machine::new(&COLD);
    garbled.install_driver(&[("-V.stdout", "dylint-driver six\n")]);
    assert!(matches!(garbled.state(), DriverState::Missing(_)));
}

/// An outdated or absent driver is acceptable when the cargo cache resolves the pinned crate,
/// because `cargo dylint` then builds it offline.
/// The resolution runs offline on the scratch crate,
/// which is removed afterwards.
#[test]
fn a_warm_cache_makes_a_stale_driver_ready() {
    let machine: Machine = Machine::new(&[]);
    machine.install_driver(&[("-V.stdout", "dylint-driver 6.2.0\n")]);
    assert_eq!(machine.state(), DriverState::Ready);
    let calls: Vec<String> = machine.cargo.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    let expected_prefix: &str = "metadata|metadata --offline --format-version 1 --manifest-path ";
    assert!(calls[0].starts_with(expected_prefix), "{}", calls[0]);
    assert!(
        calls[0].ends_with(
            format!(
                "driver-probe-{}/dylint-driver-probe/Cargo.toml| RUSTUP_AUTO_INSTALL=0",
                std::process::id()
            )
            .as_str()
        ),
        "{}",
        calls[0]
    );
    assert!(
        std::fs::read_dir(machine.scratch())
            .expect("the scratch directory exists")
            .next()
            .is_none(),
        "the throwaway crate is removed"
    );
    let absent: Machine = Machine::new(&[]);
    assert_eq!(absent.state(), DriverState::Ready);
}

/// A scratch directory that cannot be written is a check that could not be made,
/// not a skip,
/// and a missing scratch location is the same when the driver is not current.
#[test]
fn an_unwritable_or_unknown_scratch_is_unknown() {
    let machine: Machine = Machine::new(&COLD);
    std::fs::write(machine.scratch(), "a file, not a directory").expect("scratch is a file");
    let DriverState::Unknown(note) = machine.state() else {
        panic!("the check could not be made");
    };
    assert!(note.contains("cannot be written"), "{note}");
    assert!(machine.cargo.calls().is_empty());
    let none: Machine = Machine::new(&COLD);
    let site: DriverSite = DriverSite {
        scratch: None,
        ..none.site()
    };
    let DriverState::Unknown(unknown) = driver_state(
        &none.cargo.cargo,
        &site,
        &none.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("the check could not be made");
    };
    assert!(unknown.contains("no cache directory"), "{unknown}");
    let current: Machine = Machine::new(&COLD);
    current.install_driver(&[("-V.stdout", "dylint-driver 6.3.0\n")]);
    let ready: DriverState = driver_state(
        &current.cargo.cargo,
        &DriverSite {
            scratch: None,
            ..current.site()
        },
        &current.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    );
    assert_eq!(
        ready,
        DriverState::Ready,
        "a current driver needs no scratch"
    );
}

/// Without a known driver directory,
/// and with a missing `cargo` for the resolution,
/// the check could not be made.
/// Neither is a prerequisite the machine lacks:
/// nothing says a driver is absent,
/// and `cargo` answered the version probe just before.
#[test]
fn facts_that_cannot_be_read_make_the_check_unknown() {
    let machine: Machine = Machine::new(&COLD);
    let unlocated: DriverSite = DriverSite {
        drivers: None,
        ..machine.site()
    };
    let DriverState::Unknown(drivers) = driver_state(
        &machine.cargo.cargo,
        &unlocated,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("unknown");
    };
    assert!(drivers.contains("no driver directory"), "{drivers}");
    let DriverState::Unknown(no_cargo) = driver_state(
        Path::new("/nonexistent/monochromatic-lint/cargo"),
        &machine.site(),
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("unknown");
    };
    assert!(no_cargo.contains("cargo does not run"), "{no_cargo}");
}

/// The answer the installed `rustup show active-toolchain` gives in a directory whose toolchain file
/// names a toolchain the machine has not installed,
/// with `RUSTUP_AUTO_INSTALL=0`.
/// Copied from the capture
/// `doc/closure-check-a-run-that-checked-nothing-2026-11-28/arm-a-before/active-toolchain.txt`,
/// line 1.
const TOOLCHAIN_NOT_INSTALLED: &str = "error: override toolchain 'nightly-2026-11-21-x86_64-unknown-linux-gnu' is not installed: the toolchain file at '/work/repo/lint-closure/rust-toolchain.toml' specifies an uninstalled toolchain\n";

/// A `rustup` that reports the directory's toolchain as not installed is a missing prerequisite,
/// which the record gives a skip and the command that fills it.
/// The stand-in records the variable that keeps it from installing,
/// because a probe that let it install would answer as a machine where the toolchain is already there.
#[test]
fn a_toolchain_rustup_reports_as_not_installed_is_a_missing_prerequisite() {
    let machine: Machine = Machine::new(&COLD);
    let refused: Scenario = scenario(&[
        ("show.status", "1"),
        ("show.stderr", TOOLCHAIN_NOT_INSTALLED),
    ]);
    let refused_site: DriverSite = DriverSite {
        rustup: refused.cargo.clone(),
        ..machine.site()
    };
    let DriverState::Missing(uninstalled) = driver_state(
        &machine.cargo.cargo,
        &refused_site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("a toolchain the directory selects and the machine lacks is a skip");
    };
    assert!(
        uninstalled.contains("`rustup show active-toolchain` failed (exit status: 1)"),
        "the skip names the command that said it: {uninstalled}"
    );
    assert!(
        uninstalled.contains("`rustup toolchain install` in lib-fixture"),
        "{uninstalled}"
    );
    assert!(
        uninstalled.contains("specifies an uninstalled toolchain"),
        "{uninstalled}"
    );
    assert!(machine.cargo.calls().is_empty());
    assert_eq!(
        refused.calls(),
        vec![String::from(
            "show|show active-toolchain| RUSTUP_AUTO_INSTALL=0"
        )],
        "the probe tells rustup not to install the toolchain it names"
    );
}

/// A directory override that is not installed carries the same rustup phrase a toolchain file does,
/// and the advice may not claim a toolchain file names that toolchain.
/// The answer is built the way rustup 1.29.3 builds it
/// (`src/toolchain.rs`,
/// `ActiveSource::OverrideDb`,
/// whose sentence holds `specifies an uninstalled toolchain`).
#[test]
fn a_directory_override_that_is_not_installed_is_a_missing_prerequisite() {
    let machine: Machine = Machine::new(&COLD);
    let refused: Scenario = scenario(&[
        ("show.status", "1"),
        (
            "show.stderr",
            "error: override toolchain 'never-installed' is not installed: the directory override for '/w/lib-fixture' specifies an uninstalled toolchain\n",
        ),
    ]);
    let site: DriverSite = DriverSite {
        rustup: refused.cargo.clone(),
        ..machine.site()
    };
    let DriverState::Missing(reason) = driver_state(
        &machine.cargo.cargo,
        &site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("a directory override naming no installed toolchain is a missing prerequisite");
    };
    assert!(
        reason.contains("`rustup override set` does"),
        "the other source of the same phrase is named: {reason}"
    );
    assert!(
        !reason.contains("its own toolchain file names"),
        "a directory override has no toolchain file: {reason}"
    );
    assert!(
        reason.contains("`rustup toolchain install` in lib-fixture"),
        "{reason}"
    );
}

/// The answer the installed rustup 1.29.3 gives in a directory whose override names a custom toolchain
/// which is not linked,
/// captured 2026-11-29 with a scratch `RUSTUP_HOME` and no network
/// (`doc/closure-check-a-run-that-checked-nothing-2026-11-28/custom-override/active-toolchain.stderr`).
/// The same answer ended `rustup toolchain install` with no toolchain named
/// (`custom-override/install.stderr`),
/// and `rustup toolchain link mine <toolchain directory>` then made the same directory answer
/// `mine (directory override for '...')`
/// (`custom-override/after-link.stdout`).
/// The path inside it is under the test's fixture directory.
fn custom_toolchain_override(home: &Path) -> String {
    return format!(
        "error: override toolchain 'mine' is not installed: the directory override for '{}' specifies an uninstalled toolchain\n",
        home.join("rustup-override/custom-here").display()
    );
}

/// A directory override naming a custom toolchain carries the same phrase a toolchain file does,
///  and `rustup toolchain install` cannot create that toolchain:
///  the installed release answered the install with the same refusal,
///  and the link is the command that made the directory's selection answer.
///  So the skip names the link beside the install,
///  because rustup's own words cannot say which of the two names it is reading.
#[test]
fn a_custom_toolchain_override_is_offered_the_link_that_creates_it() {
    let machine: Machine = Machine::new(&COLD);
    let override_answer: String = custom_toolchain_override(machine.library.path.as_path());
    let refused: Scenario = scenario(&[
        ("show.status", "1"),
        ("show.stderr", override_answer.as_str()),
    ]);
    let site: DriverSite = DriverSite {
        rustup: refused.cargo.clone(),
        ..machine.site()
    };
    let DriverState::Missing(reason) = driver_state(
        &machine.cargo.cargo,
        &site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!(
            "a directory override naming a toolchain that is not linked is a missing prerequisite"
        );
    };
    assert!(
        reason.contains("`rustup toolchain link <name> <toolchain directory>`"),
        "the command that creates a custom toolchain is named: {reason}"
    );
    assert!(
        reason.contains("`rustup toolchain install` in lib-fixture"),
        "the command that installs a channel is still named: {reason}"
    );
}

/// A custom toolchain is linked rather than installed,
/// so its skip gives the link command and never an install that cannot create it.
/// The answer is built the way rustup 1.29.3 builds it
/// (`src/config.rs`,
/// the custom-toolchain arm).
#[test]
fn a_custom_toolchain_that_is_not_linked_is_a_missing_prerequisite() {
    let machine: Machine = Machine::new(&COLD);
    let refused: Scenario = scenario(&[
        ("show.status", "1"),
        (
            "show.stderr",
            "error: custom toolchain 'my-linked-toolchain' specified in override file '/w/rust-toolchain.toml' is not installed\n",
        ),
    ]);
    let site: DriverSite = DriverSite {
        rustup: refused.cargo.clone(),
        ..machine.site()
    };
    let DriverState::Missing(reason) = driver_state(
        &machine.cargo.cargo,
        &site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("a custom toolchain that is not linked is a missing prerequisite");
    };
    assert!(
        reason.contains("`rustup toolchain link <name> <toolchain directory>`"),
        "{reason}"
    );
    assert!(
        !reason.contains("`rustup toolchain install`"),
        "an install cannot create a custom toolchain: {reason}"
    );
}

/// The machine's default toolchain is filled by installing it,
/// and its skip must not claim a toolchain file names it.
/// The answer is rustup 1.29.3's own
/// (`src/toolchain.rs`,
/// `with_source`,
/// `ActiveSource::Default`).
#[test]
fn the_default_toolchain_that_is_not_installed_is_a_missing_prerequisite() {
    let machine: Machine = Machine::new(&COLD);
    let refused: Scenario = scenario(&[
        ("show.status", "1"),
        (
            "show.stderr",
            "error: override toolchain 'stable-x86_64-unknown-linux-gnu' is not installed: the default toolchain does not describe an installed toolchain\n",
        ),
    ]);
    let site: DriverSite = DriverSite {
        rustup: refused.cargo.clone(),
        ..machine.site()
    };
    let DriverState::Missing(reason) = driver_state(
        &machine.cargo.cargo,
        &site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("an uninstalled default toolchain is a missing prerequisite");
    };
    assert!(reason.contains("default toolchain"), "{reason}");
    assert!(
        reason.contains("`rustup toolchain install` in lib-fixture"),
        "{reason}"
    );
    assert!(
        !reason.contains("its own toolchain file names"),
        "the default case has no toolchain file that names it: {reason}"
    );
}

/// A default that names a linked custom toolchain is not installable,
/// and rustup builds the same default phrase for it
/// (`src/config.rs`,
/// `ensure_active_toolchain`'s `Toolchain::with_source` call,
/// whose refusal is the phrase above),
/// so the advice names the link and a new default beside the install.
#[test]
fn a_default_naming_a_linked_custom_toolchain_offers_the_link_and_a_new_default() {
    let machine: Machine = Machine::new(&COLD);
    let refused: Scenario = scenario(&[
        ("show.status", "1"),
        (
            "show.stderr",
            "error: override toolchain 'my-linked-toolchain' is not installed: the default toolchain does not describe an installed toolchain\n",
        ),
    ]);
    let site: DriverSite = DriverSite {
        rustup: refused.cargo.clone(),
        ..machine.site()
    };
    let DriverState::Missing(reason) = driver_state(
        &machine.cargo.cargo,
        &site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("an uninstalled default toolchain is a missing prerequisite");
    };
    assert!(
        reason.contains("`rustup toolchain link <name> <toolchain directory>`"),
        "the link is offered beside the install: {reason}"
    );
    assert!(
        reason.contains("`rustup default <toolchain>`"),
        "another default is offered: {reason}"
    );
}

/// A path that holds the words of an uninstalled toolchain is no such answer:
/// the parse failure it appears in is a check that could not be made.
/// The line is rustup 1.29.3's own
/// (`src/config.rs`,
/// the override-file parse error).
#[test]
fn a_toolchain_file_path_that_holds_the_phrase_is_not_a_skip() {
    let machine: Machine = Machine::new(&COLD);
    let refused: Scenario = scenario(&[
        ("show.status", "1"),
        (
            "show.stderr",
            "error: could not parse override file: '/w/tool is not installed/rust-toolchain.toml': error parsing override file: TOML parse error at line 2, column 12\n",
        ),
    ]);
    let site: DriverSite = DriverSite {
        rustup: refused.cargo.clone(),
        ..machine.site()
    };
    let DriverState::Unknown(reason) = driver_state(
        &machine.cargo.cargo,
        &site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("a parse failure is no missing toolchain");
    };
    assert!(reason.contains("could not parse override file"), "{reason}");
    assert!(!reason.contains("rustup toolchain install"), "{reason}");
}

/// The resolve probe tells `rustup` not to install a toolchain.
/// Without that line the stand-in refuses the call.
#[test]
fn the_resolve_probe_tells_rustup_not_to_install() {
    let machine: Machine = Machine::new(&[]);
    machine.install_driver(&[("-V.stdout", "dylint-driver 6.2.0\n")]);
    assert_eq!(machine.state(), DriverState::Ready);
    let calls: Vec<String> = machine.cargo.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(
        calls[0].ends_with("| RUSTUP_AUTO_INSTALL=0"),
        "the probe tells cargo not to install a toolchain: {}",
        calls[0]
    );
}

/// A resolve probe that fails without naming a crate the cache lacks is a check that could not be made,
/// quoting cargo's own line.
/// The answer is rustup 1.29.3's own for a proxy whose selection names nothing
/// (`rustup could not choose a version of cargo to run`).
#[test]
fn a_resolve_probe_that_names_no_missing_crate_is_a_check_that_could_not_be_made() {
    let machine: Machine = Machine::new(&[
        ("metadata.dylint-driver-probe.status", "101"),
        (
            "metadata.dylint-driver-probe.stderr",
            "error: rustup could not choose a version of cargo to run, try running `rustup default <toolchain>`\n\nCaused by:\n    no default toolchain configured\n",
        ),
    ]);
    let DriverState::Unknown(reason) = machine.state() else {
        panic!("a cargo rustup cannot choose is no cold cache");
    };
    assert!(
        reason.contains("rustup could not choose a version of cargo to run"),
        "cargo's own words are quoted: {reason}"
    );
    assert!(
        !reason.contains("cargo cache"),
        "the cache is not the cause: {reason}"
    );
}

/// A `rustup` that is not installed is a machine-wide gap that skips with the repository's own install task,
/// because no toolchain of the machine can be named without it.
#[test]
fn a_rustup_that_is_not_installed_is_a_machine_wide_skip() {
    let machine: Machine = Machine::new(&COLD);
    let absent_site: DriverSite = DriverSite {
        rustup: PathBuf::from("/nonexistent/monochromatic-lint/rustup"),
        ..machine.site()
    };
    let DriverState::Missing(missing) = driver_state(
        &machine.cargo.cargo,
        &absent_site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("a rustup that is not installed is a skip");
    };
    assert!(missing.contains("does not run"), "{missing}");
    assert!(
        missing.contains("pants --no-pantsd run //:chromapm.install"),
        "{missing}"
    );
}

/// A `rustup` that exists and refuses to name a toolchain is a check that could not be made,
/// whether it exits `0` saying nothing or fails to start at all:
/// nothing on this machine is known to be absent.
#[test]
fn a_rustup_that_cannot_answer_is_a_check_that_could_not_be_made() {
    let machine: Machine = Machine::new(&COLD);
    let silent: Scenario = scenario(&[]);
    let silent_site: DriverSite = DriverSite {
        rustup: silent.cargo.clone(),
        ..machine.site()
    };
    let DriverState::Unknown(nothing) = driver_state(
        &machine.cargo.cargo,
        &silent_site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("a rustup that names no toolchain is no skip");
    };
    assert!(nothing.contains("printed no toolchain"), "{nothing}");
    assert!(nothing.contains("exited 0"), "{nothing}");
    assert!(
        !nothing.contains("pants --no-pantsd run //:chromapm.install"),
        "{nothing}"
    );
    let directory: Fixture = Fixture::new();
    let unstartable_site: DriverSite = DriverSite {
        rustup: directory.path.clone(),
        ..machine.site()
    };
    let DriverState::Unknown(unstartable) = driver_state(
        &machine.cargo.cargo,
        &unstartable_site,
        &machine.library.path,
        LIBRARY_NAME,
        NEEDED,
        "WARM",
    ) else {
        panic!("a rustup that exists and cannot start is no skip");
    };
    assert!(unstartable.contains("did not start"), "{unstartable}");
    assert!(
        !unstartable.contains("pants --no-pantsd run //:chromapm.install"),
        "{unstartable}"
    );
}

/// Every failed answer of `rustup show active-toolchain` that does not say a toolchain is not installed
/// is a check that could not be made,
/// never a skip:
/// the machine is not known to lack anything the library's directory could install,
/// and the record keeps such a failure at status `2`.
/// Each sentence quotes the answer,
/// skipping a progress note that stands before the error.
#[test]
fn a_failed_rustup_answer_that_is_not_an_uninstalled_toolchain_is_a_check_that_could_not_be_made() {
    // What: the answers the installed rustup 1.29.3 gives, each captured with a scratch `RUSTUP_HOME`,
    // `RUSTUP_AUTO_INSTALL=0` and an unreachable network, beside what the sentence must quote.
    // Why: the three causes want the same state and their own words, and one of them prints a progress note first.
    let cases: [(&str, &str, &str); 4] = [
        // No toolchain file and no default toolchain.
        (
            "1",
            "error: no active toolchain\n",
            "error: no active toolchain",
        ),
        // A toolchain file that cannot be parsed as one; the rest of rustup's report is not quoted.
        (
            "1",
            "error: could not parse override file: '/work/repo/pkg/rust-toolchain.toml': error parsing override file: TOML parse error at line 2, column 12\n  |\n2 | channel = \"\n  |            ^\ninvalid basic string, expected `\"`\n",
            "could not parse override file",
        ),
        // `rustup` allowed to install, and the network unreachable: the error comes after a progress note.
        (
            "1",
            "info: syncing channel updates for nightly-2026-11-21-x86_64-unknown-linux-gnu\nerror: could not download file from 'https://static.rust-lang.org/dist/2026-11-21/channel-rust-nightly.toml.sha256': error downloading file\n",
            "error: could not download file",
        ),
        // A failure with nothing on standard error: a stand-in, because rustup 1.29.3 always says why.
        ("1", "", "printed nothing on standard error"),
    ];
    for (status, answer, quoted) in cases {
        let machine: Machine = Machine::new(&COLD);
        let failed: Scenario = scenario(&[("show.status", status), ("show.stderr", answer)]);
        let site: DriverSite = DriverSite {
            rustup: failed.cargo.clone(),
            ..machine.site()
        };
        let DriverState::Unknown(reason) = driver_state(
            &machine.cargo.cargo,
            &site,
            &machine.library.path,
            LIBRARY_NAME,
            NEEDED,
            "WARM",
        ) else {
            panic!("{answer} is a check that could not be made, not a skip");
        };
        assert!(reason.contains(quoted), "{quoted} missing in {reason}");
        assert!(
            !reason.contains("is not installed") && !reason.contains("rustup toolchain install"),
            "a cause that is not an uninstalled toolchain must not offer to install one: {reason}"
        );
        if answer.contains("info:") {
            assert!(
                reason.contains("error:"),
                "the error line is quoted: {reason}"
            );
            assert!(
                !reason.contains("info: syncing channel updates"),
                "a progress note is not what rustup said about the cause: {reason}"
            );
        }
        assert!(machine.cargo.calls().is_empty());
    }
}

/// A version line that is not readable is a note and no check runs,
/// and every library is recorded as a check that could not be made,
/// so a package the run then leaves unchecked names that cause.
#[test]
fn an_unreadable_cargo_dylint_version_is_a_note_and_a_recorded_cause() {
    let machine: Machine = Machine::new(&COLD);
    let found = driver_gaps(
        &[machine.package("a", "lib"), machine.package("b", "lib")],
        &machine.cargo.cargo,
        &machine.site(),
        "\n",
        &machine.library.path,
    );
    assert!(found.gaps.is_empty());
    assert_eq!(found.notes.len(), 1);
    assert!(
        found.notes[0].contains("printed no readable version"),
        "{:?}",
        found.notes
    );
    assert_eq!(found.unknown.len(), 1, "one library, one recorded cause");
    assert_eq!(found.unknown[0].library, machine.library.path.join("lib"));
    assert!(
        found.unknown[0]
            .reason
            .contains("printed no readable version"),
        "{}",
        found.unknown[0].reason
    );
    assert!(machine.rustup.calls().is_empty());
}

/// Packages that share a library are checked once and skipped together,
/// and the message names them as all packages.
#[test]
fn packages_of_one_library_share_one_gap() {
    let machine: Machine = Machine::new(&COLD);
    let found = driver_gaps(
        &[machine.package("a", "lib"), machine.package("b", "lib")],
        &machine.cargo.cargo,
        &machine.site(),
        "cargo-dylint 6.3.0\n",
        &machine.library.path,
    );
    assert_eq!(machine.rustup.calls().len(), 1, "one library, one check");
    assert_eq!(found.gaps.len(), 1);
    assert_eq!(found.gaps[0].library, machine.library.path.join("lib"));
    assert_eq!(found.gaps[0].subject, "all 2 package(s)");
    assert!(
        found.gaps[0]
            .reason
            .contains("`env --unset=CARGO_NET_OFFLINE cargo dylint --path lib --manifest-path a/Cargo.toml -- --locked`"),
        "{}",
        found.gaps[0].reason
    );
}

/// Libraries are checked one by one,
/// a ready one is not a gap,
/// and a gap that covers only some packages names them and the library.
#[test]
fn each_library_has_its_own_verdict() {
    let machine: Machine = Machine::new(&COLD);
    let found = driver_gaps(
        &[
            machine.package("a", "lib"),
            machine.package("b", "other"),
            machine.package("c", "other"),
        ],
        &machine.cargo.cargo,
        &machine.site(),
        "cargo-dylint 6.3.0\n",
        &machine.library.path,
    );
    assert_eq!(machine.rustup.calls().len(), 2);
    assert_eq!(found.gaps.len(), 2);
    assert_eq!(
        found.gaps[0].subject,
        "1 package(s) checked with the library lib"
    );
    assert_eq!(
        found.gaps[1].subject,
        "2 package(s) checked with the library other"
    );
    let ready: Machine = Machine::new(&COLD);
    ready.install_driver(&[("-V.stdout", "dylint-driver 6.3.0\n")]);
    let none = driver_gaps(
        &[ready.package("a", "lib")],
        &ready.cargo.cargo,
        &ready.site(),
        "cargo-dylint 6.3.0\n",
        &ready.library.path,
    );
    assert!(none.gaps.is_empty() && none.notes.is_empty());
}

/// A check that could not be made is a note that names the library.
#[test]
fn an_unknown_state_is_a_note_that_names_the_library() {
    let machine: Machine = Machine::new(&COLD);
    let unlocated: DriverSite = DriverSite {
        drivers: None,
        ..machine.site()
    };
    let found = driver_gaps(
        &[machine.package("a", "lib")],
        &machine.cargo.cargo,
        &unlocated,
        "cargo-dylint 6.3.0\n",
        &machine.library.path,
    );
    assert!(found.gaps.is_empty());
    assert!(
        found.notes[0].contains("for the library lib did not run: no driver directory"),
        "{:?}",
        found.notes
    );
}
