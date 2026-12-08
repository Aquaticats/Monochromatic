//! What:
//!  Controls for the library's own stop of a child its caller owns:
//!  a child that ended by itself before the stop was asked for,
//!  and the value a stop runs once the child and everything below it are gone.
//! Why:
//!  The grace the stop gives a child is five seconds,
//!  so a stop over a child that had already ended must answer at once
//!  and must collect it,
//!  and the value a caller handed in must run once and only once.
//! What this file does NOT show,
//! and why:
//!
//!  that the stop's signal goes through the descriptor taken while the child was this process's own unreaped one
//!  rather than to a number read at stopping time.
//!  A control cannot make the kernel give a collected child's number to another process while the test holds that child
//!  unreaped,
//! which is the very fact the descriptor rests on,
//!
//!  so the claim is the one `child_watch_signalling_only_the_child_that_was_started` states and controls
//!  (a pin taken at a start over a live process,
//! and a pin whose process has gone),
//!
//!  and this file's own assertions are the ones its name and its doc make.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const owned = adopt(sh('true')); await delay(200); await stopOwnedChild(owned, after); // nothing else is signalled
//! ```

use super::*;
use crate::process::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
use crate::process::child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started::stop_owned_child;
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
///  A child this control starts and ends itself,
///  started with the standard library's own `spawn` because the crate's test helper is a file of the program's
///  that a file placed in this library may not name
///  (`source_guard/no_lifted_library_file_names_a_program_push_stop_its_locks_or_its_waits.txt` keeps this start).
/// Why:
///  Both children of this file are ended and collected here,
///  so nothing of theirs can outlive the control,
///  which is what the helper exists for elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = new Command(program).args(rest).stdin(null).spawn();
/// ```
fn spawn_for_this_control(arguments: &[&str]) -> Child {
    return Command::new(arguments[0])
        .args(&arguments[1..])
        .stdin(Stdio::null())
        .spawn()
        .expect("a child of this control");
}

/// Whether a process number names no process any more,
/// which is how a collected child and one that never existed both look.
fn is_gone(number: i32) -> bool {
    return crate::process::process_tree::member_read(number)
        == crate::process::process_tree::MemberRead::Gone;
}

/// What:
///  A stop of a child that ended by itself ends at once,
///  collects that child,
///  leaves another process of this run that it never started alive,
///  and runs its caller's value exactly once.
/// Why:
///  The grace the stop gives a child is five seconds,
///  so a stop that waited it out over a child that had already ended would hold a commit for that long for nothing.
///  The bystander is a long-running child of this control,
///  so a signal the stop sent beyond the child it owns would end a process of the run the stop never started.
///  A value that did not run,
/// or ran twice,
/// is what the counter would show.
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
    let mut bystander: Child = spawn_for_this_control(&["sleep", "600"]);
    let before: i32 = i32::try_from(bystander.id()).expect("a process number");
    // The value that owns the child that ends by itself, taken while its number is certainly its own.
    let step: Child = spawn_for_this_control(&["sh", "-c", "exec true"]);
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
    let _collected =
        crate::process::child_waited_for_within_a_ceiling::wait_within(bystander, STOP_GRACE);
}
