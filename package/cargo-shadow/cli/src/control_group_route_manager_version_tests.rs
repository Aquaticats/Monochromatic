//! What:
//! Controls for the manager's version a route is gated on:
//! the reading of one `systemctl show --property=Version` answer,
//! and the question the discovery asks that manager.
//! What is not here:
//! a whole discovery,
//! because the gate sits after the question about the slice in `detect_route`,
//! and no folder of a scratch disk answers that question's own `statfs` about the cgroup v2 mount.
//! Why:
//! L-7 of the second pass:
//! the deadline is set on every scope with no check of the manager's version,
//! and a scope takes `RuntimeMaxSec=` only from systemd 244.
//! What an older manager does with the property is a refusal that fails the start
//! (`src/core/dbus-unit.c` and `src/core/dbus-manager.c` at v243),
//! so a host with such a manager would fail every command a run starts rather than only lose its deadline.
//! Every answer below is a stand-in where it is not this host's own capture,
//! and no claim about a real manager
//! rests on a stand-in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('the manager version a route is gated on', () => { it('a version is read from the leading number', ...) })
//! ```

/// What:
/// `use std::fs;` imports the file-system calls that write the stand-in manager and read its call log.
/// Why:
/// The stand-in is a program and what it was asked is a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
/// `use std::os::unix::fs::PermissionsExt;` imports the trait that sets a file's mode.
/// Why:
/// The stand-in manager has to be executable,
/// or the discovery reads it as one that is not installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and the owned path.
/// Why:
/// The fixture is lent its folder and owns the paths it builds there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a plain string in TS
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `use crate::control_group::{FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE, RouteSettings, Route, GroupUnavailable,
/// detect_route, the_manager_s_version, version_from_listing};` imports the gate under test and what it answers.
/// Why:
/// One arm of this control reads the answer to the version question alone,
/// and the other asks the whole discovery,
/// so both are driven here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE, detectRoute, theManagersVersion, versionFromListing } from '../control_group.ts'
/// ```
use crate::control_group::{
    GroupUnavailable,
    Route,
    RouteSettings,
    detect_route,
};
/// What:
/// `use crate::control_group_route_manager_version::{FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE, the_manager_s_version,
/// version_from_listing};` imports the gate itself,
/// the question it asks and the reading of the answer.
/// Why:
/// These are not part of what the control group module hands to the rest of the crate,
/// so a control of them names the module that owns them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE, theManagersVersion, versionFromListing } from './control-group-route-manager-version.ts'
/// ```
use crate::control_group_route_manager_version::{
    FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE,
    the_manager_s_version,
    version_from_listing,
};
/// What:
/// `use crate::test_scratch::scratch;` imports a disposable directory beside this crate's build output.
/// Why:
/// Every stand-in below is thrown away when its control ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test-scratch.ts';
/// ```
use crate::test_scratch::scratch;

/// What:
/// This host's own answer to the version question,
/// captured on 2026-11-30 with
/// `systemctl --user --no-ask-password show --property=Version`:
/// `Version=262.2-1-arch`.
/// Why:
/// The reading of a real answer is held against the manager that wrote it,
/// so the parse is not tested only on strings written by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIS_HOSTS_ANSWER = 'Version=262.2-1-arch\n'
/// ```
const THIS_HOSTS_ANSWER: &str = "Version=262.2-1-arch\n";

/// What:
/// `fn a_stand_in_that_answers_the_version(directory: &Path, version: u64) -> (String, PathBuf)` writes a manager that
/// answers the version question with `Version=<version>` and hands every other call to this host's own `systemctl`,
/// and answers its path and the log of its calls.
/// Why:
/// The gate is asked inside a whole discovery,
/// which asks the manager two other questions,
/// so the stand-in must answer those the way this host's manager does.
/// It is a stand-in for the version and nothing else:
/// no claim about a real manager's version rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aStandInThatAnswersTheVersion(dir: string, version: number): [string, string]
/// ```
fn a_stand_in_that_answers_the_version(
    directory: &Path,
    version: u64,
) -> (String, PathBuf) {
    let program: PathBuf = directory.join("a-stand-in-for-systemctl");
    let log: PathBuf = directory.join("the-calls-it-was-given");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\ncase \" $* \" in\n  *\"--property=Version\"*) printf 'Version={version}\\n'; exit 0 ;;\nesac\nexec systemctl \"$@\"\n",
        log = log.display()
    );
    fs::write(&program, text).expect("write the stand-in manager");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
        .expect("make the stand-in manager executable");
    return (program.display().to_string(), log);
}

/// What:
/// `fn a_version_is_read_from_the_leading_whole_number()` is the control of the reading:
/// this host's own capture reads as its whole number,
/// a manager's bare version reads as itself,
/// and an answer that holds no number is no answer.
/// Why:
/// The gate compares a number,
/// and a reading that turned `262.2-1-arch` into nothing would refuse every route on this host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a version is read from the leading whole number', () => { ... })
/// ```
#[test]
fn a_version_is_read_from_the_leading_whole_number() {
    assert_eq!(
        version_from_listing(THIS_HOSTS_ANSWER),
        Some(262),
        "this host's own answer was not read as the number the manager wrote"
    );
    assert_eq!(
        version_from_listing("Version=254.5-1ubuntu3\n"),
        Some(254),
        "a distribution's own spelling of a version was not read"
    );
    // The two shapes below are the floor itself and one release under it, built from the constant so a change to the
    // floor moves this arm with it.
    assert_eq!(
        version_from_listing(&format!(
            "Version={FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE}\n"
        )),
        Some(FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE),
        "the first version whose scopes take this run's deadline was not read as itself"
    );
    assert_eq!(
        version_from_listing(&format!(
            "Version={}\n",
            FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE - 1
        )),
        Some(FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE - 1),
        "the release under the floor was not read as itself"
    );
    // The shapes below are made up: they are the boundaries of the reading, not any manager's output.
    assert_eq!(version_from_listing("Version=\n"), None);
    assert_eq!(version_from_listing("Version=systemd\n"), None);
    assert_eq!(version_from_listing(""), None);
    assert_eq!(version_from_listing("Nothing=1\n"), None);
}

/// What:
/// `fn the_version_question_answers_the_number_a_stand_in_manager_states()` is the control of the question:
/// the one program start asks for `Version` on this account's manager and reads its answer.
/// Why:
/// The gate rests on this question being the manager's own version and not the version of the `systemctl` on `PATH`,
/// so the words it asks with are held too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the version question answers the number a stand-in manager states', () => { ... })
/// ```
#[test]
fn the_version_question_answers_the_number_a_stand_in_manager_states() {
    let directory: tempfile::TempDir = scratch();
    let (program, log) = a_stand_in_that_answers_the_version(directory.path(), 243);
    let settings: RouteSettings = RouteSettings {
        systemctl: program,
        ..RouteSettings::default()
    };

    assert_eq!(the_manager_s_version(&settings), Ok(243));
    let asked: String = fs::read_to_string(&log).unwrap_or_default();
    assert!(
        asked.contains("--user") && asked.contains("--no-ask-password") && asked.contains("Version"),
        "the version was not asked of this account's manager, or the ask could open a password dialog: {asked:?}"
    );
}

/// What:
/// `fn a_manager_older_than_the_scope_deadline_gets_no_route()` is the control of the gate:
/// a whole discovery whose manager states a version before the first one whose scopes take the deadline is refused,
/// and its words name both versions.
/// Why:
/// This is the finding itself:
/// without the gate the route is given and a scope carrying the deadline is refused by that manager,
/// so every command a run starts fails where the run could have taken the weaker path with one line.
/// The manager's answer stands in for a version through the seam the recovery's program override uses,
/// because no host of this suite runs a manager that old;
/// every other question is this host's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a manager older than the scope deadline gets no route', () => { ... })
/// ```
#[test]
fn a_manager_older_than_the_scope_deadline_gets_no_route() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let older: u64 = FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE - 1;
    crate::control_group_route_manager_version::use_manager_version_for_test(Some(older));

    let found: Result<Route, GroupUnavailable> = detect_route(&RouteSettings::default());
    crate::control_group_route_manager_version::use_manager_version_for_test(None);

    let Some(refusal) = found.err() else {
        panic!(
            "a route was given on a manager that states systemd {older}, and a scope takes this run's deadline only from \
             systemd {FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE}"
        );
    };
    assert!(
        refusal.reason.contains(&older.to_string())
            && refusal
                .reason
                .contains(&FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE.to_string()),
        "the refusal does not say which version this manager is and which one takes the deadline: {}",
        refusal.reason
    );
    assert!(
        !refusal.stops_the_call,
        "a manager too old for the deadline stopped the call, where a missing capability means the weaker path: {}",
        refusal.reason
    );
}

/// What:
/// `fn a_manager_new_enough_for_the_scope_deadline_is_given_the_route()` is the control's other arm:
/// the same discovery,
/// with the floor's own version armed,
/// answers a route.
/// Why:
/// A gate that refused every manager would pass the control above and break every host that can give a scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a manager new enough for the scope deadline is given the route', () => { ... })
/// ```
#[test]
fn a_manager_new_enough_for_the_scope_deadline_is_given_the_route() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    crate::control_group_route_manager_version::use_manager_version_for_test(Some(
        FIRST_MANAGER_VERSION_TAKING_A_SCOPE_DEADLINE,
    ));

    let found: Result<Route, GroupUnavailable> = detect_route(&RouteSettings::default());
    crate::control_group_route_manager_version::use_manager_version_for_test(None);

    assert!(
        found.is_ok(),
        "a manager at the floor's own version was refused the route this host can give: {found:?}"
    );
}
