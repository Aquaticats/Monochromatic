//! What:
//! The claiming of one planner's decision,
//! path by path,
//! into a profile directory's trash:
//! every path of a unit is renamed together or none is,
//! a unit a process is using is kept,
//! and the line a removal writes says which locks proved the folder idle.
//! Why:
//! The protocol is the plan's shared one (`doc/planning/lean-build-dirs.md`,
//! section "Options"):
//! the locks are held across this claiming,
//! so no cooperating cargo sees half a unit,
//! and this file is the half of that protocol that moves entries rather than the half that decides to.
//! It sits in a file of its own because `src/lean_unit_removal.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function claimAll(guarded: Guarded, removals: Removals, trash: string, outcome: ProfileOutcome, log: string[]): Claimed[]
//! ```

/// The proof the locks and the process scan made.
use crate::lean_guard::Guarded;
/// The removal primitives.
use crate::lean_removal::{
    ClaimIdentity,
    Item,
    claim_into_trash,
    item_of,
};
/// The decision this file carries out.
use crate::lean_removal_decision::Removals;
/// The streaming log line.
use crate::lean_run_report::emit;
/// The unit a path belongs to.
use crate::lean_unit_reader::Unit;
/// What the protocol reports what it did in,
/// which this file adds one claimed entry to.
use crate::lean_unit_removal::ProfileOutcome;
/// Paths.
use std::path::{
    Path,
    PathBuf,
};

/// One path of a unit that was claimed into the trash,
/// and what the run says about it.
pub struct Claimed {
    /// Where it now is.
    pub target: PathBuf,
    /// What it was when it was judged.
    pub identity: ClaimIdentity,
    /// What the removal line says before the deletion adds the mode clause,
    /// held by the first path of a unit;
    /// the other paths of the same unit are covered by that one line.
    pub line: Option<String>,
}

/// What:
/// `pub fn claim_all(guarded: &Guarded, removals: &Removals, trash: &Path, outcome: &mut ProfileOutcome, log: &mut Vec<String>) -> Vec<Claimed>`
/// moves every unit and incremental directory of the decision into the trash while the locks are held.
/// Why:
/// A unit with a path a process is using is kept whole.
/// A path that changed identity ends that unit and is reported.
/// The removal's proof line is written once the entry is deleted,
/// so it can say that a mode was changed,
/// as it says which locks were taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function claimAll(guarded: Guarded, removals: Removals, trash: string, outcome: ProfileOutcome, log: string[]): Claimed[]
/// ```
pub fn claim_all(
    guarded: &Guarded,
    removals: &Removals,
    trash: &Path,
    outcome: &mut ProfileOutcome,
    log: &mut Vec<String>,
) -> Vec<Claimed> {
    let mut claimed: Vec<Claimed> = Vec::new();
    let mut serial: u64 = 0;
    for (index, unit) in removals.units.iter().enumerate() {
        let items = match items_of_unit(unit) {
            Ok(read) => read,
            Err(refusal) => {
                outcome
                    .refusals
                    .push(format!("unit {}: {refusal}", unit.label));
                continue;
            }
        };
        let mut blocked: Option<String> = None;
        for item in &items {
            if let Some(used) = guarded.scan.blocks(&item.path) {
                blocked = Some(format!(
                    "pid {} uses {} as {}",
                    used.pid,
                    used.path.display(),
                    used.how
                ));
            }
        }
        if let Some(reason) = blocked {
            outcome.kept_in_use += 1;
            emit(log, format!("kept unit {}: {reason}", unit.label));
            continue;
        }
        let mut moved: Vec<(PathBuf, ClaimIdentity)> = Vec::new();
        let mut failed: bool = false;
        for item in &items {
            serial += 1;
            match claim_into_trash(item, trash, serial) {
                Ok(target) => moved.push((target, item.identity)),
                Err(refusal) => {
                    outcome
                        .refusals
                        .push(format!("unit {}: {refusal}", unit.label));
                    failed = true;
                    break;
                }
            }
        }
        if !failed {
            outcome.units += 1;
            // What: `note` is what the planner says about this one unit, when it says anything about it.
            // Why: the age rule names the file that proved nothing read the unit and which of its two times decided,
            // and a line that stopped at the rule's name would leave a person unable to check the removal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const note = removals.unitNotes[index] ?? '';
            // ```
            let note: &str = removals
                .unit_notes
                .get(index)
                .map(String::as_str)
                .unwrap_or("");
            let described: String = if note.is_empty() {
                removals.reason.clone()
            } else {
                format!("{}: {note}", removals.reason)
            };
            let description: String = format!(
                "removed unit {} ({} paths, compiler {}, last invoked {}): {}; proof: {}",
                unit.label,
                moved.len(),
                unit.compiler,
                unit.invoked,
                described,
                guarded.proof
            );
            match moved.split_first() {
                Some((first, rest)) => {
                    claimed.push(Claimed {
                        target: first.0.clone(),
                        identity: first.1,
                        line: Some(description),
                    });
                    for (target, identity) in rest {
                        claimed.push(Claimed {
                            target: target.clone(),
                            identity: *identity,
                            line: None,
                        });
                    }
                }
                // A unit whose paths are all gone already holds nothing to delete, so its line has no deletion to add to.
                None => emit(log, description),
            }
        }
        // A unit that failed half way leaves what moved in the trash for the next run's sweep to finish,
        // and the refusal above already named it.
    }
    for directory in &removals.incremental {
        if let Some(used) = guarded.scan.blocks(&directory.path) {
            outcome.kept_in_use += 1;
            emit(
                log,
                format!(
                    "kept incremental directory {}: pid {} uses {} as {}",
                    directory.path.display(),
                    used.pid,
                    used.path.display(),
                    used.how
                ),
            );
            continue;
        }
        serial += 1;
        match item_of(&directory.path) {
            Ok(item) => match claim_into_trash(&item, trash, serial) {
                Ok(target) => {
                    outcome.incremental += 1;
                    claimed.push(Claimed {
                        target,
                        identity: item.identity,
                        line: Some(format!(
                            "removed incremental directory {} (modified {}): {}; proof: {}",
                            directory.path.display(),
                            directory.modified,
                            removals.reason,
                            guarded.proof
                        )),
                    });
                }
                Err(refusal) => outcome.refusals.push(format!(
                    "incremental {}: {refusal}",
                    directory.path.display()
                )),
            },
            Err(error) => outcome
                .refusals
                .push(format!("incremental {}: {error}", directory.path.display())),
        }
    }
    return claimed;
}

/// What:
/// Read every path of the unit that still exists or refuse the unit before moving any of it.
/// Why:
/// An unreadable identity leaves a path unjudged.
/// It cannot silently count as a path that vanished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const itemsOfUnit = (unit: Unit) => unit.paths.flatMap(itemUnlessAlreadyGone);
/// ```
pub fn items_of_unit(unit: &Unit) -> Result<Vec<Item>, String> {
    let mut items = Vec::new();
    for path in &unit.paths {
        match item_of(path) {
            Ok(item) => items.push(item),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!(
                    "cannot identify {} ({error}). Kept the unit",
                    path.display()
                ));
            }
        }
    }
    return Ok(items);
}
