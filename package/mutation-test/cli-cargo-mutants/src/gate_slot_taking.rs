//! What:
//!  Takes one host-wide gate slot or reports who holds every slot.
//! Why:
//!  Each slot is a numbered claim series and keeps the earlier release's kernel lock,
//!  so both releases see live holders and a dead holder is taken over without a person.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { takeAnySlot, type SlotHolder, type SlotTaken } from './gate-slot-taking.ts';
//! ```

/// Import the validated options type.
use crate::gate_slot_arguments::{
    GateSlotOptions,
    slot_claim_prefix,
    slot_lock_path,
};
/// Import the claim outcome and live-owner lookup.
use crate::gate_slot_claims::{
    ClaimOutcome,
    live_owner_of,
    take_claim,
};
/// Import the typed failure.
use crate::gate_slot_errors::GateSlotError;
/// Import keeping the earlier release's lock.
use crate::gate_slot_legacy_hold::{
    LegacyHold,
    LegacyLock,
    hold_legacy_lock_or_give_back,
};
/// Import probing the earlier release's lock.
use crate::gate_slot_legacy_probe::probe_legacy_lock_default;
/// Import the earlier lock standing values.
use crate::gate_slot_legacy_common::LegacyStanding;

/// What:
///  A slot held by a live process of this release.
/// Why:
///  Waiting notices name the holder's process id so a person can see who blocks the slots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessHolder = { readonly kind: 'process'; readonly slot: number; readonly pid: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessHolder {
    /// One-based slot number.
    pub slot: u64,
    /// Holder process id.
    pub pid: u64,
}

/// What:
///  A slot held by a gate of the earlier release.
/// Why:
///  That gate holds only the kernel lock and no claim file,
///  so notices name it differently from a live process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EarlierReleaseHolder = { readonly kind: 'earlier-release'; readonly slot: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EarlierReleaseHolder {
    /// One-based slot number.
    pub slot: u64,
}

/// What:
///  Who holds one slot.
/// Why:
///  Notices and tests distinguish a live process claim from an earlier-release kernel lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SlotHolder = ProcessHolder | EarlierReleaseHolder;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotHolder {
    /// A live process holds a claim in this slot.
    Process {
        /// The holder's slot and process id.
        holder: ProcessHolder,
    },
    /// A gate of the earlier release holds the slot's kernel lock.
    EarlierRelease {
        /// The holder's slot.
        holder: EarlierReleaseHolder,
    },
}

/// What:
///  A slot this gate took.
/// Why:
///  The command runs while the claim and kernel lock are held,
///  and both are given back after it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SlotTaken = { kind: 'taken'; slot: number; claim: OwnerClaim; legacyLock: AsyncDisposable };
/// ```
#[derive(Debug)]
pub struct SlotTaken {
    /// One-based slot number taken.
    pub slot: u64,
    /// The claim held for this slot.
    pub claim: crate::gate_slot_claims::OwnerClaim,
    /// The earlier release's kernel lock held with the claim.
    pub legacy_lock: LegacyLock,
}

/// What:
///  Result of looking at every slot once.
/// Why:
///  A taken slot or the full holder list lets the gate either run or wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SlotAttempt = SlotTaken | SlotsFull;
/// ```
#[derive(Debug)]
pub enum SlotAttempt {
    /// One slot was taken.
    Taken {
        /// The taken slot.
        taken: SlotTaken,
    },
    /// Every slot was held.
    Full {
        /// Holder of each slot in slot order.
        holders: Vec<SlotHolder>,
    },
}

/// What:
///  Names who holds a slot whose lock file is locked.
/// Why:
///  A held lock with a live claim is that process while a held lock without one is an earlier-release gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await holderOfLockedSlot({ options, slot: 1 });
/// ```
fn holder_of_locked_slot(
    options: &GateSlotOptions,
    slot: u64,
) -> Result<SlotHolder, GateSlotError> {
    let prefix: String = slot_claim_prefix(slot);
    let owner = live_owner_of(options.lock_directory.as_str(), prefix.as_str())?;
    return match owner {
        Some(process) => Ok(SlotHolder::Process {
            holder: ProcessHolder {
                slot,
                pid: process.pid,
            },
        }),
        None => Ok(SlotHolder::EarlierRelease {
            holder: EarlierReleaseHolder {
                slot,
            },
        }),
    };
}

/// What:
///  Takes the lowest free slot at once or reports who holds every slot.
/// Why:
///  Nothing waits here;
///  a full answer carries the holder list a waiting notice names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempt = await takeAnySlot({ options });
/// ```
pub fn take_any_slot(
    options: &GateSlotOptions,
) -> Result<SlotAttempt, GateSlotError> {
    // What: Collect holders in slot order while trying each slot once.
    // Why: The first free slot is taken and every earlier slot contributes its holder.
    let mut holders: Vec<SlotHolder> = Vec::new();
    let mut slot: u64 = 1;
    while slot <= options.slot_count {
        // What: Build the earlier release's lock path for this slot.
        // Why: A held kernel lock means an old-style gate owns the slot.
        let lock_file: String = slot_lock_path(options.lock_directory.as_str(), slot);
        let standing: LegacyStanding = probe_legacy_lock_default(lock_file.as_str(), false)?;
        if standing == LegacyStanding::Held {
            holders.push(holder_of_locked_slot(options, slot)?);
            slot += 1;
            continue;
        }
        // What: Try to take this slot's numbered claim.
        // Why: Exclusive publication decides whether this gate owns the slot.
        let prefix: String = slot_claim_prefix(slot);
        let outcome: ClaimOutcome =
            take_claim(options.lock_directory.as_str(), prefix.as_str())?;
        match outcome {
            ClaimOutcome::Held {
                claim,
            } => {
                // What: Keep the earlier release's kernel lock for as long as the claim.
                // Why: A waiting old-style gate then sees the slot held.
                let held = hold_legacy_lock_or_give_back(lock_file.as_str(), &claim)?;
                match held {
                    LegacyHold::Kept {
                        lock,
                    } => {
                        return Ok(SlotAttempt::Taken {
                            taken: SlotTaken {
                                slot,
                                claim,
                                legacy_lock: lock,
                            },
                        });
                    }
                    LegacyHold::Busy | LegacyHold::Absent => {
                        // What: Give the claim back when the lock could not be kept.
                        // Why: An earlier-release gate took the lock after the probe and holds the slot.
                        claim.release()?;
                        holders.push(SlotHolder::EarlierRelease {
                            holder: EarlierReleaseHolder {
                                slot,
                            },
                        });
                    }
                }
            }
            ClaimOutcome::Busy {
                owner,
            } => {
                holders.push(SlotHolder::Process {
                    holder: ProcessHolder {
                        slot,
                        pid: owner.pid,
                    },
                });
            }
        }
        slot += 1;
    }
    return Ok(SlotAttempt::Full {
        holders,
    });
}
