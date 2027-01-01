//! Captured-fixture controls for the seeded schedule planners and real samples.

use super::*;
use serde_json::Value;

const INTERLEAVE_SEED_SAMPLES: u32 = 20;
const INTERLEAVE_REPLAY_SEED: u32 = 4;

fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/seeded-schedule/seeded-schedule.json"
    ))
    .expect("the seeded schedule reference fixture is JSON");
}

fn field<'a>(
    object: &'a Value,
    name: &str,
) -> &'a Value {
    return object.get(name).expect("the fixture field exists");
}

fn bits_hex(value: &Value) -> u64 {
    let text: &str = field(value, "bitsHex")
        .as_str()
        .expect("a captured float carries bitsHex");
    return u64::from_str_radix(text, 16).expect("bitsHex is hexadecimal");
}

fn assert_next_matches(
    actual: f64,
    expected: &Value,
) {
    assert_eq!(actual.to_bits(), bits_hex(expected));
    let raw_value: u64 = field(expected, "rawUint32")
        .as_u64()
        .expect("rawUint32 is an unsigned integer");
    assert_eq!(
        (actual * crate::seeded_random::SEED_MODULUS) as u64,
        raw_value
    );
}

fn memory_seed(object: &Value) -> u32 {
    let value: u64 = field(object, "rootSeed")
        .as_u64()
        .expect("rootSeed is an unsigned integer");
    return u32::try_from(value).expect("rootSeed fits u32");
}

fn random_from_source(source: &Value) -> SeededRandom {
    let mut random: SeededRandom = SeededRandom::new(memory_seed(source));
    let labels: &Vec<Value> = field(source, "forkLabels")
        .as_array()
        .expect("forkLabels is an array");
    for label in labels {
        let label_text: &str = label.as_str().expect("a fork label is text");
        random = random.fork(label_text);
    }
    let effective: u64 = field(source, "effectiveSeed")
        .as_u64()
        .expect("effectiveSeed is an unsigned integer");
    assert_eq!(random.seed_u32() as u64, effective);
    return random;
}

fn check_fork_chain(source: &Value) {
    let derivations: &Vec<Value> = field(source, "forkDerivations")
        .as_array()
        .expect("forkDerivations is an array");
    let mut parent_seed: u64 = field(source, "rootSeed")
        .as_u64()
        .expect("rootSeed is an unsigned integer");
    let mut parent: SeededRandom =
        SeededRandom::new(u32::try_from(parent_seed).expect("rootSeed fits u32"));
    for derivation in derivations {
        let recorded_parent: u64 = field(derivation, "parentSeed")
            .as_u64()
            .expect("parentSeed is an unsigned integer");
        assert_eq!(recorded_parent, parent_seed);
        let label: &str = field(derivation, "label")
            .as_str()
            .expect("derivation label is text");
        let derived_seed: u32 = crate::seeded_random::derive_seed(
            u32::try_from(parent_seed).expect("parent seed fits u32"),
            label,
        );
        let recorded_derived: u64 = field(derivation, "derivedSeed")
            .as_u64()
            .expect("derivedSeed is an unsigned integer");
        assert_eq!(derived_seed as u64, recorded_derived);
        parent = parent.fork(label);
        assert_eq!(parent.seed_u32(), derived_seed);
        parent_seed = recorded_derived;
    }
    assert_eq!(
        parent_seed,
        field(source, "effectiveSeed")
            .as_u64()
            .expect("effectiveSeed is an unsigned integer")
    );
}

fn check_random_source(source: &Value) -> SeededRandom {
    check_fork_chain(source);
    return random_from_source(source);
}

fn parse_offsets(row: &Value) -> Vec<i64> {
    return field(row, "offsets")
        .as_array()
        .expect("offsets array")
        .iter()
        .map(|offset| {
            return offset.as_i64().expect("a captured offset is an integer");
        })
        .collect();
}

fn parse_steps(row: &Value) -> Vec<InterleavedStep> {
    return field(row, "steps")
        .as_array()
        .expect("steps array")
        .iter()
        .map(|step| {
            let actor_value: u64 = field(step, "actor").as_u64().expect("actor index");
            let position_value: u64 = field(step, "position").as_u64().expect("position index");
            return InterleavedStep {
                actor: usize::try_from(actor_value).expect("actor fits usize"),
                position: usize::try_from(position_value).expect("position fits usize"),
            };
        })
        .collect();
}

fn parse_lengths(row: &Value) -> Vec<f64> {
    return field(row, "lengths")
        .as_array()
        .expect("lengths array")
        .iter()
        .map(|length| {
            return length.as_f64().expect("a captured length is a JSON number");
        })
        .collect();
}

fn assert_error_message(
    error: &SeededRandomError,
    row: &Value,
) {
    let expected: &str = field(field(row, "error"), "message")
        .as_str()
        .expect("captured error message is text");
    assert_eq!(error.message(), expected);
}

#[test]
fn start_offsets_match_captured_accepted_and_rejected_rows() {
    let root: Value = fixture();
    let group: &Value = field(&root, "planStartOffsets");
    let accepted: &Vec<Value> = field(group, "accepted")
        .as_array()
        .expect("accepted offsets rows");
    for row in accepted {
        let mut random: SeededRandom = check_random_source(field(row, "randomSource"));
        let count: f64 = field(row, "count").as_f64().expect("offset count");
        let max_jitter: f64 = field(row, "maxJitterMs").as_f64().expect("max jitter");
        let offsets: Vec<i64> = plan_start_offsets(&mut random, count, max_jitter)
            .expect("captured accepted offset plan succeeds");
        assert_eq!(offsets, parse_offsets(row));
        assert_next_matches(random.next_float(), field(row, "nextAfter"));
    }
    let rejected: &Vec<Value> = field(group, "rejected")
        .as_array()
        .expect("rejected offsets rows");
    for row in rejected {
        let mut random: SeededRandom = check_random_source(field(row, "randomSource"));
        let count: f64 = field(row, "count").as_f64().expect("offset count");
        let max_jitter: f64 = field(row, "maxJitterMs").as_f64().expect("max jitter");
        let error: SeededRandomError = plan_start_offsets(&mut random, count, max_jitter)
            .expect_err("captured rejected offset plan fails");
        assert_error_message(&error, row);
        assert_next_matches(random.next_float(), field(row, "nextAfterError"));
        let mut control: SeededRandom = check_random_source(field(row, "randomSource"));
        assert_next_matches(control.next_float(), field(row, "controlNext"));
    }
}

#[test]
fn fault_offsets_match_captured_accepted_and_rejected_rows() {
    let root: Value = fixture();
    let group: &Value = field(&root, "planFaultOffset");
    let accepted: &Vec<Value> = field(group, "accepted")
        .as_array()
        .expect("accepted fault rows");
    for row in accepted {
        let mut random: SeededRandom = check_random_source(field(row, "randomSource"));
        let min_ms: f64 = field(row, "minMs").as_f64().expect("minMs");
        let max_ms: f64 = field(row, "maxMs").as_f64().expect("maxMs");
        let offset: i64 = plan_fault_offset(&mut random, min_ms, max_ms)
            .expect("captured accepted fault window succeeds");
        assert_eq!(
            offset,
            field(row, "offset")
                .as_i64()
                .expect("captured fault offset is an integer")
        );
        assert_next_matches(random.next_float(), field(row, "nextAfter"));
    }
    let rejected: &Vec<Value> = field(group, "rejected")
        .as_array()
        .expect("rejected fault rows");
    for row in rejected {
        let mut random: SeededRandom = check_random_source(field(row, "randomSource"));
        let min_ms: f64 = field(row, "minMs").as_f64().expect("minMs");
        let max_ms: f64 = field(row, "maxMs").as_f64().expect("maxMs");
        let error: SeededRandomError = plan_fault_offset(&mut random, min_ms, max_ms)
            .expect_err("captured rejected fault window fails");
        assert_error_message(&error, row);
        assert_next_matches(random.next_float(), field(row, "nextAfterError"));
        let mut control: SeededRandom = check_random_source(field(row, "randomSource"));
        assert_next_matches(control.next_float(), field(row, "controlNext"));
    }
}

#[test]
fn interleavings_match_captured_accepted_and_rejected_rows() {
    let root: Value = fixture();
    let group: &Value = field(&root, "interleaveSequences");
    let accepted: &Vec<Value> = field(group, "accepted")
        .as_array()
        .expect("accepted interleave rows");
    for row in accepted {
        let mut random: SeededRandom = check_random_source(field(row, "randomSource"));
        let lengths: Vec<f64> = parse_lengths(row);
        let steps: Vec<InterleavedStep> = interleave_sequences(&mut random, lengths.as_slice())
            .expect("captured accepted interleaving succeeds");
        assert_eq!(steps, parse_steps(row));
        assert_next_matches(random.next_float(), field(row, "nextAfter"));
    }
    let rejected: &Vec<Value> = field(group, "rejected")
        .as_array()
        .expect("rejected interleave rows");
    for row in rejected {
        let mut random: SeededRandom = check_random_source(field(row, "randomSource"));
        let lengths: Vec<f64> = parse_lengths(row);
        let error: SeededRandomError = interleave_sequences(&mut random, lengths.as_slice())
            .expect_err("captured rejected interleaving fails");
        assert_error_message(&error, row);
        assert_next_matches(random.next_float(), field(row, "nextAfterError"));
        let mut control: SeededRandom = check_random_source(field(row, "randomSource"));
        assert_next_matches(control.next_float(), field(row, "controlNext"));
    }
}

fn check_worker_count_sample(sample: &Value) {
    let inputs: &Value = field(sample, "inputs");
    let worker_range: &Value = field(inputs, "workerRange");
    let min: f64 = field(worker_range, "min").as_f64().expect("worker min");
    let max: f64 = field(worker_range, "max").as_f64().expect("worker max");
    let mut worker_random: SeededRandom = check_random_source(field(sample, "workerCountSource"));
    let drawn_count: i64 = worker_random
        .integer(min, max)
        .expect("captured worker range is valid");
    assert_eq!(
        drawn_count,
        field(inputs, "workerCount")
            .as_i64()
            .expect("captured worker count is an integer")
    );
    assert_next_matches(
        worker_random.next_float(),
        field(sample, "workloadNextAfterCount"),
    );
    let mut offsets_random: SeededRandom = check_random_source(field(sample, "offsetsSource"));
    let max_jitter: f64 = field(inputs, "maxJitterMs").as_f64().expect("maxJitterMs");
    let offsets: Vec<i64> = plan_start_offsets(&mut offsets_random, drawn_count as f64, max_jitter)
        .expect("captured real offset plan succeeds");
    assert_eq!(offsets, parse_offsets(sample));
    assert_next_matches(offsets_random.next_float(), field(sample, "nextAfter"));
}

fn check_real_sample(sample: &Value) {
    let scenario: &Value = field(sample, "scenario");
    let name: &str = field(scenario, "name").as_str().expect("scenario name");
    let git_version: &str = field(scenario, "gitVersion")
        .as_str()
        .expect("scenario git version");
    let label: String = format!("{name}@{git_version}");
    assert_eq!(
        label,
        field(scenario, "label")
            .as_str()
            .expect("scenario label text")
    );
    if sample.get("workerCountSource").is_some() {
        check_worker_count_sample(sample);
        return;
    }
    let mut random: SeededRandom = check_random_source(field(sample, "randomSource"));
    let inputs: &Value = field(sample, "inputs");
    if let Some(lengths_value) = inputs.get("lengths") {
        let lengths: Vec<f64> = lengths_value
            .as_array()
            .expect("sample lengths array")
            .iter()
            .map(|length| {
                return length.as_f64().expect("sample length number");
            })
            .collect();
        let steps: Vec<InterleavedStep> = interleave_sequences(&mut random, lengths.as_slice())
            .expect("sample interleaving succeeds");
        assert_eq!(steps, parse_steps(sample));
    } else if let Some(offset_value) = sample.get("offset") {
        let min_ms: f64 = field(inputs, "minMs").as_f64().expect("sample minMs");
        let max_ms: f64 = field(inputs, "maxMs").as_f64().expect("sample maxMs");
        let offset: i64 =
            plan_fault_offset(&mut random, min_ms, max_ms).expect("sample fault offset succeeds");
        assert_eq!(
            offset,
            offset_value.as_i64().expect("sample offset is an integer")
        );
    } else {
        let count: f64 = field(inputs, "workerCount")
            .as_f64()
            .expect("sample worker count");
        let max_jitter: f64 = field(inputs, "maxJitterMs")
            .as_f64()
            .expect("sample max jitter");
        let offsets: Vec<i64> = plan_start_offsets(&mut random, count, max_jitter)
            .expect("sample start offsets succeed");
        assert_eq!(offsets, parse_offsets(sample));
    }
    assert_next_matches(random.next_float(), field(sample, "nextAfter"));
}

#[test]
fn real_scheduling_samples_replay_from_their_fork_chains() {
    let root: Value = fixture();
    let group: &Value = field(&root, "realSchedulingSamples");
    let samples: &Vec<Value> = field(group, "samples")
        .as_array()
        .expect("real samples array");
    for sample in samples {
        check_real_sample(sample);
    }
}

#[test]
fn interleave_keeps_actor_order_and_replays_across_seeds() {
    let mut orders: Vec<String> = Vec::new();
    for seed in 0..INTERLEAVE_SEED_SAMPLES {
        let mut random: SeededRandom = SeededRandom::new(seed);
        let steps: Vec<InterleavedStep> =
            interleave_sequences(&mut random, &[2.0, 2.0]).expect("two two-step actors interleave");
        for actor in 0..2_usize {
            let positions: Vec<usize> = steps
                .iter()
                .filter(|step| {
                    return step.actor == actor;
                })
                .map(|step| {
                    return step.position;
                })
                .collect();
            assert_eq!(positions, vec![0, 1]);
        }
        orders.push(format!("{steps:?}"));
    }
    let unique: std::collections::BTreeSet<&String> = orders.iter().collect();
    assert!(
        unique.len() > 1,
        "different seeds reach different interleavings"
    );
    let mut replay_random: SeededRandom = SeededRandom::new(INTERLEAVE_REPLAY_SEED);
    let replay: Vec<InterleavedStep> = interleave_sequences(&mut replay_random, &[2.0, 2.0])
        .expect("replay interleaving succeeds");
    assert_eq!(
        format!("{replay:?}"),
        orders[INTERLEAVE_REPLAY_SEED as usize]
    );
}

#[test]
fn empty_sequences_and_single_draw_plans_keep_captured_state() {
    let mut empty_random: SeededRandom = SeededRandom::new(1);
    let empty_steps: Vec<InterleavedStep> =
        interleave_sequences(&mut empty_random, &[]).expect("no actors yields no steps");
    assert!(empty_steps.is_empty());
    let control_bits: u64 = SeededRandom::new(1).next_float().to_bits();
    assert_eq!(empty_random.next_float().to_bits(), control_bits);
    let mut offsets_random: SeededRandom = SeededRandom::new(1);
    let offsets: Vec<i64> = plan_start_offsets(&mut offsets_random, 0.0, -1.0)
        .expect("zero count never checks the invalid max");
    assert!(offsets.is_empty());
    assert_eq!(offsets_random.next_float().to_bits(), control_bits);
}
