//! What:
//!  The fixture's own planted manager-wide reload and the reading of what it did.
//! Why:
//!  Without a reload shown to end the unrelated desktop,
//!  the release's zero
//!  reload count would prove nothing about a manager that reads every unit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await plantedReload({ machine, steps, countedFrom });
//! ```

use crate::service_manager_proof_desktop::{
    DesktopState,
    describe,
    desktop,
    is_alive,
    reload_duration,
    reloads,
};
use crate::service_manager_proof_context::ProofContext;
use crate::service_manager_proof_error::ServiceManagerProofError;
use crate::service_manager_proof_machine_types::Machine;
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
