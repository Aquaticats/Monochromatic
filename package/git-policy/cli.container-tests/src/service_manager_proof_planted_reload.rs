//! What:
//!  The fixture's own planted manager-wide reload and the reading of what it did.
//! Why:
//!  Without a reload shown to end the unrelated desktop,
//!  the release's zero reload count would prove nothing about a manager that reads every unit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await plantedReload({ machine, steps, countedFrom });
//! ```

/// What:
///  `DesktopState` holds the stand-in's unit states and bus name owner,
///  `describe` prints it,
///  `desktop` reads it,
///  `is_alive` says whether it still runs,
///  `reload_duration` reduces a manager reload line to its duration tail,
///  and `reloads` lists the manager's finished-reload lines.
///  Their sibling reading the same scripts here would repeat the reload proof's own desktop checks.
/// Why:
///  the planted reload reads the desktop before and after it,
///  counts the reload records it added and prints the duration of each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = await reloads({ machine }); const state = await desktop({ machine });
/// ```
use crate::service_manager_proof_desktop::{
    DesktopState,
    describe,
    desktop,
    is_alive,
    reload_duration,
    reloads,
};
/// What:
///  `ProofContext` is the effectful handle the planted reload runs its commands through.
///  Its sibling module globals would share one machine list between proof runs.
/// Why:
///  driving the manager to reload needs the context's injected command seam and sleeper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await context.inside({ machine, script });
/// ```
use crate::service_manager_proof_context::ProofContext;
/// What:
///  `ServiceManagerProofError` is the refusal returned when the planted reload cannot be read or asked.
///  Its sibling a plain `String` would lose the class name the captured outcomes compare.
/// Why:
///  the planted reload returns it through `?` at every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new NativeVerificationError(message);
/// ```
use crate::service_manager_proof_error::ServiceManagerProofError;
/// What:
///  `Machine` names the one disposable container the planted reload runs in.
///  Its sibling a bare container string would lose the unit count the proof holds.
/// Why:
///  every manager command names the machine it was started as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Machine = { readonly container: string; readonly units: number };
/// ```
use crate::service_manager_proof_machine_types::Machine;
/// What:
///  `Duration` is a span of time.
///  Its sibling a bare millisecond count would not match the sleeper's signature.
/// Why:
///  the pause between two reads of the desktop is passed to the sleeper as a `Duration`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await new Promise((resolve) => setTimeout(resolve, milliseconds));
/// ```
use std::time::Duration;

/// How many times the fixture reads the desktop after its planted reload.
const PLANTED_END_READS: u32 = 50;
/// How long each read waits,
/// in milliseconds.
const PLANTED_END_READ_PAUSE_MILLISECONDS: u64 = 200;

/// What:
///  `PlantedReload` records how many reloads the manager wrote and whether
///  the desktop stand-in ended after the planted request.
/// Why:
///  The proof's control verdict and printed report read both fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedReload = { readonly recorded: number; readonly endedTheDesktop: boolean; readonly state: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantedReload {
    /// How many reload records the planted request added.
    pub recorded: i64,
    /// Whether the desktop stand-in and its target ended after it.
    pub ended_the_desktop: bool,
    /// The stand-in's state after the reads,
    /// as `describe` writes it.
    pub state: String,
}

/// What:
///  `desktop_after_the_reload` reads the stand-in until it ends or the reads are spent.
/// Why:
///  The manager's reload record and a unit's stop are not written in one instant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = await desktop({ machine }); if (!isAlive(read) || attempt >= plantedEndReads) return read; await pause(200); return desktopAfterTheReload({ machine, attempt: attempt + 1 });
/// ```
pub fn desktop_after_the_reload(
    context: &mut ProofContext,
    machine: &Machine,
) -> Result<DesktopState, ServiceManagerProofError> {
    let mut attempt: u32 = 0;
    loop {
        let read: DesktopState = desktop(context, machine)?;
        if !is_alive(&read) || attempt >= PLANTED_END_READS {
            return Ok(read);
        }
        context.sleep(Duration::from_millis(PLANTED_END_READ_PAUSE_MILLISECONDS));
        attempt += 1;
    }
}

/// What:
///  `planted_reload` asks the manager for one manager-wide reload and records what it did.
/// Why:
///  The fixture's own proof says in words that no release asked for this reload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await inside({ machine, script: 'systemctl --user daemon-reload' }); const records = await reloads({ machine }); const recorded = records.length - countedFrom; const plantedRecord = records[countedFrom] ?? 'the manager recorded no reload for it'; const read = await desktopAfterTheReload({ machine, attempt: 0 }); steps.push(`the fixture's own planted reload: ...`); return { recorded, endedTheDesktop: !isAlive(read), state: describe({ state: read }) };
/// ```
pub fn planted_reload(
    context: &mut ProofContext,
    machine: &Machine,
    steps: &mut Vec<String>,
    counted_from: usize,
) -> Result<PlantedReload, ServiceManagerProofError> {
    context.inside(machine, "systemctl --user daemon-reload")?;
    let records: Vec<String> = reloads(context, machine)?;
    let recorded: i64 = records.len() as i64 - counted_from as i64;
    let planted_record: String = match records.get(counted_from) {
        Some(line) => line.clone(),
        None => String::from("the manager recorded no reload for it"),
    };
    let read: DesktopState = desktop_after_the_reload(context, machine)?;
    let state_text: String = describe(&read);
    steps.push(format!(
        "the fixture's own planted reload: the manager recorded {recorded} re-read of every unit it holds ({}), and the desktop stand-in after it read {state_text}; the fixture planted this reload and no release asked for it",
        reload_duration(&planted_record)
    ));
    return Ok(PlantedReload {
        recorded,
        ended_the_desktop: !is_alive(&read),
        state: state_text,
    });
}
