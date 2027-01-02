//! What:
//!     Reads the provider records and pending sweep lines a listing needs and answers
//!     the worktree words each machine name carries.
//! Why:
//!     Beam and Podman listings answer the same record cases and hand over under the same conditions,
//!     with only the provider word differing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/list-command.ts and backend/run-owned-machines.ts
//! ```

/// Import the record-folder readers.
/// What:
///     `provider_records_dir` finds the folder,
///     `sweep_line_waits_for` spots a pending sweep line,
///     `records_in` reads every plain record,
///     `owner_is_alive` checks a recorded owner,
///     and `ProviderRecord` carries the fields those reads need.
///     Its sibling is the TypeScript provider-record store.
/// Why:
///     A listing needs worktrees from every record and hands over when an owner ended or a read is uncertain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createProviderRecordStore } from './backend/provider-records.ts';
/// ```
use crate::files_and_records_of_this_computer::reading_provider_records::{
    ProviderRecord,
    computer_mark,
    owner_is_alive,
    provider_records_dir_for,
    records_in,
    sweep_line_waits_for,
};

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's environment and home folder.
///     Its sibling is this process's own value for providers not moved yet.
/// Why:
///     The records a listing reads are found from the caller's environment and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the map from machine name to worktree words.
/// What:
///     `HashMap` looks up worktree words by machine name in constant expected time.
///     Its sibling `BTreeMap` keeps keys sorted instead of hashed.
/// Why:
///     Each printed row asks whether a record names its machine's worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worktrees = new Map<string, string>();
/// ```
use std::collections::HashMap;

/// Collect the worktree words each record names,
/// by machine name.
/// What:
///     `fn worktrees_by_machine_name` answers one worktree text per machine name,
///     or nothing when two records name the same machine with different worktrees.
///     Its sibling is the `Map` today's `printListing` fills from the record list.
/// Why:
///     A listing row prints the worktree its record names,
///     and two different answers for one name would depend on folder order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreesByMachineName(records) { const map = new Map(); for (const r of records) if (r.worktree !== undefined) { if (map.has(r.name) && map.get(r.name) !== r.worktree) return undefined; map.set(r.name, r.worktree); } return map; }
/// ```
fn worktrees_by_machine_name(records: &[ProviderRecord]) -> Option<HashMap<String, String>> {
    // What: the worktree words seen so far, keyed by unprefixed machine name.
    // Why:  every printed row looks its worktree up by the name it prints.
    let mut worktrees: HashMap<String, String> = HashMap::new();
    for record in records {
        let Some(worktree) = record.worktree.as_ref() else {
            continue;
        };
        if let Some(previous) = worktrees.get(record.name.as_str()) {
            if previous != worktree {
                return None;
            }
            continue;
        }
        worktrees.insert(record.name.clone(), worktree.clone());
    }
    return Some(worktrees);
}

/// Read the records a listing needs for one provider,
/// or ask for a hand-over.
/// What:
///     `pub(crate) fn worktrees_for_listing(provider: &str) -> Option<HashMap<String, String>>` checks the record folder,
///     a pending sweep line for this provider,
///     every plain record,
///     this computer's mark,
///     run-owned records of this provider whose owner ended,
///     and the worktree words by machine name.
///     Its sibling is today's `printListing` record reads with `sweepEndedRunMachines`.
/// Why:
///     Both listings answer beside plain records and hand over before starting their provider when a read or sweep is not plain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreesForListing(provider) { const dir = providerRecordsDir(); if (dir === undefined) return undefined; if (await sweepLineWaitsFor(dir, provider) !== false) return undefined; const records = await recordsIn(dir); if (records === undefined) return undefined; const mark = await computerMark(); if (mark === undefined) return undefined; for (const r of records) if (r.provider === provider && r.runOwned && (r.computer ?? '') === mark && !(await ownerIsAlive(r))) return undefined; return worktreesByMachineName(records); }
/// ```
pub(crate) fn worktrees_for_listing(provider: &str) -> Option<HashMap<String, String>> {
    return worktrees_for_listing_for(&WhoAsked::of_this_process(), provider);
}

/// Read the records a listing needs for one provider and who asked.
/// What:
///     `worktrees_for_listing_for` reads the record folder of who asked and hands over under the same conditions.
///     Its sibling `worktrees_for_listing` keeps the process value for providers not moved yet.
/// Why:
///     Two commands in one server read their own provider records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreesForListingFor(who, provider) { ... }
/// ```
pub(crate) fn worktrees_for_listing_for(
    who: &WhoAsked,
    provider: &str,
) -> Option<HashMap<String, String>> {
    // What: the provider-record folder of who asked.
    // Why:  a folder this program cannot locate is handed over for today's program to resolve.
    // Gotcha: `?` here is the Option operator: `None` leaves the whole function at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dir = providerRecordsDir(who); if (dir === undefined) return undefined;
    // ```
    let records_dir = provider_records_dir_for(who)?;
    // What: whether a pending sweep line waits for this provider.
    // Why:  today's program prints and claims it, so this program must hand over before printing anything.
    if sweep_line_waits_for(records_dir.as_path(), provider) != Some(false) {
        return None;
    }
    // What: every plain record in the folder, or nothing when the read is uncertain.
    // Why:  worktrees come from this list and an uncertain folder or record is handed over.
    let records = records_in(records_dir.as_path())?;
    // What: the mark of this computer.
    // Why:  a run-owned record of another computer is skipped by today's sweep.
    let mark = computer_mark()?;
    for record in records.iter() {
        if record.provider != provider || record.owner.is_none() {
            continue;
        }
        if record.computer.as_deref().unwrap_or("") != mark.as_str() {
            continue;
        }
        // What: whether this record's owner still lives.
        // Why:  an ended owner or an uncertain answer starts a sweep worker in today's program.
        if owner_is_alive(record) != Some(true) {
            return None;
        }
    }
    // What: the worktree words each machine name carries, or nothing on duplicate conflict.
    // Why:  every listing row prints the worktree its record names.
    return worktrees_by_machine_name(records.as_slice());
}
