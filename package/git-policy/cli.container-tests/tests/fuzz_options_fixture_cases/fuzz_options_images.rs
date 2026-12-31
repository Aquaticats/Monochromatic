//! What:
//!  Replays `fixtures/fuzz-plan-inputs/images.json` against image selection and container bound rendering.
//! Why:
//!  The tag fallback,
//!  empty tag preservation and argument order with and without disk weight must match TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.deepEqual(imagesForTag(case.input.environmentValue), case.outcome);
//! ```

/// What:
///  `fuzz_options_images` holds the image and container bound functions under replay.
/// Why:
///  Each fixture case checks the typed outputs of these functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { build_container_limits, build_limits, images_for_tag, limits, MAX_INPUT_BYTES, BUILD_MEMORY } from './fuzz-images.ts';
/// ```
use git_policy_cli_container_tests::fuzz_options_images::{
    BUILD_MEMORY,
    ContainerLimits,
    MAX_INPUT_BYTES,
    build_container_limits,
    build_limits,
    default_container_limits,
    fuzz_plan_images,
    images_for_tag,
    limits,
};
/// What:
///  `SharedContainerLimits` is the one container limit record the mutation engine defines.
/// Why:
///  The test proves the fuzz module names that record and not a second copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ContainerLimits as SharedContainerLimits } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::ContainerLimits as SharedContainerLimits;
/// What:
///  `Value` is the parsed JSON fixture document.
/// Why:
///  Captured cases and constants are read through the shared fixture helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Value = unknown;
/// ```
use serde_json::Value;

/// What:
///  Bring the shared fixture helpers into this test module.
/// Why:
///  `fuzz_options_fixture_support` reads fixture fields and builds JSON values for every replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { array, field, integer, load_fixture, string, strings } from './support';
/// ```
use crate::fuzz_options_support::{
    array,
    field,
    integer,
    load_fixture,
    string,
    strings,
};

/// What:
///  The committed images fixture document.
/// Why:
///  It holds image tag cases and the captured argument lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(readFileSync('fixtures/fuzz-plan-inputs/images.json'));
/// ```
const IMAGES_FIXTURE: &str = include_str!("../../fixtures/fuzz-plan-inputs/images.json");

/// What:
///  `option_value` converts a JSON null tag to `None` and a string tag to `Some`.
/// Why:
///  The fixture distinguishes an unset variable from an empty variable value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionValue(value: Value): string | null {
///   return value === null ? null : String(value);
/// }
/// ```
fn option_value(value: &Value) -> Option<String> {
    if value.is_null() {
        return None;
    }
    return Some(String::from(string(value)));
}

/// What:
///  `container_limits_record` builds the captured limit shape from a limit record.
/// Why:
///  The fixture records memory,
///  CPUs and process cap together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function limitsRecord(limits: ContainerLimits): Value {
///   return { memory: limits.memory, cpus: limits.cpus, pidsLimit: limits.pidsLimit };
/// }
/// ```
fn container_limits_value(limits_record: &ContainerLimits) -> Value {
    // What: `fields` maps the typed limit record to its captured JSON names.
    // Why:  The comparison checks exact memory text,
    //  CPU count and process cap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = { memory: limits.memory, cpus: limits.cpus, pidsLimit: limits.pidsLimit };
    // ```
    let mut fields = serde_json::Map::new();
    fields.insert(
        String::from("memory"),
        Value::from(limits_record.memory.clone()),
    );
    // What: `cpus` is a JSON number that the captured fixture writes as an integer when its value is whole.
    // Why:  The shared limit record stores CPUs as `f64`, while JavaScript `JSON.stringify` prints `4`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fields.cpus = limits.cpus;
    // ```
    let cpus: Value = if limits_record.cpus.fract() == 0.0
        && limits_record.cpus >= 0.0
        && limits_record.cpus <= (u64::MAX as f64)
    {
        Value::from(limits_record.cpus as u64)
    } else {
        Value::from(limits_record.cpus)
    };
    fields.insert(String::from("cpus"), cpus);
    fields.insert(
        String::from("pidsLimit"),
        Value::from(limits_record.pids_limit),
    );
    return Value::Object(fields);
}

/// What:
///  `image_tag_cases_match_captured_names` checks every environment value's build and run image.
/// Why:
///  The `??` fallback keeps an empty tag and uses `development` only when unset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.imageTagCases) assert.deepEqual(imagesForTag(testCase.input.environmentValue), testCase.outcome);
/// ```
#[test]
fn image_tag_cases_match_captured_names() {
    let fixture: Value = load_fixture(IMAGES_FIXTURE);
    let cases: &[Value] = array(field(&fixture, "imageTagCases"));
    assert!(!cases.is_empty(), "fixture holds image tag cases");
    for case in cases {
        // What: `case_id` names the image tag case in a failure message.
        // Why:  Each tag spelling differs only in its captured output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const caseId = testCase.id;
        // ```
        let case_id: &str = string(field(case, "id"));
        // What: `environment_value` is the captured variable value or absence.
        // Why:  Absence and an empty text produce different image names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environmentValue = testCase.input.environmentValue;
        // ```
        let environment_value: Option<String> =
            option_value(field(field(case, "input"), "environmentValue"));
        // What: `images` is the selected pair of image names.
        // Why:  Both tags come from the same environment value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const images = imagesForTag(environmentValue ?? undefined);
        // ```
        let images = images_for_tag(environment_value.as_deref());
        let expected: &Value = field(case, "outcome");
        assert_eq!(
            images.build_image,
            string(field(expected, "buildImage")),
            "{case_id}"
        );
        assert_eq!(
            images.run_image,
            string(field(expected, "runImage")),
            "{case_id}"
        );
    }
}

/// What:
///  `constants_and_limits_match_captured_values` checks the fixed sizes and both disk-weight arms.
/// Why:
///  The fixture records max input bytes,
///  build memory,
///  build limits and the argument lists with and without disk weight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(maxInputBytes, fixture.constants.maxInputBytes);
/// assert.deepEqual(limits, fixture.constants.limitsOff);
/// assert.deepEqual(limits, fixture.limitsWithObservedWeights);
/// ```
#[test]
fn constants_and_limits_match_captured_values() {
    let fixture: Value = load_fixture(IMAGES_FIXTURE);
    let constants: &Value = field(&fixture, "constants");
    assert_eq!(
        u64::from(MAX_INPUT_BYTES),
        integer(field(constants, "maxInputBytes"))
    );
    assert_eq!(BUILD_MEMORY, string(field(constants, "buildMemory")));
    assert_eq!(
        container_limits_value(&build_container_limits()),
        *field(constants, "buildContainerLimits")
    );
    let no_weight: Vec<String> = Vec::<String>::new();
    assert_eq!(limits(&no_weight), strings(field(constants, "limitsOff")));
    assert_eq!(
        build_limits(&no_weight),
        strings(field(constants, "buildLimitsOff"))
    );
    // What: `observed_weights` is the disk-weight option pair this host captured.
    // Why:  The fixture records both observed weights as a host-conditioned input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observedWeights = fixture.observedDiskWeightArguments;
    // ```
    let observed_weights: Vec<String> = strings(field(&fixture, "observedDiskWeightArguments"));
    assert_eq!(
        limits(&observed_weights),
        strings(field(&fixture, "limitsWithObservedWeights"))
    );
    assert_eq!(
        build_limits(&observed_weights),
        strings(field(&fixture, "buildLimitsWithObservedWeights"))
    );
    assert_eq!(
        default_container_limits(),
        ContainerLimits {
            memory: String::from("2g"),
            cpus: 2.0,
            pids_limit: 512,
        }
    );
    let plan = fuzz_plan_images(Some("custom-tag"), &observed_weights);
    assert_eq!(plan.images, images_for_tag(Some("custom-tag")));
    assert_eq!(plan.limits, limits(&observed_weights));
    assert_eq!(plan.build_limits, build_limits(&observed_weights));
    assert_eq!(u64::from(plan.max_input_bytes), u64::from(MAX_INPUT_BYTES));
    assert_eq!(plan.build_memory, BUILD_MEMORY);
}

/// What:
///  `fuzz_limits_are_the_shared_container_limits` checks that the fuzz limit record is the
///  mutation engine's container limit record rather than another type with the same fields.
/// Why:
///  One definition of the limits a container of the Rust test programs gets cannot drift from a copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(TypeId.of(ContainerLimits)).toBe(TypeId.of(SharedContainerLimits));
/// ```
#[test]
fn fuzz_limits_are_the_shared_container_limits() {
    // What: `TypeId::of` reads the unique runtime identity of each named type.
    // Why:  Equal identities prove the fuzz module uses the shared record type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ContainerLimits).toBe(SharedContainerLimits);
    // ```
    assert_eq!(
        std::any::TypeId::of::<ContainerLimits>(),
        std::any::TypeId::of::<SharedContainerLimits>()
    );
}
