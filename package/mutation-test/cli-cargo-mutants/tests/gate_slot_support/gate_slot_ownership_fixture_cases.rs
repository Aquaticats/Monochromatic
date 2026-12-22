//! What:
//!  Builds the ownership fixture outcomes for the captured slot cases.
//! Why:
//!  The test file stays small while each captured case runs in a disposable tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await takeAnySlot({ options });
//! ```

use crate::gate_slot_attempt_values;
use crate::gate_slot_json_values::{
    array,
    number,
    object,
    text as string_value,
};
use crate::gate_slot_live_process;
use crate::gate_slot_normalize;
use crate::gate_slot_old_holder;
use crate::gate_slot_ownership_refusal_case;
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    claim_path,
    encode_claim_record,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_arguments::GateSlotOptions;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_claim_files::list_generations;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_taking::{
    SlotAttempt,
    take_any_slot,
};
use rustix::fs::{
    AtFlags,
    CWD,
    Timestamps,
    Timespec,
    utimensat,
};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Builds options for one disposable slot directory.
fn options_for(
    root: &Path,
    slot_count: u64,
) -> GateSlotOptions {
    return GateSlotOptions {
        slot_count,
        lock_directory: root.to_string_lossy().into_owned(),
        poll_interval_ms: 600_000,
        notice_interval_ms: 600_000,
        command: vec![String::from("cmd")],
    };
}

/// Releases a taken slot's lock and claim.
fn release_taken(attempt: &mut SlotAttempt) {
    if let SlotAttempt::Taken {
        taken,
    } = attempt
    {
        taken.legacy_lock.release();
        taken
            .claim
            .release()
            .expect("claim released");
    }
}

/// Runs one captured ownership case in its disposable directory.
pub fn run_case(
    id: &str,
    root: &Path,
) -> Value {
    let self_pid: u64 = u64::from(std::process::id());
    let root_text: String = root.to_string_lossy().into_owned();
    let root_str: &str = root_text.as_str();
    let raw: Value = match id {
        "takes lowest free slots and reports every holder" => {
            let options = options_for(root, 2);
            let mut first = take_any_slot(&options).expect("first take");
            let mut second = take_any_slot(&options).expect("second take");
            let third = take_any_slot(&options).expect("third take");
            let values: Vec<Value> = vec![
                gate_slot_attempt_values::attempt_value(&first, self_pid),
                gate_slot_attempt_values::attempt_value(&second, self_pid),
                gate_slot_attempt_values::attempt_value(&third, self_pid),
            ];
            release_taken(&mut first);
            release_taken(&mut second);
            array(values)
        }
        "reuses released slot as next generation" => {
            let options = options_for(root, 1);
            let mut first = take_any_slot(&options).expect("first take");
            let first_generation: u64 = match &first {
                SlotAttempt::Taken {
                    taken,
                } => taken.claim.generation,
                SlotAttempt::Full {
                    holders: _,
                } => panic!("first slot was full"),
            };
            release_taken(&mut first);
            let mut second = take_any_slot(&options).expect("second take");
            let (second_kind, second_generation): (&str, u64) = match &second {
                SlotAttempt::Taken {
                    taken,
                } => ("taken", taken.claim.generation),
                SlotAttempt::Full {
                    holders: _,
                } => ("full", 0),
            };
            release_taken(&mut second);
            object(vec![
                ("firstGeneration", number(first_generation)),
                ("secondKind", string_value(second_kind)),
                ("secondGeneration", number(second_generation)),
            ])
        }
        "takes over killed holder as next generation" => {
            let options = options_for(root, 1);
            let mut process = gate_slot_live_process::LiveProcess::start();
            gate_slot_live_process::plant_live_claim(root, "slot-1.owner", 1, process.pid);
            let before = take_any_slot(&options).expect("full before kill");
            let before_holders: Value = match &before {
                SlotAttempt::Full {
                    holders,
                } => gate_slot_attempt_values::holders_value(holders.as_slice(), self_pid),
                SlotAttempt::Taken {
                    taken: _,
                } => panic!("expected full before kill"),
            };
            process.kill();
            let mut after = take_any_slot(&options).expect("take after kill");
            let (after_kind, after_slot, after_generation): (&str, u64, u64) =
                match &after {
                    SlotAttempt::Taken {
                        taken,
                    } => ("taken", taken.slot, taken.claim.generation),
                    SlotAttempt::Full {
                        holders: _,
                    } => ("full", 0, 0),
                };
            release_taken(&mut after);
            let generations: Vec<Value> =
                list_generations(root_str, "slot-1.owner")
                    .expect("generations listed")
                    .into_iter()
                    .map(|value| return number(value))
                    .collect();
            object(vec![
                ("beforeKind", string_value("full")),
                ("beforeHolders", before_holders),
                ("afterKind", string_value(after_kind)),
                ("afterSlot", number(after_slot)),
                ("afterGeneration", number(after_generation)),
                ("generations", array(generations)),
            ])
        }
        "keeps foreign namespace claim and frees earlier boot claim" => {
            let options = options_for(root, 1);
            let boot_text: String =
                fs::read_to_string("/proc/sys/kernel/random/boot_id")
                    .expect("boot id readable")
                    .trim()
                    .to_string();
            let pid_max_text: String =
                fs::read_to_string("/proc/sys/kernel/pid_max")
                    .expect("pid max readable")
                    .trim()
                    .to_string();
            let pid_max: u64 = pid_max_text.parse().expect("pid max number");
            let path: String = claim_path(&ClaimPathInput {
                directory: root_str,
                prefix: "slot-1.owner",
                generation: 1,
            });
            let live_birth: String = format!("linux:1@{boot_text}");
            let live_record: ClaimRecord = ClaimRecord::Owned {
                pid: pid_max,
                birth: live_birth,
                namespace: Some(String::from("pid:[not-this-namespace]")),
            };
            fs::write(path.as_str(), encode_claim_record(&live_record))
                .expect("foreign claim written");
            let live = take_any_slot(&options).expect("live foreign take");
            let live_kind: &str = match &live {
                SlotAttempt::Taken {
                    taken: _,
                } => "taken",
                SlotAttempt::Full {
                    holders: _,
                } => "full",
            };
            let old_seconds: i64 = 1_700_000_000;
            let stamp: Timespec = Timespec {
                tv_sec: old_seconds,
                tv_nsec: 0,
            };
            let stamps: Timestamps = Timestamps {
                last_access: stamp,
                last_modification: stamp,
            };
            let touched = utimensat(
                CWD,
                path.as_str(),
                &stamps,
                AtFlags::empty(),
            );
            touched.expect("claim file aged");
            let still_live = take_any_slot(&options).expect("aged foreign take");
            let still_kind: &str = match &still_live {
                SlotAttempt::Taken {
                    taken: _,
                } => "taken",
                SlotAttempt::Full {
                    holders: _,
                } => "full",
            };
            let earlier_record: ClaimRecord = ClaimRecord::Owned {
                pid: pid_max,
                birth: String::from("linux:1@an-earlier-boot"),
                namespace: Some(String::from("pid:[not-this-namespace]")),
            };
            fs::write(path.as_str(), encode_claim_record(&earlier_record))
                .expect("earlier boot claim written");
            let mut freed = take_any_slot(&options).expect("earlier boot take");
            let (freed_kind, freed_slot): (&str, u64) = match &freed {
                SlotAttempt::Taken {
                    taken,
                } => ("taken", taken.slot),
                SlotAttempt::Full {
                    holders: _,
                } => ("full", 0),
            };
            release_taken(&mut freed);
            object(vec![
                ("liveKind", string_value(live_kind)),
                ("stillLiveKind", string_value(still_kind)),
                ("freedKind", string_value(freed_kind)),
                ("freedSlot", number(freed_slot)),
            ])
        }
        "respects legacy lock then frees slot and keeps lock file" => {
            let options = options_for(root, 2);
            let lock_path = root.join("slot-1.lock");
            let mut holder = gate_slot_old_holder::start_old_holder(lock_path.as_path());
            let mut slot_two = take_any_slot(&options).expect("take slot two");
            let taken_slot: u64 = match &slot_two {
                SlotAttempt::Taken {
                    taken: found,
                } => found.slot,
                SlotAttempt::Full {
                    holders: _,
                } => 0,
            };
            let full = take_any_slot(&options).expect("full while both held");
            let full_value: Value = gate_slot_attempt_values::attempt_value(&full, self_pid);
            holder.kill();
            let mut slot_one = take_any_slot(&options).expect("take slot one");
            let freed_slot: u64 = match &slot_one {
                SlotAttempt::Taken {
                    taken: found,
                } => found.slot,
                SlotAttempt::Full {
                    holders: _,
                } => 0,
            };
            release_taken(&mut slot_two);
            release_taken(&mut slot_one);
            let mut files: Vec<String> = fs::read_dir(root)
                .expect("slot directory listed")
                .map(|entry| {
                    return entry
                        .expect("slot entry")
                        .file_name()
                        .to_string_lossy()
                        .into_owned();
                })
                .filter(|name| return name.ends_with(".lock"))
                .collect();
            files.sort();
            let file_values: Vec<Value> =
                files.iter().map(|name| return string_value(name)).collect();
            object(vec![
                ("takenSlot", number(taken_slot)),
                ("full", full_value),
                ("freedSlot", number(freed_slot)),
                ("files", array(file_values)),
            ])
        }
        "refuses directory at slot file and holds no claim"
        | "refuses named pipe at slot file and holds no claim" => {
            let options = options_for(root, 2);
            gate_slot_ownership_refusal_case::refusal_case(id, root, &options)
        }
        other => panic!("unknown ownership case {other}"),
    };
    let pid_text: String = self_pid.to_string();
    return gate_slot_normalize::normalize(&raw, root_str, pid_text.as_str());
}
