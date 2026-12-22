//! What:
//!  JSON summaries of slot attempts and holders for fixture comparison.
//! Why:
//!  Captured ownership rows compare the taken slot,
//!  generation and holder list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! taken.kind === 'taken' ? { kind: 'taken', slot, generation } : { kind: 'full', holders };
//! ```

use crate::gate_slot_json_values::{array, number, object, text};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_taking::{
    SlotAttempt,
    SlotHolder,
};
use serde_json::Value;

/// Summarizes one slot holder with the captured pid tokens.
pub fn holder_value(
    holder: &SlotHolder,
    self_pid: u64,
) -> Value {
    return match holder {
        SlotHolder::Process {
            holder: process,
        } => {
            let pid: &str = if process.pid == self_pid {
                "<pid>"
            } else {
                "<holder-pid>"
            };
            object(vec![
                ("kind", text("process")),
                ("slot", number(process.slot)),
                ("pid", text(pid)),
            ])
        }
        SlotHolder::EarlierRelease {
            holder: earlier,
        } => object(vec![
            ("kind", text("earlier-release")),
            ("slot", number(earlier.slot)),
        ]),
    };
}

/// Summarizes one slot attempt for a fixture row.
pub fn attempt_value(
    attempt: &SlotAttempt,
    self_pid: u64,
) -> Value {
    return match attempt {
        SlotAttempt::Taken {
            taken,
        } => object(vec![
            ("kind", text("taken")),
            ("slot", number(taken.slot)),
            ("generation", number(taken.claim.generation)),
        ]),
        SlotAttempt::Full {
            holders,
        } => {
            let listed: Vec<Value> = holders
                .iter()
                .map(|holder| return holder_value(holder, self_pid))
                .collect();
            object(vec![
                ("kind", text("full")),
                ("holders", array(listed)),
            ])
        }
    };
}

/// Summarizes the holders of a full attempt.
pub fn holders_value(
    holders: &[SlotHolder],
    self_pid: u64,
) -> Value {
    let listed: Vec<Value> = holders
        .iter()
        .map(|holder| return holder_value(holder, self_pid))
        .collect();
    return array(listed);
}
