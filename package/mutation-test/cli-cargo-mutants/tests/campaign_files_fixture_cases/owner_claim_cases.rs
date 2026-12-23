//! What:
//!  Replay of the owner-claim reference cases.
//! Why:
//!  Claim generations,
//!  liveness,
//!  hooks,
//!  contention and release tombstones are captured before the Rust port.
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
use super::fixture_value_helpers::{
    input_string,
    optional_string,
};
/// Import the shared outcome and busy-owner JSON builders.
use super::owner_claim_fixture_values::{
    busy_owner_value,
    outcome_value,
};
/// Import the typed error.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_errors::CampaignFilesError;
/// Import the claim acquisition functions and types.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_owner_claim::{
    ClaimHooks,
    ClaimOutcome,
    live_owner_of,
    take_claim,
    take_claim_with_hooks,
};
/// Import ordered JSON values for returned fixture values.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import claim record text and path helpers.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::{
    ClaimPathInput,
    ClaimRecord,
    claim_path,
    encode_claim_record,
};
use serde_json::Value;
use std::cell::Cell;
use std::sync::{
    Arc,
    Barrier,
};

/// What:
///  `replay()` runs every committed owner-claim case.
/// Why:
///  The fixture test calls this one entry point for the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/campaign-file-lifecycle/owner-claim.json"),
        &[
            ("takeClaim", take_claim_case),
            ("takeClaimAndRelease", take_and_release_case),
            ("takeClaimWithHooks", take_with_hooks_case),
            ("takeClaimConcurrent", take_concurrent_case),
            ("liveOwnerOf", live_owner_case),
        ],
    );
}

/// Plants one self-owned claim file as another test step would leave it.
fn plant_self_claim(
    context: &CaseContext,
    directory: &str,
    prefix: &str,
    generation: u64,
) -> Result<(), CampaignFilesError> {
    let path: String = claim_path(&ClaimPathInput {
        directory,
        prefix,
        generation,
    });
    let namespace: Option<String> = if context.self_namespace.is_empty() {
        None
    } else {
        Some(context.self_namespace.clone())
    };
    let record = ClaimRecord::Owned {
        pid: context.self_pid,
        birth: context.self_birth.clone(),
        namespace,
    };
    std::fs::write(path.as_str(), encode_claim_record(&record).as_bytes())?;
    return Ok(());
}

/// Replays one `takeClaim` case.
fn take_claim_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let prefix: String = input_string(input, "prefix");
    return match take_claim(directory.as_str(), prefix.as_str()) {
        Ok(outcome) => OperationOutcome::Value(outcome_value(outcome)),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one `takeClaimAndRelease` case,
/// releasing twice like the TypeScript test.
fn take_and_release_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let prefix: String = input_string(input, "prefix");
    let outcome = match take_claim(directory.as_str(), prefix.as_str()) {
        Ok(found) => found,
        Err(error) => return OperationOutcome::Error(error),
    };
    let ClaimOutcome::Held {
        mut claim,
    } = outcome
    else {
        panic!("takeClaimAndRelease expected a held claim");
    };
    let mut value = JsObject::new();
    value.set(String::from("kind"), JsValue::string("held"));
    value.set(String::from("path"), JsValue::string(claim.path()));
    value.set(
        String::from("generation"),
        JsValue::number_from_integer(claim.generation() as i64),
    );
    if let Err(error) = claim.release() {
        return OperationOutcome::Error(error);
    }
    if let Err(error) = claim.release() {
        return OperationOutcome::Error(error);
    }
    return OperationOutcome::Value(JsValue::object(value));
}

/// Replays one `takeClaimWithHooks` case.
fn take_with_hooks_case(
    input: &Value,
    context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let prefix: String = input_string(input, "prefix");
    let listing_action: Option<String> = optional_string(input, "afterListing");
    let publishing_action: Option<String> = optional_string(input, "afterPublishing");
    let has_listing: bool = listing_action.is_some();
    let has_publishing: bool = publishing_action.is_some();
    let acted = Cell::new(false);
    let listing_directory: String = directory.clone();
    let listing_prefix: String = prefix.clone();
    let mut after_listing = move || -> Result<(), CampaignFilesError> {
        if acted.get() {
            return Ok(());
        }
        let Some(action) = listing_action.as_deref() else {
            return Ok(());
        };
        acted.set(true);
        return match action {
            "plantNewerSelf" => plant_self_claim(
                context,
                listing_directory.as_str(),
                listing_prefix.as_str(),
                3,
            ),
            "claimAndReleaseSelf" => {
                let outcome = take_claim(listing_directory.as_str(), listing_prefix.as_str())?;
                match outcome {
                    ClaimOutcome::Held {
                        mut claim,
                    } => claim.release(),
                    ClaimOutcome::Busy {
                        ..
                    } => panic!("hook expected a held claim"),
                }
            }
            other => panic!("unknown afterListing {other}"),
        };
    };
    let publishing_directory: String = directory.clone();
    let publishing_prefix: String = prefix.clone();
    let mut after_publishing = move || -> Result<(), CampaignFilesError> {
        let Some(action) = publishing_action.as_deref() else {
            return Ok(());
        };
        return match action {
            "removePublishedAndPlantNewerSelf" => {
                let published: String = claim_path(&ClaimPathInput {
                    directory: publishing_directory.as_str(),
                    prefix: publishing_prefix.as_str(),
                    generation: 1,
                });
                let _removal: Result<(), std::io::Error> = std::fs::remove_file(published.as_str());
                plant_self_claim(
                    context,
                    publishing_directory.as_str(),
                    publishing_prefix.as_str(),
                    3,
                )
            }
            other => panic!("unknown afterPublishing {other}"),
        };
    };
    let mut hooks = ClaimHooks::none();
    if has_listing {
        hooks.after_listing = Some(&mut after_listing);
    }
    if has_publishing {
        hooks.after_publishing = Some(&mut after_publishing);
    }
    return match take_claim_with_hooks(directory.as_str(), prefix.as_str(), &mut hooks) {
        Ok(outcome) => OperationOutcome::Value(outcome_value(outcome)),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Runs eight concurrent take-claim attempts and releases the winner after all finish.
fn concurrent_take_claims(
    directory: &str,
    prefix: &str,
    count: usize,
) -> Result<(usize, usize), CampaignFilesError> {
    let start = Arc::new(Barrier::new(count));
    let finish = Arc::new(Barrier::new(count));
    let outcome = std::thread::scope(|scope| -> Result<(usize, usize), CampaignFilesError> {
        let mut handles = Vec::new();
        for _index in 0..count {
            let thread_directory: String = directory.to_owned();
            let thread_prefix: String = prefix.to_owned();
            let thread_start = Arc::clone(&start);
            let thread_finish = Arc::clone(&finish);
            handles.push(scope.spawn(move || -> Result<bool, CampaignFilesError> {
                thread_start.wait();
                let outcome = take_claim(thread_directory.as_str(), thread_prefix.as_str())?;
                let held_claim = match outcome {
                    ClaimOutcome::Held {
                        claim,
                    } => Some(claim),
                    ClaimOutcome::Busy {
                        ..
                    } => None,
                };
                thread_finish.wait();
                let is_held: bool = held_claim.is_some();
                if let Some(mut claim) = held_claim {
                    claim.release()?;
                }
                return Ok(is_held);
            }));
        }
        let mut held: usize = 0;
        let mut busy: usize = 0;
        for handle in handles {
            let result = handle.join().expect("claim thread joined");
            match result? {
                true => held += 1,
                false => busy += 1,
            }
        }
        return Ok((held, busy));
    });
    return outcome;
}

/// Replays one concurrent claim case.
fn take_concurrent_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let prefix: String = input_string(input, "prefix");
    let count: usize = super::fixture_value_helpers::input_u64(input, "count") as usize;
    return match concurrent_take_claims(directory.as_str(), prefix.as_str(), count) {
        Ok((held, busy)) => {
            let mut object = JsObject::new();
            object.set(
                String::from("held"),
                JsValue::number_from_integer(held as i64),
            );
            object.set(
                String::from("busy"),
                JsValue::number_from_integer(busy as i64),
            );
            OperationOutcome::Value(JsValue::object(object))
        }
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one `liveOwnerOf` case.
fn live_owner_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let prefix: String = input_string(input, "prefix");
    return match live_owner_of(directory.as_str(), prefix.as_str()) {
        Ok(Some(owner)) => OperationOutcome::Value(busy_owner_value(&owner)),
        Ok(None) => OperationOutcome::Value(JsValue::Null),
        Err(error) => OperationOutcome::Error(error),
    };
}
