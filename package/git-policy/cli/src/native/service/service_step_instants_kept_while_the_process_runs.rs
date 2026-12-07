//! What:
//!  The list of step instants a test build keeps while the process runs,
//!  and the read a control makes of the scopes its own fixture holds.
//! Why:
//!  `service_step_instants.rs` is called by the code a control drives,
//!  which a release build must not pay for,
//!  so the list itself stands in a file that no release build compiles
//!  (`rust/tests-in-sidecars` in `monochromatic-lint.config.jsonc`).
//!  The list is capped,
//!  because a module's run reaches thousands of steps
//!  through hundreds of connections of hundreds of fixtures,
//!  and a measurement never needs the oldest ones:
//!  a control reads its own fixture's steps as soon as the step it waits for has been reached.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entries = []; // { at: number; scope: string; name: string }
//! export function record(scope: string, name: string, detail: string) { entries.push({ at: performance.now(), scope, name: detail === '' ? name : `${name} ${detail}` }); if (entries.length > THE_MOST_KEPT) entries.splice(0, entries.length - THE_MOST_KEPT); }
//! export function stepsOfTheScopes(scopes: string[]) { return entries.filter((one) => scopes.includes(one.scope)); }
//! ```

use std::sync::{
    Mutex,
    OnceLock,
};
use std::time::Instant;

/// What:
///  The most entries the list holds:
///  sixteen thousand,
///  which is about two million bytes of the small records below,
///  and about thirteen steps for each of the thousand fixtures a run of a whole module makes.
/// Why:
///  The list is a test build's memory and nothing bounds a module's run but its tests,
///  so the oldest entries are dropped rather than the newest:
///  a control reads the steps of the fixture it is waiting on,
///  and those are the newest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_MOST_KEPT = 16_384;
/// ```
const THE_MOST_KEPT: usize = 16_384;

/// What:
///  One entry of the list:
///  the moment the step was reached,
///  the scope it was recorded under,
///  and the name of the step.
/// Why:
///  A control prints the moment as an offset from the first step it saw and the two texts as the step,
///  so one record has to carry all three.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entry = { at: number; scope: string; name: string };
/// ```
struct Entry {
    /// The moment,
    /// on the monotonic clock this process reads.
    at: Instant,
    /// The path of the fixture the step belongs to.
    scope: String,
    /// The step,
    /// as `<who>/<what>`,
    /// with the detail the caller had when it had one.
    name: String,
}

/// What:
///  The one list of this process,
///  made on the first step any test build records.
/// Why:
///  A static of the whole process is what lets a step reached on a service's thread be read by the control's thread.
///  Lock kept:
///  one list of the whole process,
///  because a step is recorded on whichever thread reached it and read on the control's,
///  and under the lock one entry is pushed or the oldest are dropped,
///  while the instant itself is read before the lock and nothing under it touches a disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let entries: Entry[] | undefined;
/// function theEntries() { return (entries ??= []); }
/// ```
fn the_entries() -> &'static Mutex<Vec<Entry>> {
    // The one place the list lives, made once: a `OnceLock` and not a `LazyLock`, because a build that records no step
    // must not make it at all.
    static ENTRIES: OnceLock<Mutex<Vec<Entry>>> = OnceLock::new();
    // What: `get_or_init` hands over the list that is there, or makes it with the closure and then hands it over.
    // Why:  Two threads that record their first step at once must end with one list and no lost entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (ENTRIES ??= new Mutex([]));
    // ```
    return ENTRIES.get_or_init(|| {
        return Mutex::new(Vec::new());
    });
}

/// What:
///  `record(scope, name, detail)` appends the step to the list,
///  and drops the oldest entries past the cap.
/// Why:
///  The instant is read at the step itself and before the lock,
///  so what a control measures is the step and not the wait for another thread's push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record('/tmp/hw-queued1234/s', 'client/connected', '')
/// ```
pub(super) fn record(
    scope: &std::path::Path,
    name: &str,
    detail: &str,
) {
    // What: The moment this step was reached, read before anything else this call does.
    // Why:  A control subtracts two of these, so a figure that held the lock's own wait would blame the step for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = performance.now();
    // ```
    let at: Instant = Instant::now();
    // What: The list is lent for the push only; a poisoned lock is read anyway.
    // Why:  A panic elsewhere in the run leaves the mutex poisoned, and a measurement that refused to read then would lose
    //       the very steps a red run needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = theEntries().lock(); // poisoned is still readable
    // ```
    let mut kept = the_entries()
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
    // What: The step's own text: the name alone, or the name and the detail the caller had, as `name detail`.
    // Why:  A test build pays for the copy; a release build pays for nothing, because it never reaches this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stepName = detail === '' ? name : `${name} ${detail}`;
    // ```
    let step_name: String = if detail.is_empty() {
        name.to_string()
    } else {
        format!("{name} {detail}")
    };
    // What: The entry holds owned copies of the scope and the step, because the caller's strings end with its call.
    // Why:  A control reads the entry long after the connection or the landing that recorded it has moved on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // kept.push({ at, scope, name: stepName });
    // ```
    kept.push(Entry {
        at,
        scope: scope.display().to_string(),
        name: step_name,
    });
    // What: How many entries stand past the cap at the front of the list, which the next line drops.
    // Why:  Dropping from the front keeps the newest steps, which are the ones a control waiting on a fixture reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const over = Math.max(0, kept.length - THE_MOST_KEPT);
    // ```
    let over: usize = kept.len().saturating_sub(THE_MOST_KEPT);
    if over > 0 {
        // What: `drain(..over)` removes the oldest entries and drops them at once.
        // Why:  A list that only grew would hold every step of a whole library's run in memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // kept.splice(0, over);
        // ```
        kept.drain(..over);
    }
}

/// What:
///  `steps_of_the_scopes(scopes)` answers the entries of those scopes,
///  oldest first,
///  each as its moment,
///  the scope it was recorded under,
///  and the name of the step.
/// Why:
///  A control names the scopes of its own fixture and nothing else,
///  so another control's steps of the same process never reach its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stepsOfTheScopes([socket, board]) // [['client/connect-began', 0], ['client/connected', 3], ...]
/// ```
pub(crate) fn steps_of_the_scopes(scopes: &[&std::path::Path]) -> Vec<(Instant, String, String)> {
    // What: The text of each scope, which every entry is compared with.
    // Why:  An entry keeps its scope as text, so the comparison is of the text a control computed from its fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wanted = scopes.map((one) => one.toString());
    // ```
    let wanted: Vec<String> = scopes
        .iter()
        .map(|one| {
            return one.display().to_string();
        })
        .collect();
    // The list is lent for the read only, and a poisoned lock is read as the record does.
    let kept = the_entries()
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
    // What: One copy of each entry whose scope a control asked for.
    // Why:  The list is lent, so a control that kept a borrow of it could not let another thread record a step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mine = kept.filter((one) => wanted.includes(one.scope)).map((one) => [one.at, one.scope, one.name]);
    // ```
    let mut mine: Vec<(Instant, String, String)> = kept
        .iter()
        .filter(|one| {
            return wanted.contains(&one.scope);
        })
        .map(|one| {
            return (one.at, one.scope.clone(), one.name.clone());
        })
        .collect();
    // What: `sort_by_key` puts the steps in the order they happened, whichever thread recorded each.
    // Why:  A client's step and the service's step of the same request are recorded on two threads, and their order is the
    //       measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mine.sort((a, b) => a.at - b.at);
    // ```
    mine.sort_by_key(|one| {
        return one.0;
    });
    return mine;
}
