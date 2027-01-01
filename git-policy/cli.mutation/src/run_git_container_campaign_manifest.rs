//! Ordered manifest record of the Git container mutation campaign.
//!
//! What:
//!  Renders the facts,
//!  baseline proof,
//!  pass number,
//!  deferred obligation,
//!  pass-one summary,
//!  scopes and limits under the captured field order.
//! Why:
//!  The shared runner writes this value with `evidenceJson` and its keys must match the TypeScript manifest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // manifest({ baseImage, toolSha256, container, command, baselineProof, pass })
//! ```

/// Import the campaign preparation the manifest summarizes.
use crate::git_mutation_container_campaign::GitMutationCampaignPreparation;
/// Import the obligation field and record.
use crate::planted_evidence_manifest::{
    OBLIGATION_FIELD,
    PlantedObligation,
};
/// Import the ordered JSON object and value types.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// What:
/// `CampaignPasses` is the pass numbers a campaign manifest records;
/// its sibling a bare integer pair would lose the manifest's pass field names.
/// Why:
/// the manifest builder writes the pass fields from this record.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_passes::CampaignPasses;
/// Import the shared manifest facts and pass number.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::ManifestFacts;

/// Convert a nonnegative integer to an ordered JSON number.
fn unsigned_value(value: u64) -> JsValue {
    return match i64::try_from(value) {
        Ok(signed) => JsValue::number_from_integer(signed),
        Err(_error) => JsValue::number_from_f64(value as f64),
    };
}

/// Convert a floating count with a whole value to an integer JSON number.
fn count_value(value: f64) -> JsValue {
    if value.is_finite() && value.fract() == 0.0 && value >= 0.0 && value <= i64::MAX as f64 {
        return JsValue::number_from_integer(value as i64);
    }
    return JsValue::number_from_f64(value);
}

/// Build the ordered JSON value of one deferred obligation.
fn obligation_value(obligation: &PlantedObligation) -> JsValue {
    let mut limits: JsObject = JsObject::new();
    limits.set(
        String::from("memory"),
        JsValue::string(obligation.limits.memory.as_str()),
    );
    limits.set(
        String::from("pidsLimit"),
        unsigned_value(obligation.limits.pids_limit),
    );
    let mut controls: JsObject = JsObject::new();
    controls.set(
        String::from("sha256"),
        JsValue::string(obligation.controls.sha256.as_str()),
    );
    controls.set(
        String::from("names"),
        JsValue::strings(obligation.controls.names.as_slice()),
    );
    let mut object: JsObject = JsObject::new();
    object.set(
        String::from("image"),
        JsValue::string(obligation.image.as_str()),
    );
    object.set(
        String::from("unit"),
        JsValue::string(obligation.unit.as_str()),
    );
    object.set(
        String::from("log"),
        JsValue::string(obligation.log.as_str()),
    );
    object.set(
        String::from("invocation"),
        JsValue::string(obligation.invocation.as_str()),
    );
    object.set(String::from("limits"), JsValue::object(limits));
    object.set(String::from("controls"), JsValue::object(controls));
    object.set(
        String::from("harness"),
        JsValue::string(obligation.harness.as_str()),
    );
    return JsValue::object(object);
}

/// Build the ordered pass-one summary value of the manifest.
fn pass_one_value(preparation: &GitMutationCampaignPreparation) -> Option<JsValue> {
    let pass_one = preparation.pass_one.as_ref()?;
    let mut object: JsObject = JsObject::new();
    object.set(
        String::from("mutatedModules"),
        JsValue::strings(pass_one.scope.mutated_modules.as_slice()),
    );
    object.set(
        String::from("selectedModules"),
        unsigned_value(pass_one.scope.library_modules.len() as u64),
    );
    object.set(
        String::from("libraryModuleCount"),
        unsigned_value(pass_one.scope.library_module_count as u64),
    );
    object.set(
        String::from("testTargets"),
        JsValue::strings(pass_one.scope.test_targets.as_slice()),
    );
    object.set(
        String::from("filterset"),
        JsValue::string(pass_one.filterset.as_str()),
    );
    return Some(JsValue::object(object));
}

/// Build the ordered manifest record the shared runner writes for one pass.
///
/// What:
///  Inserts the optional proof,
///  pass,
///  obligation and pass-one summary in the captured position.
/// Why:
///  Evidence bytes keep the TypeScript insertion order.
pub fn manifest_value(
    preparation: &GitMutationCampaignPreparation,
    outstanding: Option<&PlantedObligation>,
    facts: &ManifestFacts,
) -> JsValue {
    let mut object: JsObject = JsObject::new();
    object.set(
        String::from("baseImage"),
        JsValue::string(facts.base_image.as_str()),
    );
    object.set(
        String::from("toolSha256"),
        JsValue::string(facts.tool_sha256.as_str()),
    );
    object.set(
        String::from("container"),
        JsValue::string(facts.container.as_str()),
    );
    object.set(
        String::from("command"),
        JsValue::strings(facts.command.as_slice()),
    );
    if let Some(proof) = facts.baseline_proof.as_ref() {
        object.set(
            String::from("baselineProof"),
            JsValue::string(proof.as_str()),
        );
    }
    if let Some(pass) = facts.pass {
        let number: u64 = match pass {
            CampaignPasses::One => 1,
            CampaignPasses::Two => 2,
        };
        object.set(String::from("pass"), unsigned_value(number));
    }
    if let Some(obligation) = outstanding {
        object.set(String::from(OBLIGATION_FIELD), obligation_value(obligation));
    }
    if let Some(pass_one) = pass_one_value(preparation) {
        object.set(String::from("passOne"), pass_one);
    }
    object.set(
        String::from("scopes"),
        JsValue::strings(preparation.scopes.as_slice()),
    );
    let mut limits: JsObject = JsObject::new();
    limits.set(
        String::from("memory"),
        JsValue::string(preparation.limits.memory.as_str()),
    );
    limits.set(String::from("cpus"), count_value(preparation.limits.cpus));
    limits.set(
        String::from("pids"),
        unsigned_value(preparation.limits.pids_limit),
    );
    limits.set(
        String::from("buildTimeoutSeconds"),
        unsigned_value(preparation.command_request.build_timeout_seconds),
    );
    limits.set(
        String::from("testTimeoutSeconds"),
        unsigned_value(preparation.command_request.timeout_seconds),
    );
    object.set(String::from("limits"), JsValue::object(limits));
    return JsValue::object(object);
}
