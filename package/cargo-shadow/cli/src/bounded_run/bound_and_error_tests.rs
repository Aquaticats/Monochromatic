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
    REAP_BOUND,
    QUIESCE_BOUND,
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
    assert!(deadline > limit, "the deadline does not lie after the bound");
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
    );

    let seconds: u64 = CARGO_CALL_SECONDS + REAP_BOUND.as_secs() + QUIESCE_BOUND.as_secs();
    assert_eq!(
        runtime_max_of(&launch),
        format!("--property=RuntimeMaxSec={seconds}s")
    );
    assert!(
        arguments_of(&launch).contains(&format!("--unit={}", planned.unit().trim_end_matches(".scope"))),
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
    let launch: Command = planned.launcher(&route(), &Command::new("true"), false, deadline);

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
    wait_up_to,
    wait_until,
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
