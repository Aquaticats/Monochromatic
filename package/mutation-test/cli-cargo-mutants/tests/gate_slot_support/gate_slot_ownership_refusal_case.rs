//! What:
//!  Runs the directory and named-pipe slot-file refusal cases.
//! Why:
//!  A non-plain slot file must refuse and give its claim back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await takeAnySlot({ options });
//! ```

use crate::gate_slot_json_values::{
    object,
    text as string_value,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_arguments::GateSlotOptions;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_claims::live_owner_of;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_errors::GateSlotError;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_taking::take_any_slot;
use rustix::fs::{
    CWD,
    Mode,
    mkfifoat,
};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Summarizes a claim error as a fixture outcome object.
fn error_value(error: &GateSlotError) -> Value {
    let kind: &str = match error {
        GateSlotError::Tooling {
            message: _,
        } => "tooling",
        GateSlotError::System {
            failure: _,
        } => "other",
    };
    return object(vec![
        ("ok", Value::Bool(false)),
        ("kind", string_value(kind)),
        ("name", string_value(error.name())),
        ("message", string_value(error.message())),
    ]);
}

/// Creates the refused slot path and returns the normalized outcome object.
pub fn refusal_case(
    id: &str,
    root: &Path,
    options: &GateSlotOptions,
) -> Value {
    let lock_path = root.join("slot-1.lock");
    if id.contains("directory") {
        fs::create_dir(lock_path.as_path()).expect("slot path directory");
    } else {
        let made = mkfifoat(
            CWD,
            lock_path.to_str().expect("UTF-8 lock path"),
            Mode::from_raw_mode(0o600),
        );
        made.expect("slot path named pipe");
    }
    let refused = take_any_slot(options);
    let error: GateSlotError = refused.expect_err("slot path refused");
    let root_text: String = root.to_string_lossy().into_owned();
    let owner = live_owner_of(root_text.as_str(), "slot-1.owner")
        .expect("live owner lookup");
    let owner_text: &str = match owner {
        Some(_) => "present",
        None => "none",
    };
    return object(vec![
        ("outcome", error_value(&error)),
        ("liveOwner", string_value(owner_text)),
    ]);
}
