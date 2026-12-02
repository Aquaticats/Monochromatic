//! The tests of a call's bound as the deadline the manager is given for its scope:
//! the rule that composes it,
//! the argument the launcher builds from it,
//! and the two edges the manager's own parser sets (a span that does not fit,
//! and one with microseconds).

/// What:
/// `use crate::bounded_run::{Bound, REAP_BOUND, QUIESCE_BOUND, CARGO_CALL_SECONDS};` imports the bound type,
/// the two waits the run's own stop spends,
/// and a real call's bound.
/// Why:
/// The rule is read against the waits it composes,
/// and against the bound a cargo call carries today.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bound, REAP_BOUND, QUIESCE_BOUND, CARGO_CALL_SECONDS } from './bound_and_error.ts';
/// ```
use crate::bounded_run::{
    Bound,
    QUIESCE_BOUND,
    REAP_BOUND,
};
/// What:
/// `use crate::bounded_run::{output_within, use_route_settings_for_test};` imports the whole run a call makes
/// and the override that gives this thread its own route.
/// Why:
/// The control of the wire from a bound to the scope's deadline drives the run itself,
/// with a stand-in launcher in place of `systemd-run`,
/// because a launcher built by hand is what left that wire held by nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputWithin, useRouteSettingsForTest } from '../bounded_run.ts';
/// ```
use crate::bounded_run::{
    output_within,
    use_route_settings_for_test,
};
/// What:
/// `use crate::cargo_run::CARGO_CALL_SECONDS;` imports the bound of one cargo call.
/// Why:
/// A test that shows the value a real call gets must read the number the run reads,
/// not repeat it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CARGO_CALL_SECONDS } from '../../cargo_run.ts';
/// ```
use crate::cargo_run::CARGO_CALL_SECONDS;
/// What:
/// `use crate::control_group::RouteSettings;` imports the settings one discovery of a route is made with.
/// Why:
/// The stand-in launcher is named in them,
/// and every other setting stays this host's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RouteSettings } from '../control_group.ts';
/// ```
use crate::control_group::RouteSettings;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and the owned path.
/// Why:
/// The stand-in writer is lent a directory and answers the path of the program it wrote there.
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
/// `use std::process::Command;` imports a program about to be started.
/// Why:
/// The launcher is built around a program,
/// and the tests only read the arguments of what it builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a spawn recipe
/// ```
use std::process::Command;
/// What:
/// `use std::sync::Arc;` imports a value shared between owners and freed when the last one drops.
/// Why:
/// The route's limits are shared that way,
/// so a fixture route must hold the same shape.
/// Its siblings are `Rc<T>`,
/// which cannot cross a thread,
/// and `Box<T>`,
/// which has one owner and no counting;
/// `Arc` is the one the route already uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a plain object reference: TS counts references for you
/// ```
use std::sync::Arc;
/// What:
/// `use std::time::Duration;` imports a span of time.
/// Why:
/// Every value these tests compare is a span,
/// and the edge cases are the largest span and one with a fraction of a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number of milliseconds
/// ```
use std::time::Duration;

/// What:
/// `use crate::control_group::{ControlGroup, Route, View};` imports the scope,
/// its route,
/// and the mount-and-inode pair a route records.
/// Why:
/// The launcher is a method of the scope and reads the route for the program that asks the manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ControlGroup, Route, View } from '../control_group.ts';
/// ```
use crate::control_group::{
    ControlGroup,
    Route,
    View,
};
/// What:
/// `use crate::inherited_limits::InheritedLimits;` imports the caller's limits.
/// Why:
/// A route holds them,
/// and a fixture route with none keeps the launcher's arguments short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { InheritedLimits } from '../inherited_limits.ts';
/// ```
use crate::inherited_limits::InheritedLimits;

/// A route with no limits and a slice path that names no file on this machine.
fn route() -> Route {
    return Route {
        systemd_run: "systemd-run".to_string(),
        systemctl: "systemctl".to_string(),
        slice: "app.slice".to_string(),
        slice_dir: "/sys/fs/cgroup/app.slice".into(),
        namespace: 1,
        slice_view: View {
            mount: 1,
            inode: 1,
        },
        limits: Arc::new(InheritedLimits::default()),
    };
}

/// A bound of one call,
/// with words nothing here reads.
fn bound(limit: Duration) -> Bound {
    return Bound {
        limit,
        what: "the test's command".to_string(),
        rerun: "run-the-test-command-again".to_string(),
    };
}

/// The arguments of a launcher,
/// as text.
fn arguments_of(command: &Command) -> Vec<String> {
    return command
        .get_args()
        .map(|argument| {
            return argument.to_string_lossy().to_string();
        })
        .collect();
}

/// The one `--property=RuntimeMaxSec=` argument of a launcher.
fn runtime_max_of(command: &Command) -> String {
    let found: Vec<String> = arguments_of(command)
        .into_iter()
        .filter(|argument| {
            return argument.starts_with("--property=RuntimeMaxSec=");
        })
        .collect();
    assert_eq!(found.len(), 1, "one deadline per scope: {found:?}");
    return found[0].clone();
}

/// The rule:
/// the deadline is the call's own bound and then the waits the run's own stop spends,
/// so no number is typed here and a healthy run always ends inside its own bound first.
#[test]
fn a_scope_deadline_is_the_call_bound_plus_the_waits_of_its_own_stop() {
    let limit: Duration = Duration::from_secs(7);
    let deadline: Duration = bound(limit).scope_runtime_max();

    assert_eq!(deadline, limit + REAP_BOUND + QUIESCE_BOUND);
    assert!(
        deadline > limit,
        "the deadline does not lie after the bound"
    );
}

/// A cargo call's scope:
/// the property is on the command the launcher builds,
/// and its value follows the rule and no other.
#[test]
fn a_cargo_call_s_launcher_carries_its_deadline_as_a_property() {
    let planned: ControlGroup = ControlGroup::plan(&route()).expect("a scope name");
    let launch: Command = planned.launcher(
        &route(),
        &Command::new("true"),
        false,
        bound(Duration::from_secs(CARGO_CALL_SECONDS)).scope_runtime_max(),
        None,
    );

    let seconds: u64 = CARGO_CALL_SECONDS + REAP_BOUND.as_secs() + QUIESCE_BOUND.as_secs();
    assert_eq!(
        runtime_max_of(&launch),
        format!("--property=RuntimeMaxSec={seconds}s")
    );
    assert!(
        arguments_of(&launch).contains(&format!(
            "--unit={}",
            planned.unit().trim_end_matches(".scope")
        )),
        "the deadline did not travel with the scope it belongs to"
    );
}

/// A span with microseconds keeps them,
/// because two bounds a fraction of a second apart must not become one deadline.
#[test]
fn a_deadline_with_a_fraction_of_a_second_keeps_its_microseconds() {
    let planned: ControlGroup = ControlGroup::plan(&route()).expect("a scope name");
    let limit: Duration = Duration::from_millis(1_500);
    let deadline: Duration = bound(limit).scope_runtime_max();
    let launch: Command = planned.launcher(&route(), &Command::new("true"), false, deadline, None);

    let whole: u64 = deadline.as_secs();
    let micros: u32 = deadline.subsec_micros();
    assert_ne!(micros, 0, "this case must land between two whole seconds");
    assert_eq!(
        runtime_max_of(&launch),
        format!("--property=RuntimeMaxSec={whole}.{micros:06}s")
    );
}

/// A call with no finite bound of its own gets the largest deadline the manager's parser holds,
/// never a scope with no deadline at all:
/// `9223372036854775808us` is the value it refused on 2026-11-30.
#[test]
fn a_bound_that_does_not_fit_takes_the_largest_deadline_the_manager_holds() {
    let planned: ControlGroup = ControlGroup::plan(&route()).expect("a scope name");
    let launch: Command = planned.launcher(
        &route(),
        &Command::new("true"),
        false,
        bound(Duration::MAX).scope_runtime_max(),
        None,
    );

    let largest: Duration = Duration::from_micros(i64::MAX as u64);
    assert_eq!(
        runtime_max_of(&launch),
        format!(
            "--property=RuntimeMaxSec={}.{:06}s",
            largest.as_secs(),
            largest.subsec_micros()
        )
    );
}

/// What:
/// `use crate::cgroup_test_support::{STATE_WAIT, TestScope, start_in_scope_with_deadline, wait_up_to, wait_until};`
/// imports the wait a test gives a state,
/// the scope a fixture keeps,
/// the start that takes the deadline,
/// and the two waits.
/// Why:
/// The real-scope control below ends by the manager's clock,
/// so it reads the same patience every other scope test uses instead of a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STATE_WAIT, TestScope, startInScopeWithDeadline, waitUpTo, waitUntil } from '../cgroup_test_support.ts';
/// ```
use crate::cgroup_test_support::{
    STATE_WAIT,
    TestScope,
    start_in_scope_with_deadline,
    wait_until,
    wait_up_to,
};
/// What:
/// `use std::time::Instant;` imports a point on the monotonic clock,
/// which never jumps back.
/// Why:
/// The control measures how long the scope lived,
/// and a wall clock could step during it.
/// Its sibling is `SystemTime`,
/// the wall clock,
/// which is what a record of a moment needs and this measurement does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now()
/// ```
use std::time::Instant;

/// The manager ends a scope at the deadline it was given:
/// a scope whose program outlives the deadline by the longest wait this support gives a state is gone before the
/// program's own end,
/// so the only end it can have had is the deadline.
#[test]
fn a_scope_whose_program_outlives_the_deadline_is_ended_by_the_manager() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let limit: Duration = Duration::from_secs(3);
    let deadline: Duration = bound(limit).scope_runtime_max();
    let program: Duration = deadline + STATE_WAIT;
    let started: Instant = Instant::now();
    let scope: TestScope = start_in_scope_with_deadline(
        Command::new("sleep").arg(program.as_secs().to_string()),
        deadline,
    );
    wait_until("the program in the scope", &|| {
        return scope
            .group
            .members()
            .map(|found| {
                return !found.is_empty();
            })
            .unwrap_or(false);
    });

    let ended: bool = wait_up_to(deadline + STATE_WAIT, &|| {
        return !scope.group.directory().exists();
    });

    let lived: Duration = started.elapsed();
    assert!(
        ended,
        "the scope was still there {lived:?} after it was started, and its deadline was {deadline:?}"
    );
    assert!(
        lived < program,
        "the scope lived {lived:?}, which is its program's own end ({program:?}) and not the deadline"
    );
}

//region the bound reaches the scope through the run
// What the region covers:
// the wire from a call's bound to the deadline the manager is given,
// read off the arguments of the launcher a whole `output_within` call builds,
// rather than off a launcher a test built by hand.

/// The bound this region's runs carry,
/// and the value its two arms expect.
/// Why:
/// The two arms must be told apart by a reader at a glance,
/// and seven seconds is a number no other fixture here uses.
const THE_CALL_S_BOUND: Duration = Duration::from_secs(7);

/// What:
/// `fn a_recording_systemd_run(directory: &Path) -> PathBuf` writes a stand-in for `systemd-run` that appends the
/// arguments of every call to a file and answers the way a manager that made the scope answers.
/// Why:
/// The deadline is an argument of the launcher and nothing else says what it was,
/// so the only way to read it off a run is to have the launcher's own words kept.
/// It is a stand-in:
/// it makes no scope,
/// and no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRecordingSystemdRun(directory: string): string
/// ```
fn a_recording_systemd_run(directory: &Path) -> PathBuf {
    let program: PathBuf = directory.join("a-stand-in-for-systemd-run");
    let log: PathBuf = directory.join("the-arguments-it-was-given");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\nexit 0\n",
        log = log.display()
    );
    std::fs::write(&program, text).expect("write the stand-in launcher");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("make the stand-in launcher executable");
    return program;
}

/// What:
/// `fn the_deadline_a_run_gave_its_scope(directory: &Path) -> Option<String>` is the one `RuntimeMaxSec=` argument the
/// stand-in launcher of `output_within` was given.
/// Why:
/// `Some` names the value in the manager's own spelling,
/// and `None` is a run that armed no deadline at all,
/// which is the state this region's control is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theDeadlineARunGaveItsScope(directory: string): string | undefined
/// ```
fn the_deadline_a_run_gave_its_scope(directory: &Path) -> Option<String> {
    let log: PathBuf = directory.join("the-arguments-it-was-given");
    let written: String =
        std::fs::read_to_string(&log).expect("the stand-in launcher was never started");
    let found: Vec<String> = written
        .split_whitespace()
        .filter(|argument| {
            return argument.starts_with("--property=RuntimeMaxSec=");
        })
        .map(str::to_string)
        .collect();
    assert!(
        found.len() <= 1,
        "the launcher carried {} deadlines: {found:?}",
        found.len()
    );
    return found.into_iter().next();
}

/// What:
/// `fn a_call_whose_bound_is_a_whole_number_of_seconds_carries_it_to_its_scope()` is the control:
/// a run made through `output_within` gives its scope the deadline this call's bound asks for,
/// and that is the one the rule composes.
/// Why:
/// M-2 of the second pass:
/// every control of the deadline built its launcher by hand,
/// so the one line that carries a call's bound to the
/// manager was held by nothing;
/// replacing `bound.scope_runtime_max()` with `Duration::MAX` at that line left the whole suite green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a call whose bound is a whole number of seconds carries it to its scope', () => { ... })
/// ```
#[test]
fn a_call_whose_bound_is_a_whole_number_of_seconds_carries_it_to_its_scope() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let directory: tempfile::TempDir = crate::test_scratch::scratch();
    use_route_settings_for_test(Some(RouteSettings {
        systemd_run: a_recording_systemd_run(directory.path())
            .display()
            .to_string(),
        ..RouteSettings::default()
    }));

    let mut program: Command = Command::new("true");
    let run = output_within(&mut program, None, &bound(THE_CALL_S_BOUND));
    use_route_settings_for_test(None);

    assert!(
        run.is_ok(),
        "the run this control needs did not finish, so nothing was read off its launcher: {run:?}"
    );
    let wanted: u64 = THE_CALL_S_BOUND.as_secs() + REAP_BOUND.as_secs() + QUIESCE_BOUND.as_secs();
    assert_eq!(
        the_deadline_a_run_gave_its_scope(directory.path()),
        Some(format!("--property=RuntimeMaxSec={wanted}s")),
        "the deadline this call's bound asks for did not reach the scope the run made"
    );
}
//endregion
