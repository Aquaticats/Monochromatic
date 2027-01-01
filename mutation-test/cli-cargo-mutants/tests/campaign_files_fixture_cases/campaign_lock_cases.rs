//! What:
//!  Replay of the campaign-lock reference cases.
//! Why:
//!  Lock lifecycle,
//!  legacy kernel-lock refusals and contention are captured before the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) replay(testCase);
//! ```

/// Import the fixture driver and input helpers.
use super::fixture_context_and_tree::CaseContext;
use super::fixture_driver::{
    OperationOutcome,
    replay_fixture,
};
use super::fixture_value_helpers::input_string;
/// Import the typed error and legacy conflict status.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_errors::{
    CampaignFilesError,
    SLOT_CONFLICT_EXIT_STATUS,
};
/// Import the lock entry point and claim series prefix.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_lock::{
    CAMPAIGN_CLAIM_PREFIX,
    acquire_campaign_lock,
};
/// Import owner lookup for the legacy give-back case.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_owner_claim::live_owner_of;
/// Import ordered JSON values for returned fixture values.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import exclusive kernel locking for the legacy side of the contention cases.
use rustix::fs::{
    FlockOperation,
    flock,
};
use serde_json::Value;
use std::fs::File;
use std::fs::OpenOptions;
use std::sync::{
    Arc,
    Barrier,
};

/// What:
///  `replay()` runs every committed campaign-lock case.
/// Why:
///  The fixture test calls this one entry point for the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/campaign-file-lifecycle/campaign-lock.json"),
        &[
            ("campaignLockConstants", constants),
            ("acquireCampaignLock", acquire_case),
            ("campaignLockLifecycle", lifecycle_case),
            ("campaignLockLegacyBusy", legacy_busy_case),
            ("campaignLockLegacyBusyOwner", legacy_busy_owner_case),
            ("campaignLockBlocksLegacy", blocks_legacy_case),
            ("campaignLockConcurrent", concurrent_case),
        ],
    );
}

/// Returns the exported lock constants as one object.
fn constants(
    _input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let mut record = JsObject::new();
    record.set(
        String::from("campaignClaimPrefix"),
        JsValue::string(CAMPAIGN_CLAIM_PREFIX),
    );
    record.set(
        String::from("slotConflictExitCode"),
        JsValue::number_from_integer(SLOT_CONFLICT_EXIT_STATUS as i64),
    );
    return OperationOutcome::Value(JsValue::object(record));
}

/// Holds an exclusive kernel lock on one directory as the earlier release did.
fn hold_legacy_directory(path: &str) -> Result<File, CampaignFilesError> {
    let file = OpenOptions::new().read(true).open(path)?;
    match flock(&file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => return Ok(file),
        Err(error) => return Err(std::io::Error::from(error).into()),
    }
}

/// Probes one directory with a fresh nonblocking exclusive kernel lock.
fn probe_legacy(path: &str) -> Result<i32, CampaignFilesError> {
    let file = OpenOptions::new().read(true).open(path)?;
    return match flock(&file, FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(0),
        Err(error) if error == rustix::io::Errno::WOULDBLOCK => Ok(SLOT_CONFLICT_EXIT_STATUS),
        Err(error) => Err(std::io::Error::from(error).into()),
    };
}

/// Builds the JSON value of one live owner lookup.
fn owner_value(
    owner: Option<
        monochromatic_mutation_test_cli_cargo_mutants::campaign_files_owner_claim::BusyOwner,
    >
) -> JsValue {
    return match owner {
        None => JsValue::Null,
        Some(found) => {
            let mut object = JsObject::new();
            object.set(
                String::from("pid"),
                JsValue::number_from_integer(found.pid as i64),
            );
            object.set(String::from("path"), JsValue::string(found.path.as_str()));
            JsValue::object(object)
        }
    };
}

/// Replays one acquire-and-release case.
fn acquire_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let evidence: String = input_string(input, "evidence");
    return match acquire_campaign_lock(evidence.as_str()) {
        Ok(mut lock) => match lock.release() {
            Ok(()) => OperationOutcome::Value(JsValue::Null),
            Err(error) => OperationOutcome::Error(error),
        },
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one second-attempt refusal followed by release and re-acquisition.
fn lifecycle_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let evidence: String = input_string(input, "evidence");
    let mut first = match acquire_campaign_lock(evidence.as_str()) {
        Ok(found) => found,
        Err(error) => return OperationOutcome::Error(error),
    };
    let second_reason: String = match acquire_campaign_lock(evidence.as_str()) {
        Ok(mut second) => {
            let _release: Result<(), CampaignFilesError> = second.release();
            String::from("unexpected-held")
        }
        Err(error) => error.to_string(),
    };
    if let Err(error) = first.release() {
        return OperationOutcome::Error(error);
    }
    let mut third = match acquire_campaign_lock(evidence.as_str()) {
        Ok(found) => found,
        Err(error) => return OperationOutcome::Error(error),
    };
    if let Err(error) = third.release() {
        return OperationOutcome::Error(error);
    }
    let mut record = JsObject::new();
    record.set(
        String::from("secondReason"),
        JsValue::string(second_reason.as_str()),
    );
    return OperationOutcome::Value(JsValue::object(record));
}

/// Replays one acquisition against an earlier-release lock holder.
fn legacy_busy_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let evidence: String = input_string(input, "evidence");
    let held = match hold_legacy_directory(evidence.as_str()) {
        Ok(file) => file,
        Err(error) => return OperationOutcome::Error(error),
    };
    let outcome = acquire_campaign_lock(evidence.as_str());
    drop(held);
    return match outcome {
        Ok(mut lock) => {
            let _release: Result<(), CampaignFilesError> = lock.release();
            OperationOutcome::Value(JsValue::string("<unexpected-held>"))
        }
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one legacy refusal that must give its claim back for owner lookup.
fn legacy_busy_owner_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let evidence: String = input_string(input, "evidence");
    let held = match hold_legacy_directory(evidence.as_str()) {
        Ok(file) => file,
        Err(error) => return OperationOutcome::Error(error),
    };
    let message: String = match acquire_campaign_lock(evidence.as_str()) {
        Ok(mut lock) => {
            let _release: Result<(), CampaignFilesError> = lock.release();
            String::from("<unexpected-held>")
        }
        Err(error) => error.to_string(),
    };
    let owner = match live_owner_of(evidence.as_str(), CAMPAIGN_CLAIM_PREFIX) {
        Ok(found) => found,
        Err(error) => return OperationOutcome::Error(error),
    };
    drop(held);
    let mut record = JsObject::new();
    record.set(String::from("message"), JsValue::string(message.as_str()));
    record.set(String::from("owner"), owner_value(owner));
    return OperationOutcome::Value(JsValue::object(record));
}

/// Replays one held lock that refuses an earlier release,
/// then allows it after release.
fn blocks_legacy_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let evidence: String = input_string(input, "evidence");
    let mut lock = match acquire_campaign_lock(evidence.as_str()) {
        Ok(found) => found,
        Err(error) => return OperationOutcome::Error(error),
    };
    let while_held: i32 = match probe_legacy(evidence.as_str()) {
        Ok(status) => status,
        Err(error) => return OperationOutcome::Error(error),
    };
    if let Err(error) = lock.release() {
        return OperationOutcome::Error(error);
    }
    let after_release: i32 = match probe_legacy(evidence.as_str()) {
        Ok(status) => status,
        Err(error) => return OperationOutcome::Error(error),
    };
    let mut record = JsObject::new();
    record.set(
        String::from("whileHeld"),
        JsValue::number_from_integer(i64::from(while_held)),
    );
    record.set(
        String::from("afterRelease"),
        JsValue::number_from_integer(i64::from(after_release)),
    );
    return OperationOutcome::Value(JsValue::object(record));
}

/// Runs concurrent acquisitions and returns held,
///  busy and all-busy-say-another-run counts.
fn concurrent_acquisitions(
    evidence: &str,
    count: usize,
) -> Result<(usize, usize, bool), CampaignFilesError> {
    let start = Arc::new(Barrier::new(count));
    let finish = Arc::new(Barrier::new(count));
    let outcome = std::thread::scope(
        |scope| -> Result<(usize, usize, bool), CampaignFilesError> {
            let mut handles = Vec::new();
            for _index in 0..count {
                let thread_evidence: String = evidence.to_owned();
                let thread_start = Arc::clone(&start);
                let thread_finish = Arc::clone(&finish);
                handles.push(
                    scope.spawn(move || -> Result<(bool, bool), CampaignFilesError> {
                        thread_start.wait();
                        let (held_lock, all_say_another) =
                            match acquire_campaign_lock(thread_evidence.as_str()) {
                                Ok(lock) => (Some(lock), true),
                                Err(error) => (None, error.to_string().contains("Another run")),
                            };
                        thread_finish.wait();
                        let is_held: bool = held_lock.is_some();
                        if let Some(mut lock) = held_lock {
                            lock.release()?;
                        }
                        return Ok((is_held, all_say_another));
                    }),
                );
            }
            let mut held: usize = 0;
            let mut busy: usize = 0;
            let mut all_say: bool = true;
            for handle in handles {
                let (is_held, said_another) = handle.join().expect("lock thread joined")?;
                if is_held {
                    held += 1;
                } else {
                    busy += 1;
                    if !said_another {
                        all_say = false;
                    }
                }
            }
            return Ok((held, busy, all_say));
        },
    );
    return outcome;
}

/// Replays one concurrent lock case followed by another acquisition.
fn concurrent_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let evidence: String = input_string(input, "evidence");
    let count: usize = super::fixture_value_helpers::input_u64(input, "count") as usize;
    let (held, busy, all_say) = match concurrent_acquisitions(evidence.as_str(), count) {
        Ok(found) => found,
        Err(error) => return OperationOutcome::Error(error),
    };
    let mut again = match acquire_campaign_lock(evidence.as_str()) {
        Ok(found) => found,
        Err(error) => return OperationOutcome::Error(error),
    };
    if let Err(error) = again.release() {
        return OperationOutcome::Error(error);
    }
    let mut record = JsObject::new();
    record.set(
        String::from("held"),
        JsValue::number_from_integer(held as i64),
    );
    record.set(
        String::from("busy"),
        JsValue::number_from_integer(busy as i64),
    );
    record.set(String::from("allBusySayAnotherRun"), JsValue::Bool(all_say));
    record.set(String::from("againHeld"), JsValue::Bool(true));
    return OperationOutcome::Value(JsValue::object(record));
}
