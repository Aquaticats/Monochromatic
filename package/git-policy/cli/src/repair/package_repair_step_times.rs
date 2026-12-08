//! What:
//!  The steps one package repair measures,
//! and how long each of them took.
//! Why:
//!  The repair times its own steps and hands the durations back in its report,
//! so the program that keeps an add's timing record is the only writer of that record
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! "The repair reports its step times").
//! The repair measures on the task that drives it and on the blocking pool's workers,
//! so the times go into one value those lanes share,
//! rather than into a value each of them hands back to its caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const steps = new StepTimesMeasured(); // one per repair, shared by every lane
//! steps.note('repairCargo', spent); // one step ended
//! const taken = steps.taken(); // [name, spent][]
//! ```

/// Import the share of one value between the lanes of a repair,
/// so the last of them to end still writes into the one list.
use std::sync::Arc;
/// Import the lock that keeps one list safe from two lanes writing it at once.
use std::sync::Mutex;
/// Import the length of a stretch of work,
/// in whole nanoseconds and seconds.
use std::time::Duration;

/// What:
///  The steps one repair measured,
///  each with the time it took,
///  shared by the lanes that measure them.
///  A `struct` is a record with named fields,
///  as a TS object type is;
///  `#[derive(Clone)]` makes a copy of the handle share the one list rather than copy it.
/// Why:
///   Both lanes of the repair and the worker threads inside them finish steps at the same moment,
/// so the times wait in one list behind a lock and behind one share of it,
/// and the repair reads the list once,
///  after its last step ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StepTimesMeasured = { held: Mutex<[name: string, spent: number][]> };
/// const stepsOfTheOtherLane = steps; // one object, two names
/// ```
#[derive(Clone, Default)]
pub struct StepTimesMeasured {
    /// The steps taken so far,
    /// each the name the add's timing record keeps and how long that step was.
    /// `Arc` is the thread-safe share of one value;
    /// its sibling `Rc` shares within one thread only.
    held: Arc<Mutex<Vec<(String, Duration)>>>,
}

impl StepTimesMeasured {
    /// What:
    ///  Add one finished step,
    ///  under the name the add's timing record knows it by.
    /// Why:
    ///   A name is summed over every step that took it,
    /// so a name entered on several threads costs one entry each and the record adds them up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// note(name: string, spent: number): void { this.held.push([name, spent]); }
    /// ```
    pub(super) fn note(
        &self,
        name: &str,
        spent: Duration,
    ) {
        // A lock another thread poisoned takes no step here, and `taken` then answers no step at all, because a
        //  poisoned lock gives nothing back; the times are debug output either way.
        if let Ok(mut held) = self.held.lock() {
            // What: `name.to_owned()` copies the borrowed `&str` into an owned `String` this list keeps.
            // Why:  the caller's name may be a temporary, and the record is read after the repair returns.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // held.push([name, spent]);
            // ```
            held.push((name.to_owned(), spent));
        }
    }

    /// What:
    ///  The steps measured,
    ///  in the order they ended.
    /// Why:
    ///   The report carries them to the program,
    ///  which writes each one in the add's timing record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// taken(): [string, number][] { return this.held; }
    /// ```
    pub(super) fn taken(&self) -> Vec<(String, Duration)> {
        // What: `match` picks one of the two shapes `lock` answers with: the guard, or a lock left poisoned.
        // Why:  a poisoned lock is no reason to lose the repair's report;
        //       the times are debug output, so nothing is reported in their place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return held; } catch { return []; }
        // ```
        return match self.held.lock() {
            // What: `held.clone()` copies the list out from behind the borrow of the lock.
            // Why:  the guard is dropped when this expression ends, and the caller keeps the list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [...held];
            // ```
            Ok(held) => held.clone(),
            // What: `Vec::new()` is an empty list, the list type's constructor.
            // Why:  a repair whose lock was poisoned still answers a report, with no steps in it.
            Err(_poisoned) => Vec::new(),
        };
    }
}
