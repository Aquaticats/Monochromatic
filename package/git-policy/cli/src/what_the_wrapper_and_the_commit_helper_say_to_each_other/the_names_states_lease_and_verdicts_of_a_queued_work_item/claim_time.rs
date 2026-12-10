//! What:
//!  A reading of the clocks a claim's lease is judged by:
//! the machine and the boot the host is in,
//! the host's monotonic clock,
//!  and the wall clock.
//! The lease those clocks judge,
//! `CLAIM_LEASE`,
//! is here too.
//! Two readings of one boot are compared by the monotonic clock;
//! a reading of an earlier boot of the same
//!  machine is past at once;
//! the wall clock judges every other pair.
//! Why:
//!  A lease must run out when its holder stopped,
//! not when somebody sets the date.
//! The wall clock steps (a time sync,
//! a person,
//!  a virtual machine resuming),
//! and a step forward made a live holder look an hour stale while a step back kept a dead
//!  holder's claim alive.
//! `CLOCK_MONOTONIC` is one clock for every process of a host,
//! never steps,
//! and does not count a
//!  suspended host's sleep,
//! so a holder and a recoverer on one boot agree on how long a claim went unrenewed.
//! It restarts at
//!  every boot,
//! so a reading carries the boot ID (`/proc/sys/kernel/random/boot_id`).
//! A restart ends the holder,
//! so a claim of an
//!  earlier boot has run out at once,
//! and a wall clock set back at boot cannot strand it.
//! That holds only when both readings
//!  are of one machine:
//! two hosts that share a work directory have unrelated boot IDs,
//! and the other host's boot is not the
//!  end of its holder.
//! So a reading also carries the machine ID (`/etc/machine-id`),
//! and a different boot ID is evidence of a
//!  restart only beside an equal,
//! known machine ID.
//! Equal non-empty boot IDs still compare by the monotonic clock.
//! Where either
//!  reading has no boot ID,
//! only the wall clock is left to compare;
//! where either has no machine ID,
//! a different boot ID proves
//!  no restart,
//! so the wall clock judges that pair as the fallback.
//! Machines cloned with one machine ID cannot be told
//!  apart;
//! their claims are judged as one machine's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stamp = { machineId: readMachineId(), bootId: readBootId(), monotonicMillis: hrtimeMillis(), wallSeconds: Date.now() / 1000 };
//! const pastBoot = (now, then) => now.machineId !== '' && now.machineId === then.machineId
//!   && now.bootId !== '' && then.bootId !== '' && now.bootId !== then.bootId;
//! const elapsed = (now, then) => now.bootId !== '' && now.bootId === then.bootId ? now.monotonicMillis - then.monotonicMillis : (now.wallSeconds - then.wallSeconds) * 1000;
//! ```

use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::BOOT_ID_LENGTH;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_boot_id;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_machine_id;
use crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::capture_stamp;
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// Separates the parts of a reading when it is written into a claim's file name.
const FIELD_SEPARATOR: char = '~';

/// The number of parts in a reading's text before the machine ID was added,
/// and after.
const PARTS_WITHOUT_MACHINE: usize = 3;
const PARTS_WITH_MACHINE: usize = 4;

/// How long a claim goes without a renewal before another instance runs its item again;
/// the holder renews it three times in this span while it works (`service_claim_renewal.rs`),
/// so a holder that is slow keeps its claim and one that died loses it
/// after this long.
///  Measured by killing a throwaway service during a claim:
/// the service binary in a fixture repository claimed a push held by the remote's hook,
/// was killed with SIGKILL 1.5 s after the claim (with its process group),
/// and a new service was started and woken;
///  the push was made again 119.57,
/// 119.56 and 119.55 s after the kill in three runs (2026-11-03),
/// so the cost of a kill is the lease to within half a second.
/// No kill of a commit service appears in the user journal of this host (19 boots),
/// so the kills a person meets were not counted.
/// The renewal thread is independent of the landing (`service_claim_renewal.rs`),
/// so a landing that stalled for 119.8 s (the longest `total_ms` in the service journal) does not stop renewals;
/// a stall of the whole process longer than the 80 s a renewal may be late would.
/// Kept at 120 s as the coordinator's pick under the owner's delegation,
/// open to the owner's veto
///  (`doc/planning/cli-git-shipped-limits-audit.md`,
/// "Picked for these follow-ups",
/// batch size and claim lease,
/// option B).
pub const CLAIM_LEASE: Duration = Duration::from_secs(120);

/// What:
///  One reading of the three clocks.
/// Why:
///   A claim carries the reading taken when it was last renewed;
/// whoever judges the claim takes a reading of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClaimTime = { bootId: string; monotonicMillis: number; wallSeconds: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClaimTime {
    /// The machine the reading was taken on;
    /// empty where the host has none or the reading predates machine IDs.
    machine_id: String,
    /// The boot the monotonic reading belongs to;
    /// empty where the host has no boot ID or no monotonic clock.
    boot_id: String,
    /// Milliseconds of `CLOCK_MONOTONIC`.
    monotonic_millis: u64,
    /// Seconds since the Unix epoch of the wall clock.
    wall_seconds: u64,
}

/// Whether `text` is 32 hexadecimal digits in either case,
/// which is what a claim a release before the machine ID wrote may hold.
/// The identity's boot part is asked a stricter question,
/// `is_boot_id`,
/// because a reader of an identity compares two boot parts as text
/// (`what_a_reader_makes_of_a_holders_identity.rs`,
/// `holder_state_in`):
/// two spellings of one boot are no proof of another boot.
fn is_compact_hex_id(text: &str) -> bool {
    return text.len() == BOOT_ID_LENGTH && text.as_bytes().iter().all(u8::is_ascii_hexdigit);
}

/// What:
///  Whole seconds since the Unix epoch of a wall-clock time,
/// zero when the time is before it.
/// Why:
///  A claim's reading carries wall-clock seconds,
///  and a clock that reads before the epoch counts as the epoch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const secondsSinceEpoch = (time: Date) => Math.max(0, Math.floor(time.getTime() / 1000));
/// ```
fn seconds_since_epoch(time: SystemTime) -> u64 {
    return match time.duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_secs(),
        Err(_before_the_epoch) => 0,
    };
}

/// Methods over a reading.
impl ClaimTime {
    /// A reading of the clocks now.
    pub fn read() -> ClaimTime {
        let monotonic_millis: u64 = capture_stamp() / 1_000_000;
        // Without a monotonic clock the boot ID would pair with a meaningless number, so the reading has none.
        let boot_id: String = if monotonic_millis == 0 {
            String::new()
        } else {
            String::from(current_boot_id())
        };
        let wall_seconds: u64 = seconds_since_epoch(SystemTime::now());
        return ClaimTime {
            machine_id: String::from(current_machine_id()),
            boot_id,
            monotonic_millis,
            wall_seconds,
        };
    }

    /// A reading of the given parts on a machine with no ID,
    /// which is how a test says what the clocks showed.
    pub fn from_parts(
        boot_id: &str,
        monotonic: Duration,
        wall: Duration,
    ) -> ClaimTime {
        return ClaimTime {
            machine_id: String::new(),
            boot_id: boot_id.to_owned(),
            monotonic_millis: u64::try_from(monotonic.as_millis()).unwrap_or(u64::MAX),
            wall_seconds: wall.as_secs(),
        };
    }

    /// The reading `by` later on both clocks,
    /// which is time passing.
    pub fn advanced(
        &self,
        by: Duration,
    ) -> ClaimTime {
        return ClaimTime {
            machine_id: self.machine_id.clone(),
            boot_id: self.boot_id.clone(),
            monotonic_millis: self
                .monotonic_millis
                .saturating_add(u64::try_from(by.as_millis()).unwrap_or(u64::MAX)),
            wall_seconds: self.wall_seconds.saturating_add(by.as_secs()),
        };
    }

    /// The reading `by` earlier on both clocks,
    /// which is how a test makes a claim whose holder last renewed that long ago.
    pub fn rewound(
        &self,
        by: Duration,
    ) -> ClaimTime {
        return ClaimTime {
            machine_id: self.machine_id.clone(),
            boot_id: self.boot_id.clone(),
            monotonic_millis: self
                .monotonic_millis
                .saturating_sub(u64::try_from(by.as_millis()).unwrap_or(u64::MAX)),
            wall_seconds: self.wall_seconds.saturating_sub(by.as_secs()),
        };
    }

    /// The reading with the wall clock set `by` forward and the monotonic clock untouched,
    /// which is a clock step.
    pub fn wall_stepped_forward(
        &self,
        by: Duration,
    ) -> ClaimTime {
        return ClaimTime {
            wall_seconds: self.wall_seconds.saturating_add(by.as_secs()),
            ..self.clone()
        };
    }

    /// The reading with the wall clock set `by` back and the monotonic clock untouched,
    /// which is a clock step.
    pub fn wall_stepped_back(
        &self,
        by: Duration,
    ) -> ClaimTime {
        return ClaimTime {
            wall_seconds: self.wall_seconds.saturating_sub(by.as_secs()),
            ..self.clone()
        };
    }

    /// The reading in another boot,
    /// which is a restart of the host.
    pub fn in_boot(
        &self,
        boot_id: &str,
    ) -> ClaimTime {
        return ClaimTime {
            boot_id: boot_id.to_owned(),
            ..self.clone()
        };
    }

    /// The reading on the machine with the given ID,
    /// which is how a test puts two readings on one machine or on two.
    pub fn on_machine(
        &self,
        machine_id: &str,
    ) -> ClaimTime {
        return ClaimTime {
            machine_id: machine_id.to_owned(),
            ..self.clone()
        };
    }

    /// The reading a wall-clock time stands for where there is nothing else,
    /// such as the modification time of a claim an
    /// earlier release stamped.
    pub fn from_wall(wall: SystemTime) -> ClaimTime {
        return ClaimTime {
            machine_id: String::new(),
            boot_id: String::new(),
            monotonic_millis: 0,
            wall_seconds: seconds_since_epoch(wall),
        };
    }

    /// How long ago `earlier` was,
    /// by the clock the two readings share:
    /// the monotonic clock within one boot,
    /// the wall clock
    /// where either has no boot ID.
    /// A reading from the future of this one counts as no time at all.
    /// Readings of two different
    /// boots share no clock that says how long the earlier holder lived,
    /// so a judge asks `is_past_the_boot_of` first.
    pub fn elapsed_since(
        &self,
        earlier: &ClaimTime,
    ) -> Duration {
        if !self.boot_id.is_empty() && self.boot_id == earlier.boot_id {
            return Duration::from_millis(
                self.monotonic_millis
                    .saturating_sub(earlier.monotonic_millis),
            );
        }
        return Duration::from_secs(self.wall_seconds.saturating_sub(earlier.wall_seconds));
    }

    /// What:
    ///  Whether `earlier` was read in a boot this reading is not in,
    /// on the same machine,
    /// so whoever took it is gone.
    /// Why:
    ///   A restart ends every process of the host,
    /// so the holder of an earlier boot's claim is dead and waiting out its
    ///  lease on the wall clock only strands the claim when the clock was set back at boot.
    /// A different boot ID of another
    ///  machine says nothing about the holder,
    /// which may be running there,
    /// so the answer is yes only when both machine IDs
    ///  are known and equal.
    /// Without a boot ID or a machine ID on either side there is nothing to compare,
    /// and the answer is
    ///  no:
    /// the lease decides.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// now.machineId !== '' && now.machineId === then.machineId
    ///   && now.bootId !== '' && then.bootId !== '' && now.bootId !== then.bootId
    /// ```
    pub fn is_past_the_boot_of(
        &self,
        earlier: &ClaimTime,
    ) -> bool {
        let same_known_machine: bool =
            !self.machine_id.is_empty() && self.machine_id == earlier.machine_id;
        return same_known_machine
            && !self.boot_id.is_empty()
            && !earlier.boot_id.is_empty()
            && self.boot_id != earlier.boot_id;
    }

    /// The reading as the file-name parts `boot~monotonic~wall~machine`;
    /// a reading with no machine ID leaves the last part
    /// out,
    /// which is the form every release before machine IDs wrote and reads.
    pub fn encode(&self) -> String {
        let without_machine: String = format!(
            "{}{FIELD_SEPARATOR}{}{FIELD_SEPARATOR}{}",
            self.boot_id, self.monotonic_millis, self.wall_seconds
        );
        if self.machine_id.is_empty() {
            return without_machine;
        }
        return format!("{without_machine}{FIELD_SEPARATOR}{}", self.machine_id);
    }

    /// The reading `encode` wrote,
    /// or nothing for any other text.
    /// The form without a machine ID,
    /// which releases before
    /// machine IDs wrote into claims that may still be on disk,
    /// reads as a reading with none.
    pub fn decode(text: &str) -> Option<ClaimTime> {
        let parts: Vec<&str> = text.split(FIELD_SEPARATOR).collect();
        if parts.len() != PARTS_WITHOUT_MACHINE && parts.len() != PARTS_WITH_MACHINE {
            return None;
        }
        let boot_id: &str = parts[0];
        let monotonic_millis: u64 = parts[1].parse().ok()?;
        let wall_seconds: u64 = parts[2].parse().ok()?;
        let machine_id: &str = parts.get(PARTS_WITH_MACHINE - 1).copied().unwrap_or("");
        let boot_id_fits: bool = boot_id.is_empty() || is_compact_hex_id(boot_id);
        // A stored stamp is read as it was written: an uppercase or all-zero machine ID that an earlier release accepted still decodes.
        let machine_id_fits: bool =
            parts.len() == PARTS_WITHOUT_MACHINE || is_compact_hex_id(machine_id);
        if !boot_id_fits || !machine_id_fits {
            return None;
        }
        return Some(ClaimTime {
            machine_id: machine_id.to_owned(),
            boot_id: boot_id.to_owned(),
            monotonic_millis,
            wall_seconds,
        });
    }
}

/// Clock controls stay out of the release executable.
#[cfg(test)]
#[path = "claim_time_tests.rs"]
mod tests;
