//! What:
//!     Ends one Linux UTM machine a note names the way today's destroy does:
//!     ends a recorded maker process,
//!     stops and deletes the UTM entry by the note's identifier,
//!     removes the attempt folder and launch agents,
//!     and proves entry and folder gone.
//! Why:
//!     Destroy ends only the machine its note names and leaves the note standing when anything remains.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/utm/utm-end.ts: endUtmMachine with tidy false
//! ```

/// Import the note type.
/// What:
///     `HostNote` holds the machine name,
///     folder and machine identifier a destroy ends.
///     Its sibling is today's `HostNote`.
/// Why:
///     The destroy chooses the entry and folder by the note's fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostNote } from '../hosts/index.ts';
/// ```
use crate::starting_programs_and_ssh::notes_on_a_host::HostNote;
/// Import the host caller and its call answer.
/// What:
///     `HostSsh` holds settings and warnings and `HostCommandAnswer` holds status and streams.
///     Their sibling is today's `runOnHost` and `HostCommandAnswer`.
/// Why:
///     Every `utmctl` call and Mac script travels the kept SSH connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runOnHost } from '../hosts/index.ts';
/// ```
use crate::starting_programs_and_ssh::ssh_to_a_host::{
    HostCommandAnswer,
    HostSsh,
};
/// Import the shared failure text builder.
use crate::utm::failure_detail::failure_detail;
/// Import the shared Mac UTM helpers.
/// What:
///     `assert_attempt_folder`,
/// `end_maker_process`,
/// `folder_stands`,
/// `read_maker_process`,
///     `remove_attempt_folder`,
/// `remove_machine_key_folder`,
/// `remove_machine_launch_agents`,
///     `run_utmctl`,
/// `utm_list`,
/// `UtmListRow` and `UtmSettings` are the steps and checks both UTM commands use.
///     Their sibling is today's `utm-end.ts`,
/// `utmctl.ts` and `utm-list.ts`.
/// Why:
///     Destroy shares every host call and clean-up step with the listing instead of copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertAttemptFolder, removeMachineKeyFolder } from './utm-end.ts';
/// import { utmList } from './utm-list.ts';
/// import { runUtmctl } from './utmctl.ts';
/// ```
use crate::utm::utm_on_a_mac::{
    MakerProcess,
    UtmListRow,
    UtmSettings,
    assert_attempt_folder,
    end_maker_process,
    folder_stands,
    read_maker_process,
    remove_attempt_folder,
    remove_machine_key_folder,
    remove_machine_launch_agents,
    run_utmctl,
    utm_list,
};

/// End one UTM machine a note names and prove nothing remains.
/// What:
///     `pub(super) fn end_machine` answers nothing when the machine is gone,
///     the sentence of what is left when it is not,
///     and a thrown failure text when a Mac call failed.
///     Its sibling is today's `endUtmMachine` with `tidy: false`.
/// Why:
///     Destroy stops and deletes the machine its note names and keeps the note when anything remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function endMachine({ alias, note, settings }): Promise<string | undefined> { ... }
/// ```
pub(super) fn end_machine(
    host: &mut HostSsh,
    alias: &str,
    settings: &UtmSettings,
    note: &HostNote,
) -> Result<Option<String>, String> {
    // What: the note's attempt folder, checked to lie below mvm's folder on the Mac.
    // Why:  clean-up removes only what mvm made under its own root.
    let folder: String = assert_attempt_folder(&host.who, note.folder.as_str())?;
    // What: the identifier UTM knows the machine by, when the note carries one.
    // Why:  a making note has none and ends only by its folder.
    let uuid: Option<&str> = note.machine_id.as_deref();
    // What: the maker process record of a cut-off create, when one was written.
    // Why:  a maker still working may make the machine again until it is ended.
    let maker: Option<MakerProcess> = read_maker_process(host, alias, folder.as_str())?;
    // What: whether the recorded maker is gone now.
    // Why:  a maker that survived keeps the machine and its note.
    if !end_maker_process(host, alias, maker)? {
        return Ok(Some(format!(
            "the maker process recorded in {folder} is still running"
        )));
    }
    if let Some(id) = uuid {
        // What: UTM's rows as they stand before the machine is stopped or deleted.
        // Why:  the entry and its status decide whether a stop and a delete are needed.
        let rows: Vec<UtmListRow> = utm_list(host, alias, settings)?;
        // What: the row UTM lists under this note's identifier, when one is.
        // Why:  a machine UTM no longer lists is not stopped or deleted again.
        let mut entry: Option<&UtmListRow> = Option::None;
        for row in rows.iter() {
            if row.uuid == id {
                entry = Some(row);
                break;
            }
        }
        if let Some(listed) = entry {
            // What: whether UTM does not already call the machine stopped.
            // Why:  a running machine is stopped before it is deleted.
            if listed.status != "stopped" {
                // What: what `utmctl stop` answered.
                // Why:  a failed stop leaves the machine standing and repeats today's sentence.
                let stopped: HostCommandAnswer = run_utmctl(host, alias, settings, &["stop", id])?;
                if stopped.status != 0 {
                    // What: the host's words after JavaScript trim, or `no output`.
                    // Why:  today's sentence quotes them after the failed stop.
                    let said: String = failure_detail(&stopped);
                    return Ok(Some(format!("utmctl stop {id} failed: {said}")));
                }
            }
            // What: what `utmctl delete` answered.
            // Why:  a failed delete leaves the machine standing and repeats today's sentence.
            let deleted: HostCommandAnswer = run_utmctl(host, alias, settings, &["delete", id])?;
            if deleted.status != 0 {
                // What: the host's words after JavaScript trim, or `no output`.
                // Why:  today's sentence quotes them after the failed delete.
                let said: String = failure_detail(&deleted);
                return Ok(Some(format!("utmctl delete {id} failed: {said}")));
            }
        }
    }
    // What: remove the attempt folder when it still stands.
    // Why:  the note is removed only once its folder is gone.
    remove_attempt_folder(host, alias, folder.as_str())?;
    if let Some(id) = uuid {
        // What: boot out and remove the stop and delete launch agents of this identifier.
        // Why:  no agent of an ended machine may fire later.
        remove_machine_launch_agents(host, alias, id)?;
    }
    // What: UTM's rows after the end, to prove the entry is gone.
    // Why:  a machine UTM still lists keeps its note.
    let after: Vec<UtmListRow> = utm_list(host, alias, settings)?;
    // What: the row still listed under this identifier, when one is.
    // Why:  a still-listed machine is named with its status in today's left sentence.
    let mut still_listed: Option<&UtmListRow> = Option::None;
    if let Some(id) = uuid {
        for row in after.iter() {
            if row.uuid == id {
                still_listed = Some(row);
                break;
            }
        }
    }
    // What: whether the attempt folder still stands after removal.
    // Why:  a standing folder keeps the note.
    let folder_left: bool = folder_stands(host, alias, folder.as_str())?;
    // What: the sentences naming what remains, in today's order.
    // Why:  the outcome joins them with `; ` into one left sentence.
    let mut left_parts: Vec<String> = Vec::new();
    if let Some(listed) = still_listed {
        left_parts.push(format!(
            "UTM still lists machine {} ({})",
            listed.uuid, listed.status
        ));
    }
    if folder_left {
        left_parts.push(format!("the attempt folder {folder} still stands"));
    }
    if !left_parts.is_empty() {
        return Ok(Some(left_parts.join("; ")));
    }
    if let Some(id) = uuid {
        // What: remove this computer's key folder of the proven-gone machine.
        // Why:  only a machine proven gone loses its keys.
        remove_machine_key_folder(settings, id)?;
    }
    return Ok(None);
}
