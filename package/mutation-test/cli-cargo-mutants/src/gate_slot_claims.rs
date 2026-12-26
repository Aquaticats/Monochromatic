//! What:
//!  Numbered owner claims for gate slots:
//!  taking a series,
//!  judging its live owner and giving it back.
//! Why:
//!  Each slot is a numbered claim series so a free slot is taken with one exclusive link,
//!  and a holder that died is taken over by the next generation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { takeClaim, liveOwnerOf } from './owner-claim.ts';
//! ```

/// Import the shared claim liveness judgement.
use crate::claim_identity_claim_liveness::live_owner_pid;
/// Import the shared process identity reader and default host paths.
use crate::claim_identity_process_identity::{
    DEFAULT_BOOT_ID_PATH,
    DEFAULT_PROC_ROOT,
    current_process_identity,
};
/// Import the claim record shape and generation path builder.
use crate::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    claim_path,
};
/// Import the claim file operations.
use crate::gate_slot_claim_files::{
    list_generations,
    publish_new,
    read_claim_record,
    remove_generations,
    rewrite_as_released,
};
/// Import the shared claim round limit.
use crate::gate_slot_constants::MOST_CLAIM_ROUNDS;
/// Import the typed failure.
use crate::gate_slot_errors::GateSlotError;
/// Import paths.
use std::path::Path;
/// Import the atomic release flag.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// What:
///  A live owner that stopped another command from taking a claim.
/// Why:
///  Notices and refusals name the process id and claim file holding the item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BusyOwner = { readonly pid: number; readonly path: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusyOwner {
    /// Owner process id counted in its namespace.
    pub pid: u64,
    /// Claim file recording the owner.
    pub path: String,
}

/// What:
///  A claim this process holds on one numbered series.
/// Why:
///  The gate gives the slot back after its command ends or when legacy-lock setup fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnerClaim = { readonly path: string; readonly generation: number; release(): Promise<void> };
/// ```
#[derive(Debug)]
pub struct OwnerClaim {
    /// Directory holding the claim series.
    directory: String,
    /// Claim file this process published.
    pub path: String,
    /// Generation number of the claim file.
    pub generation: u64,
    /// Whether release was already requested.
    released: AtomicBool,
}

/// What:
///  How one claim attempt ended.
/// Why:
///  A busy item is a normal answer while a held claim is returned to the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimOutcome = { kind: 'held'; claim: OwnerClaim } | { kind: 'busy'; owner: BusyOwner };
/// ```
#[derive(Debug)]
pub enum ClaimOutcome {
    /// This process holds the claim.
    Held {
        /// The held claim.
        claim: OwnerClaim,
    },
    /// A live process already holds the item.
    Busy {
        /// The live owner.
        owner: BusyOwner,
    },
}

/// What:
///  One round's decision after listing the claim generations.
/// Why:
///  A stale listing or lost link race makes the caller look again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decision = { kind: 'publish'; generation: number } | { kind: 'busy'; owner: BusyOwner } | { kind: 'again' };
/// ```
enum ClaimDecision {
    /// Publish this generation number.
    Publish {
        /// Generation to publish.
        generation: u64,
    },
    /// Report this live owner.
    Busy {
        /// Live owner of the newest generation.
        owner: BusyOwner,
    },
    /// Look at the series again.
    Again,
}

/// What:
///  Releases the claim atomically as released and keeps it as the newest generation.
/// Why:
///  The next command can take the next generation without judging a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await claim.release();
/// ```
impl OwnerClaim {
    /// What:
    ///  Marks the claim released once.
    /// Why:
    ///  Releasing twice does nothing the second time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (state.released) return; state.released = true; await rewriteAsReleased(...);
    /// ```
    pub fn release(&self) -> Result<(), GateSlotError> {
        // What: Swap the atomic flag so only the first call writes the release record.
        // Why: The atomic keeps one owner even if two callers race to release.
        if self.released.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        return rewrite_as_released(self.directory.as_str(), self.path.as_str());
    }
}

/// What:
///  Judges the newest generation's owner.
/// Why:
///  A released or dead owner allows publishing the next generation while a live one stops the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decide({ directory, prefix, existing });
/// ```
fn decide(
    directory: &str,
    prefix: &str,
    existing: &[u64],
) -> Result<ClaimDecision, GateSlotError> {
    let newest: Option<&u64> = existing.last();
    let generation: u64 = match newest {
        Some(value) => *value,
        None => {
            return Ok(ClaimDecision::Publish {
                generation: 1,
            });
        }
    };
    // What: Build the newest generation's claim path.
    // Why: Its record decides whether another generation may be published.
    let path: String = claim_path(&ClaimPathInput {
        directory,
        prefix,
        generation,
    });
    // What: Read its record, treating a vanished file as a stale listing.
    // Why: Another command may have removed or replaced it after the directory listing.
    let record: Option<ClaimRecord> = read_claim_record(path.as_str())?;
    let found: ClaimRecord = match record {
        Some(value) => value,
        None => return Ok(ClaimDecision::Again),
    };
    // What: Judge whether the recorded owner still runs.
    // Why: A released claim or a dead owner can be replaced.
    let live: Result<Option<u64>, crate::claim_identity_errors::ClaimIdentityError> =
        live_owner_pid(
            &found,
            path.as_str(),
            u64::from(std::process::id()),
            Path::new(DEFAULT_PROC_ROOT),
            Path::new(DEFAULT_BOOT_ID_PATH),
        );
    let owner_pid: Option<u64> = match live {
        Ok(value) => value,
        Err(error) => return Err(GateSlotError::from_claim_error(error)),
    };
    return match owner_pid {
        Some(pid) => Ok(ClaimDecision::Busy {
            owner: BusyOwner {
                pid,
                path,
            },
        }),
        None => Ok(ClaimDecision::Publish {
            generation: generation + 1,
        }),
    };
}

/// What:
///  Removes a generation this call published and then lost.
/// Why:
///  A lower-numbered race loser must not leave its claim file behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await withdraw(path);
/// ```
fn withdraw(path: &str) -> Result<(), GateSlotError> {
    let removed: Result<(), std::io::Error> = std::fs::remove_file(Path::new(path));
    return match removed {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(GateSlotError::from_io(error)),
    };
}

/// What:
///  Runs claim rounds until a claim is held,
///  another owner is found,
///  or the contention limit is reached.
/// Why:
///  Other commands may publish or remove generations between this command's look and link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// takeInRounds({ directory, prefix, record, round: 1 });
/// ```
fn take_in_rounds(
    directory: &str,
    prefix: &str,
    record: &ClaimRecord,
    starting_round: u32,
) -> Result<ClaimOutcome, GateSlotError> {
    // What: Count rounds in a loop rather than recursing.
    // Why: Bounded contention must keep one stack frame and stop after the named limit.
    let mut round: u32 = starting_round;
    loop {
        if round > MOST_CLAIM_ROUNDS {
            return Err(GateSlotError::tooling(format!(
                "Other commands kept taking the claim in {directory} while this one looked; nothing was changed, run the command again."
            )));
        }
        let existing: Vec<u64> = list_generations(directory, prefix)?;
        let decision: ClaimDecision = decide(directory, prefix, existing.as_slice())?;
        let generation: u64 = match decision {
            ClaimDecision::Busy {
                owner,
            } => {
                return Ok(ClaimOutcome::Busy {
                    owner,
                });
            }
            ClaimDecision::Again => {
                round += 1;
                continue;
            }
            ClaimDecision::Publish {
                generation,
            } => generation,
        };
        // What: Build the target generation path.
        // Why: Publishing links the private record under this exact name.
        let path: String = claim_path(&ClaimPathInput {
            directory,
            prefix,
            generation,
        });
        let created: bool = publish_new(directory, path.as_str(), record)?;
        if !created {
            round += 1;
            continue;
        }
        // What: List generations again after publishing.
        // Why: A command that listed earlier may have published a newer generation and won.
        let after: Vec<u64> = list_generations(directory, prefix)?;
        if after.iter().any(|value| return *value > generation) {
            withdraw(path.as_str())?;
            round += 1;
            continue;
        }
        // What: Keep only the generations older than the held one.
        // Why: The newest claim is kept and older ones are removed as the wrapper's claims do.
        let older: Vec<u64> = existing
            .into_iter()
            .filter(|value| return *value < generation)
            .collect();
        remove_generations(directory, prefix, older.as_slice())?;
        return Ok(ClaimOutcome::Held {
            claim: OwnerClaim {
                directory: String::from(directory),
                path,
                generation,
                released: AtomicBool::new(false),
            },
        });
    }
}

/// What:
///  Takes the claim on one item whose claim files live under the given directory and prefix.
/// Why:
///  The call never waits and reports either the held claim or the live owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await takeClaim({ directory: '/d', prefix: 'item.owner' });
/// ```
pub fn take_claim(
    directory: &str,
    prefix: &str,
) -> Result<ClaimOutcome, GateSlotError> {
    // What: Identify this process by id,
    //       birth and PID namespace.
    // Why: A later command must not trust a reused process id alone.
    let identity: Result<
        crate::claim_identity_process_identity::ProcessIdentity,
        crate::claim_identity_errors::ClaimIdentityError,
    > = current_process_identity(
        u64::from(std::process::id()),
        Path::new(DEFAULT_PROC_ROOT),
        Path::new(DEFAULT_BOOT_ID_PATH),
    );
    let own = match identity {
        Ok(found) => found,
        Err(error) => return Err(GateSlotError::from_claim_error(error)),
    };
    let record: ClaimRecord = ClaimRecord::Owned {
        pid: own.pid,
        birth: own.birth,
        namespace: own.namespace,
    };
    return take_in_rounds(directory, prefix, &record, 1);
}

/// What:
///  Reads the live owner of one claim series,
///  or nothing when its newest claim is released,
///  dead or absent.
/// Why:
///  Slot notices and legacy-lock holder naming distinguish a live process from an earlier-release gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owner = await liveOwnerOf({ directory: '/d', prefix: 'item.owner' });
/// ```
pub fn live_owner_of(
    directory: &str,
    prefix: &str,
) -> Result<Option<BusyOwner>, GateSlotError> {
    // What: List the generations,
    //       reading a missing directory as no claim.
    // Why: The lock directory may not exist before the first gate creates it.
    let listed: Result<Vec<u64>, GateSlotError> = list_generations(directory, prefix);
    let existing: Vec<u64> = match listed {
        Ok(found) => found,
        Err(error) => {
            if error.is_missing() {
                Vec::new()
            } else {
                return Err(error);
            }
        }
    };
    let newest: Option<&u64> = existing.last();
    let generation: u64 = match newest {
        Some(value) => *value,
        None => return Ok(None),
    };
    // What: Build the newest generation path.
    // Why: Its record names the owner to report.
    let path: String = claim_path(&ClaimPathInput {
        directory,
        prefix,
        generation,
    });
    let record: Option<ClaimRecord> = read_claim_record(path.as_str())?;
    let found: ClaimRecord = match record {
        Some(value) => value,
        None => return Ok(None),
    };
    // What: Judge whether the recorded owner runs.
    // Why: Released or dead claims name no live holder.
    let live: Result<Option<u64>, crate::claim_identity_errors::ClaimIdentityError> =
        live_owner_pid(
            &found,
            path.as_str(),
            u64::from(std::process::id()),
            Path::new(DEFAULT_PROC_ROOT),
            Path::new(DEFAULT_BOOT_ID_PATH),
        );
    let owner_pid: Option<u64> = match live {
        Ok(value) => value,
        Err(error) => return Err(GateSlotError::from_claim_error(error)),
    };
    return match owner_pid {
        Some(pid) => Ok(Some(BusyOwner {
            pid,
            path,
        })),
        None => Ok(None),
    };
}
