//! What:
//!  Controls for the library's own stop of a child its caller owns:
//!  a child that ended by itself before the stop was asked for,
//!  and the value a stop runs once the child and everything below it are gone.
//! Why:
//!  The stop holds the child it ends,
//!  so the only number it can signal is one the kernel gave that child and has not taken back:
//!  a value whose child was already collected names no process at all,
//!  and a stop over one must end at once and leave every other process of the run alone.
//!  A stop that read a number at stopping time is the shape this control excludes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const owned = adopt(sh('true')); await delay(200); await stopOwnedChild(owned, after); // nothing else is signalled
//! ```

use super::*;
use crate::process::child_awaited_through_a_pidfd::adopt;
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicU32,
    Ordering,
};

/// What:
///  Counts the runs of one caller's after-stop value,
///  which a stop runs once and only once.
/// Why:
///  A stop that ran the value twice would sweep twice,
///  and a stop that never ran it would leave what the caller asked for undone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Counted implements AfterTheStop { runs = 0; afterTheStop() { this.runs += 1; } }
/// ```
struct CountedAfterTheStop {
    /// How many times the stop ran the value.
    runs: AtomicU32,
}

/// What the watch runs once a stop has ended the step's child.
impl AfterTheStop for CountedAfterTheStop {
    /// Count this run.
    fn after_the_stop(&self) {
        let _previous: u32 = self.runs.fetch_add(1, Ordering::SeqCst);
    }
}

/// What:
///  A child that ends by itself long before the stop is asked for.
///  `sh` runs `true` and exits,
///  and the value that owns it is kept unreaped,
///  which is the state a step that landed is in until its own wait collects it.
/// Why:
///  The stop must find that child gone rather than signal the number it had,
///  because after the reap the kernel may give that number to another command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = sh('-c', 'exec true');
/// ```
fn a_child_that_ends_by_itself() -> Child {
    return crate::testing::test_support::spawn_owned(
        Command::new("sh")
            .arg("-c")
            .arg("exec true")
            .stdin(Stdio::null()),
    )
    .expect("a child that ends by itself");
}

/// Whether a process number names no process any more,
/// which is how a collected child and one that never existed both look.
fn is_gone(number: i32) -> bool {
    return crate::process::process_tree::member_read(number)
        == crate::process::process_tree::MemberRead::Gone;
}

/// What:
///  A stop of a child that ended by itself ends at once,
///  leaves every other process of this run alive,
///  and runs its caller's value exactly once.
/// Why:
///  The grace the stop gives a child is five seconds,
///  so a stop that waited it out over a child that had already ended would hold a commit for that long for nothing;
///  and a stop that signalled the number such a child had would reach whatever the kernel gave that number next.
///  The bystander is this control's own long-running child,
///  so a signal that reached it would end a process the stop never started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bystander = sh('sleep 600'); const owned = adopt(sh('-c', 'exec true')); await delay(200);
/// const after = new Counted(); const began = now(); await stopOwnedChild(owned, after);
/// expect(now() - began).toBeLessThan(2000); expect(bystanderAlive()).toBe(true); expect(after.runs).toBe(1);
/// ```
#[cfg(unix)]
#[test]
fn a_stop_of_a_child_that_ended_by_itself_ends_at_once_and_runs_the_value_once() {
    // A long-running child of this control, which no stop of this control may signal.
    let mut bystander: Child = crate::testing::test_support::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a bystander of this control");
    let before: i32 = i32::try_from(bystander.id()).expect("a process number");
    // The value that owns the child that ends by itself, taken while its number is certainly its own.
    let step: Child = a_child_that_ends_by_itself();
    let number: i32 = i32::try_from(step.id()).expect("a process number");
    let owned: OwnedChild = adopt(step);
    // The child ends on its own, and this control leaves it unreaped as its own wait would:
    //  the number still names that child, and the stop's own reap is the one that collects it.
    std::thread::sleep(Duration::from_millis(200));
    let after: Arc<CountedAfterTheStop> = Arc::new(CountedAfterTheStop {
        runs: AtomicU32::new(0),
    });
    let handed: Option<Arc<dyn AfterTheStop>> = Some(after.clone());
    let began: Instant = Instant::now();
    crate::foundation::lazy_runtime::run_on_runtime(async move {
        stop_owned_child(owned, handed).await;
    })
    .expect("the runtime runs the stop");
    let waited: Duration = began.elapsed();
    assert!(
        waited < STOP_GRACE,
        "the stop waited a grace out over a child that had already ended: {waited:?}"
    );
    assert!(
        is_gone(number),
        "the child the stop owned was not collected by it"
    );
    assert!(
        !is_gone(before),
        "the stop signalled a process of this control that it never started"
    );
    assert_eq!(
        after.runs.load(Ordering::SeqCst),
        1,
        "the stop ran the caller's value once"
    );
    // The bystander is ended by this control and collected inside a ceiling, so no wait of this control is unbounded.
    let _killed: std::io::Result<()> = bystander.kill();
    let _collected = crate::process::child_waited_for_within_a_ceiling::wait_within(
        bystander,
        STOP_GRACE,
    );
}
