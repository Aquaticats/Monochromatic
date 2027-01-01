//! What:
//!  JSON builders for owner-claim fixture outcomes and busy owners.
//! Why:
//!  The owner-claim replay module and its hook helpers share one returned shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // return { kind: 'held', path, generation };
//! ```

/// Import the claim outcome and busy owner types.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_owner_claim::{
    BusyOwner,
    ClaimOutcome,
};
/// Import the ordered JSON object and value constructors.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};

/// Converts one claim outcome to the fixture JSON shape without releasing held claims.
pub fn outcome_value(outcome: ClaimOutcome) -> JsValue {
    let mut object = JsObject::new();
    match outcome {
        ClaimOutcome::Held {
            claim,
        } => {
            // What: Record a held outcome by its claim path and generation.
            // Why:  The fixture compares those fields and leaves the claim file held.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'held', path: claim.path, generation: claim.generation };
            // ```
            object.set(String::from("kind"), JsValue::string("held"));
            object.set(String::from("path"), JsValue::string(claim.path()));
            object.set(
                String::from("generation"),
                JsValue::number_from_integer(claim.generation() as i64),
            );
        }
        ClaimOutcome::Busy {
            owner,
        } => {
            // What: Record the live owner that refused the claim.
            // Why:  Captured busy outcomes compare the owner id and claim file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'busy', owner: { pid: owner.pid, path: owner.path } };
            // ```
            object.set(String::from("kind"), JsValue::string("busy"));
            object.set(String::from("owner"), busy_owner_value(&owner));
        }
    }
    return JsValue::object(object);
}

/// Builds the JSON value of one busy owner.
pub fn busy_owner_value(owner: &BusyOwner) -> JsValue {
    // What: Create the owner object with pid and path fields.
    // Why:  Busy outcomes and live-owner lookups share this shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { pid: owner.pid, path: owner.path };
    // ```
    let mut object = JsObject::new();
    object.set(
        String::from("pid"),
        JsValue::number_from_integer(owner.pid as i64),
    );
    object.set(String::from("path"), JsValue::string(owner.path.as_str()));
    return JsValue::object(object);
}
