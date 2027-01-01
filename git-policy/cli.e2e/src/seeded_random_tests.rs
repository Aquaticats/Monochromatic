//! Captured-fixture controls for the seeded random generator and its helpers.

use super::*;
use crate::seeded_random_javascript_text::JavaScriptText;
use crate::seeded_random_number_text::javascript_number_to_string;
use serde_json::Value;
use std::cell::Cell;

fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/seeded-schedule/seeded-random-generator.json"
    ))
    .expect("the seeded generator reference fixture is JSON");
}

fn fixture_text(value: &Value) -> JavaScriptText {
    if let Some(text) = value.as_str() {
        return JavaScriptText::from(text);
    }
    let units_value = value
        .get("utf16CodeUnits")
        .and_then(Value::as_array)
        .expect("unpaired fixture text has its UTF-16 code units");
    let units: Vec<u16> = units_value
        .iter()
        .map(|unit| {
            let number: u64 = unit
                .as_u64()
                .expect("a UTF-16 unit is an unsigned JSON integer");
            return u16::try_from(number).expect("a UTF-16 unit fits u16");
        })
        .collect();
    return JavaScriptText::from_code_units(units);
}

fn field<'a>(
    object: &'a Value,
    name: &str,
) -> &'a Value {
    return object.get(name).expect("the fixture field exists");
}

fn number(object: &Value) -> f64 {
    return field(object, "value")
        .as_f64()
        .expect("a captured number is finite JSON");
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
    assert_eq!((actual * SEED_MODULUS) as u64, raw_value);
}

fn assert_error_matches(
    error: &SeededRandomError,
    expected: &Value,
) {
    assert_eq!(error.name(), "SeededRandomError");
    assert_eq!(
        error.message(),
        field(expected, "message")
            .as_str()
            .expect("captured error message is text")
    );
    assert_eq!(format!("{error}"), error.message());
    let _as_standard_error: &dyn std::error::Error = error;
}

fn fixture_seed(row: &Value) -> f64 {
    let input: f64 = field(row, "input")
        .as_f64()
        .expect("a captured seed input is a JSON number");
    let is_negative_zero: bool = row
        .get("inputIsNegativeZero")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if is_negative_zero {
        return -0.0;
    }
    return input;
}

fn sample_text_units(row: &Value) -> JavaScriptText {
    let label: JavaScriptText = fixture_text(field(row, "label"));
    let seed_text: String = field(row, "seed")
        .as_u64()
        .map(|seed| {
            return javascript_number_to_string(seed as f64);
        })
        .expect("a captured derivation seed is an unsigned integer");
    let mut units: Vec<u16> = Vec::new();
    units.extend(seed_text.encode_utf16());
    units.push(u16::from(b':'));
    units.extend_from_slice(label.code_units());
    return JavaScriptText::from_code_units(units);
}

fn bytes_hex(bytes: &[u8]) -> String {
    let mut output: String = String::new();
    for byte in bytes {
        output.push_str(format!("{byte:02x}").as_str());
    }
    return output;
}

#[test]
fn constants_and_error_class_match_captured_values() {
    let root: Value = fixture();
    let constants: &Value = field(&root, "constants");
    let modulus: &Value = field(constants, "SEED_MODULUS");
    assert_eq!(SEED_MODULUS, number(modulus));
    assert_eq!(
        format!("{:x}", SEED_MODULUS as u64),
        field(modulus, "hex").as_str().expect("modulus hex")
    );
    let algorithm: &Value = field(constants, "algorithm");
    assert_eq!(
        FNV_OFFSET as u64,
        field(field(algorithm, "fnvOffset"), "value")
            .as_u64()
            .expect("offset")
    );
    assert_eq!(
        FNV_PRIME as u64,
        field(field(algorithm, "fnvPrime"), "value")
            .as_u64()
            .expect("prime")
    );
    assert_eq!(
        MULBERRY_INCREMENT as u64,
        field(field(algorithm, "mulberryIncrement"), "value")
            .as_u64()
            .expect("increment")
    );
    assert_eq!(
        SHIFT_A as u64,
        field(algorithm, "mulberryShiftA")
            .as_u64()
            .expect("shift A")
    );
    assert_eq!(
        SHIFT_B as u64,
        field(algorithm, "mulberryShiftB")
            .as_u64()
            .expect("shift B")
    );
    assert_eq!(
        SHIFT_C as u64,
        field(algorithm, "mulberryShiftC")
            .as_u64()
            .expect("shift C")
    );
    assert_eq!(
        MIX_MULTIPLIER as u64,
        field(algorithm, "mulberryMixMultiplier")
            .as_u64()
            .expect("mix multiplier")
    );
    let error_class: &Value = field(&root, "errorClass");
    let constructor_case: &Value = field(error_class, "constructorCase");
    let error: SeededRandomError = SeededRandomError::new(
        field(constructor_case, "inputMessage")
            .as_str()
            .expect("constructor input message"),
    );
    assert_eq!(
        error.name(),
        field(constructor_case, "name").as_str().expect("name")
    );
    assert_eq!(
        error.message(),
        field(constructor_case, "message")
            .as_str()
            .expect("message")
    );
}

#[test]
fn valid_seeds_and_draw_sequences_match_captured_bits() {
    let root: Value = fixture();
    let valid: &Vec<Value> = field(&root, "createSeededRandom")
        .get("validSeeds")
        .and_then(Value::as_array)
        .expect("validSeeds rows");
    for row in valid {
        let seed: f64 = fixture_seed(row);
        let random: SeededRandom =
            create_seeded_random(seed).expect("captured valid seed is accepted");
        let seed_property: f64 = field(row, "seedProperty")
            .as_f64()
            .expect("seed property is a number");
        assert_eq!(random.seed(), seed_property);
        assert_eq!(random.seed_u32(), seed_property as u32);
        let negative_property: bool = row
            .get("seedPropertyIsNegativeZero")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        if negative_property {
            assert!(random.seed().is_sign_negative());
            assert_eq!(random.seed().to_bits(), (-0.0_f64).to_bits());
        }
        let mut drawing: SeededRandom = random.clone();
        assert_next_matches(drawing.next_float(), field(row, "firstNext"));
    }
    let sequences: &Vec<Value> = field(&root, "createSeededRandom")
        .get("nextSequences")
        .and_then(Value::as_array)
        .expect("nextSequences rows");
    for row in sequences {
        let seed: u32 = u32::try_from(
            field(row, "seed")
                .as_u64()
                .expect("sequence seed is unsigned"),
        )
        .expect("sequence seed fits u32");
        let mut random: SeededRandom = SeededRandom::new(seed);
        let draws: &Vec<Value> = field(row, "draws").as_array().expect("draws array");
        for expected in draws {
            assert_next_matches(random.next_float(), expected);
        }
    }
}

#[test]
fn invalid_seeds_match_captured_error_messages() {
    let root: Value = fixture();
    let invalid: &Vec<Value> = field(&root, "createSeededRandom")
        .get("invalidSeeds")
        .and_then(Value::as_array)
        .expect("invalidSeeds rows");
    for row in invalid {
        let input: f64 = field(row, "input")
            .as_f64()
            .expect("invalid seed input is a number");
        let error: SeededRandomError =
            create_seeded_random(input).expect_err("captured invalid seed is refused");
        assert_error_matches(&error, field(row, "error"));
    }
    for (input, expected) in [
        (f64::NAN, "seed must be an unsigned 32-bit integer, got NaN"),
        (
            f64::INFINITY,
            "seed must be an unsigned 32-bit integer, got Infinity",
        ),
        (
            f64::NEG_INFINITY,
            "seed must be an unsigned 32-bit integer, got -Infinity",
        ),
    ] {
        let error: SeededRandomError =
            create_seeded_random(input).expect_err("non-finite seed is refused");
        assert_eq!(error.message(), expected);
    }
}

#[test]
fn negative_zero_is_accepted_and_replays_seed_zero() {
    let root: Value = fixture();
    let valid: &Vec<Value> = field(&root, "createSeededRandom")
        .get("validSeeds")
        .and_then(Value::as_array)
        .expect("validSeeds rows");
    let negative_row: &Value = valid
        .iter()
        .find(|row| {
            return row
                .get("inputIsNegativeZero")
                .and_then(Value::as_bool)
                .unwrap_or(false);
        })
        .expect("a negative zero capture row exists");
    let mut negative: SeededRandom = create_seeded_random(-0.0).expect("-0 is accepted");
    assert!(negative.seed().is_sign_negative());
    assert_eq!(negative.seed().to_bits(), (-0.0_f64).to_bits());
    assert_eq!(negative.seed_u32(), 0);
    assert_next_matches(negative.next_float(), field(negative_row, "firstNext"));
    let negative_child: SeededRandom = create_seeded_random(-0.0).expect("-0 parent").fork("x");
    let zero_child: SeededRandom = SeededRandom::new(0).fork("x");
    assert_eq!(negative_child.seed_u32(), zero_child.seed_u32());
    assert_eq!(
        negative_child.clone().next_float().to_bits(),
        zero_child.clone().next_float().to_bits()
    );
    assert_eq!(derive_seed_from_number(-0.0, "x"), derive_seed(0, "x"));
    let text: String = javascript_number_to_string(-0.0);
    assert_eq!(text, "0");
    let parse_error: SeededRandomError = parse_seed("-0", || {
        return 0.0;
    })
    .expect_err("text -0 is not decimal digits");
    assert_eq!(
        parse_error.message(),
        "seed must be a decimal unsigned 32-bit integer, got -0"
    );
}

#[test]
fn integer_ranges_match_captured_draws_and_rejections() {
    let root: Value = fixture();
    let integer_group: &Value = field(field(&root, "createSeededRandom"), "integer");
    let accepted: &Vec<Value> = field(integer_group, "accepted")
        .as_array()
        .expect("accepted integer rows");
    for row in accepted {
        let seed: f64 = field(row, "seed").as_f64().expect("integer seed");
        let mut random: SeededRandom = create_seeded_random(seed).expect("valid integer row seed");
        let range: &Value = field(row, "range");
        let min: f64 = field(range, "min").as_f64().expect("range min");
        let max: f64 = field(range, "max").as_f64().expect("range max");
        for expected in field(row, "draws").as_array().expect("integer draws") {
            let drawn: i64 = random.integer(min, max).expect("captured range is valid");
            assert_eq!(
                drawn,
                expected.as_i64().expect("captured integer is an i64")
            );
        }
        assert_next_matches(random.next_float(), field(row, "nextAfter"));
    }
    let rejected: &Vec<Value> = field(integer_group, "rejected")
        .as_array()
        .expect("rejected integer rows");
    for row in rejected {
        let seed: f64 = field(row, "seed").as_f64().expect("integer rejection seed");
        let mut random: SeededRandom =
            create_seeded_random(seed).expect("valid rejection row seed");
        let range: &Value = field(row, "range");
        let min: f64 = field(range, "min").as_f64().expect("range min");
        let max: f64 = field(range, "max").as_f64().expect("range max");
        let error: SeededRandomError = random
            .integer(min, max)
            .expect_err("captured invalid range is refused");
        assert_error_matches(&error, field(row, "error"));
        assert_next_matches(random.next_float(), field(row, "nextAfterError"));
        let mut control: SeededRandom = create_seeded_random(seed).expect("control seed");
        assert_next_matches(control.next_float(), field(row, "controlNext"));
    }
}

#[test]
fn pick_matches_captured_choices_and_rejections() {
    let root: Value = fixture();
    let pick_group: &Value = field(field(&root, "createSeededRandom"), "pick");
    let accepted: &Vec<Value> = field(pick_group, "accepted")
        .as_array()
        .expect("pick accepted rows");
    for row in accepted {
        let seed: f64 = field(row, "seed").as_f64().expect("pick seed");
        let items: Vec<Value> = field(row, "items").as_array().expect("pick items").clone();
        let mut random: SeededRandom = create_seeded_random(seed).expect("valid pick seed");
        let chosen: &Value = random
            .pick(items.as_slice())
            .expect("captured pick succeeds");
        assert_eq!(*chosen, *field(row, "selected"));
        let selected_index: usize = usize::try_from(
            field(row, "selectedIndex")
                .as_u64()
                .expect("selected index is unsigned"),
        )
        .expect("selected index fits usize");
        assert_eq!(*chosen, items[selected_index]);
        assert_next_matches(random.next_float(), field(row, "nextAfter"));
        let optional_items: Vec<Option<Value>> = items
            .iter()
            .map(|item| {
                return Some(item.clone());
            })
            .collect();
        let mut optional_random: SeededRandom =
            create_seeded_random(seed).expect("valid optional pick seed");
        let optional_chosen: &Value = optional_random
            .pick_optional(optional_items.as_slice())
            .expect("a present slot picks successfully");
        assert_eq!(*optional_chosen, *chosen);
        assert_next_matches(optional_random.next_float(), field(row, "nextAfter"));
    }
    let rejected: &Vec<Value> = field(pick_group, "rejected")
        .as_array()
        .expect("pick rejected rows");
    for row in rejected {
        let seed: f64 = field(row, "seed").as_f64().expect("pick rejection seed");
        let items_are_undefined: bool = row
            .get("itemsAreUndefined")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let mut random: SeededRandom =
            create_seeded_random(seed).expect("valid rejection pick seed");
        let error: SeededRandomError = if items_are_undefined {
            let undefined_items: Vec<Option<Value>> = vec![None];
            random
                .pick_optional(undefined_items.as_slice())
                .expect_err("undefined element draws then fails")
        } else {
            let empty_items: Vec<Value> = Vec::new();
            random
                .pick(empty_items.as_slice())
                .expect_err("empty pick fails before drawing")
        };
        assert_error_matches(&error, field(row, "error"));
        assert_next_matches(random.next_float(), field(row, "nextAfterError"));
        let mut control: SeededRandom = create_seeded_random(seed).expect("control seed");
        assert_next_matches(control.next_float(), field(row, "controlNext"));
    }
}

#[test]
fn shuffle_matches_captured_orders_without_changing_input() {
    let root: Value = fixture();
    let rows: &Vec<Value> = field(field(&root, "createSeededRandom"), "shuffle")
        .as_array()
        .expect("shuffle rows");
    for row in rows {
        let seed: f64 = field(row, "seed").as_f64().expect("shuffle seed");
        let input: Vec<Value> = field(row, "input")
            .as_array()
            .expect("shuffle input")
            .clone();
        let input_before: Vec<Value> = input.clone();
        let mut random: SeededRandom = create_seeded_random(seed).expect("valid shuffle seed");
        let shuffled: Vec<Value> = random.shuffle(input.as_slice());
        assert_eq!(
            shuffled,
            *field(row, "output").as_array().expect("shuffle output")
        );
        assert_eq!(input, input_before);
        assert_eq!(
            input,
            *field(row, "inputAfter")
                .as_array()
                .expect("shuffle inputAfter")
        );
        assert_next_matches(random.next_float(), field(row, "nextAfter"));
    }
}

#[test]
fn forks_match_captured_chains_and_parent_state_is_independent() {
    let root: Value = fixture();
    let fork_group: &Value = field(field(&root, "createSeededRandom"), "fork");
    let labelled: &Vec<Value> = field(fork_group, "labelled")
        .as_array()
        .expect("fork labelled rows");
    for row in labelled {
        let parent_seed: u32 = u32::try_from(
            field(row, "parentSeed")
                .as_u64()
                .expect("parent seed is unsigned"),
        )
        .expect("parent seed fits u32");
        let parent: SeededRandom = SeededRandom::new(parent_seed);
        let label_text: &str = field(row, "label").as_str().expect("fork label text");
        let child: SeededRandom = parent.fork(label_text);
        assert_eq!(
            child.seed_u32() as u64,
            field(row, "childSeedProperty")
                .as_u64()
                .expect("child seed property")
        );
        let mut drawing: SeededRandom = child;
        for expected in field(row, "childNext").as_array().expect("childNext draws") {
            assert_next_matches(drawing.next_float(), expected);
        }
    }
    let independence: &Value = field(fork_group, "parentStateIndependence");
    let parent_seed: u32 = u32::try_from(
        field(independence, "parentSeed")
            .as_u64()
            .expect("independence parent seed"),
    )
    .expect("parent seed fits u32");
    let mut parent: SeededRandom = SeededRandom::new(parent_seed);
    assert_next_matches(
        parent.next_float(),
        field(independence, "firstNextBeforeFork"),
    );
    let child: SeededRandom = parent.fork(
        field(independence, "label")
            .as_str()
            .expect("independence label"),
    );
    assert_eq!(
        child.seed_u32() as u64,
        field(independence, "derivedSeed")
            .as_u64()
            .expect("derived seed")
    );
    let mut child_drawing: SeededRandom = child;
    assert_next_matches(
        child_drawing.next_float(),
        field(independence, "childFirstNext"),
    );
    assert_next_matches(
        parent.next_float(),
        field(independence, "parentNextAfterFork"),
    );
    let mut control: SeededRandom = SeededRandom::new(parent_seed);
    assert_next_matches(
        control.next_float(),
        field(independence, "controlFirstNext"),
    );
    assert_next_matches(
        control.next_float(),
        field(independence, "controlSecondNext"),
    );
    let nested: &Value = field(fork_group, "nested");
    let root_seed: u32 = u32::try_from(
        field(nested, "rootSeed")
            .as_u64()
            .expect("nested root seed"),
    )
    .expect("nested root seed fits u32");
    let root_random: SeededRandom = SeededRandom::new(root_seed);
    let first: SeededRandom =
        root_random.fork(field(nested, "firstLabel").as_str().expect("first label"));
    assert_eq!(
        first.seed_u32() as u64,
        field(nested, "firstDerivedSeed")
            .as_u64()
            .expect("first derived seed")
    );
    let second: SeededRandom =
        first.fork(field(nested, "secondLabel").as_str().expect("second label"));
    assert_eq!(
        second.seed_u32() as u64,
        field(nested, "secondDerivedSeed")
            .as_u64()
            .expect("second derived seed")
    );
    let mut nested_drawing: SeededRandom = second;
    for expected in field(nested, "nestedNext")
        .as_array()
        .expect("nestedNext draws")
    {
        assert_next_matches(nested_drawing.next_float(), expected);
    }
    let control_seed: u32 = u32::try_from(
        field(nested, "secondDerivedSeed")
            .as_u64()
            .expect("control seed"),
    )
    .expect("control seed fits u32");
    let mut nested_control: SeededRandom = SeededRandom::new(control_seed);
    for expected in field(nested, "controlNext")
        .as_array()
        .expect("nested control draws")
    {
        assert_next_matches(nested_control.next_float(), expected);
    }
}

#[test]
fn derive_seed_matches_captured_ascii_and_unicode_text() {
    let root: Value = fixture();
    let derive_group: &Value = field(&root, "deriveSeed");
    let ascii_rows: &Vec<Value> = field(derive_group, "ascii")
        .as_array()
        .expect("ascii derivation rows");
    for row in ascii_rows {
        let seed: u32 = u32::try_from(field(row, "seed").as_u64().expect("ascii seed"))
            .expect("ascii seed fits u32");
        let label: &str = field(row, "label").as_str().expect("ascii label");
        let derived: u32 = derive_seed(seed, label);
        assert_eq!(
            derived as u64,
            field(row, "derivedSeed")
                .as_u64()
                .expect("ascii derived seed")
        );
        assert_eq!(derive_seed_from_number(f64::from(seed), label), derived);
    }
    let unicode_rows: &Vec<Value> = field(derive_group, "unicode")
        .as_array()
        .expect("unicode derivation rows");
    for row in unicode_rows {
        let seed: u32 = u32::try_from(field(row, "seed").as_u64().expect("unicode seed"))
            .expect("unicode seed fits u32");
        let label_value: &Value = field(row, "label");
        let label: JavaScriptText = fixture_text(label_value);
        let expected_label_units: Vec<u16> = field(row, "labelUtf16CodeUnits")
            .as_array()
            .expect("label UTF-16 units")
            .iter()
            .map(|unit| {
                let value: u64 = field(unit, "value").as_u64().expect("label unit value");
                return u16::try_from(value).expect("label unit fits u16");
            })
            .collect();
        assert_eq!(label.code_units(), expected_label_units.as_slice());
        let lossy: String = label.to_lossy_string();
        assert_eq!(
            bytes_hex(lossy.as_bytes()),
            field(row, "labelUtf8BytesHex")
                .as_str()
                .expect("label UTF-8 bytes")
        );
        let text: JavaScriptText = sample_text_units(row);
        let expected_text_units: Vec<u16> = field(row, "textUtf16CodeUnits")
            .as_array()
            .expect("text UTF-16 units")
            .iter()
            .map(|unit| {
                let value: u64 = field(unit, "value").as_u64().expect("text unit value");
                return u16::try_from(value).expect("text unit fits u16");
            })
            .collect();
        assert_eq!(text.code_units(), expected_text_units.as_slice());
        for hashed in field(row, "hashedUnits").as_array().expect("hashed units") {
            let index: usize = usize::try_from(field(hashed, "index").as_u64().expect("index"))
                .expect("index fits usize");
            let expected_code_point: u32 = u32::try_from(
                field(hashed, "codePointAt")
                    .as_u64()
                    .expect("codePointAt value"),
            )
            .expect("code point fits u32");
            let actual_code_point: u32 = text
                .code_point_at(index)
                .expect("a captured index is inside the text");
            assert_eq!(actual_code_point, expected_code_point);
            assert_eq!(
                actual_code_point & 0xff,
                u32::try_from(field(hashed, "lowByte").as_u64().expect("low byte"))
                    .expect("low byte fits u32")
            );
        }
        let derived_from_text: u32 = derive_seed_from_number(f64::from(seed), label.clone());
        assert_eq!(
            derived_from_text as u64,
            field(row, "derivedSeed")
                .as_u64()
                .expect("unicode derived seed")
        );
        let derived_from_u32: u32 = derive_seed(seed, label);
        assert_eq!(derived_from_u32, derived_from_text);
    }
}

#[test]
fn parse_seed_matches_captured_acceptance_fresh_and_rejections() {
    let root: Value = fixture();
    let parse_group: &Value = field(&root, "parseSeed");
    let accepted: &Vec<Value> = field(parse_group, "accepted")
        .as_array()
        .expect("parse accepted rows");
    for row in accepted {
        let input: &Value = field(row, "input");
        let text: &str = field(input, "text").as_str().expect("parse text");
        let fresh_value: f64 = field(input, "freshValue").as_f64().expect("fresh value");
        let calls: Cell<u32> = Cell::new(0);
        let parsed: ParsedSeed = parse_seed(text, || {
            calls.set(calls.get() + 1);
            return fresh_value;
        })
        .expect("captured accepted seed text succeeds");
        let output: &Value = field(row, "output");
        assert_eq!(
            parsed.seed,
            field(output, "seed").as_f64().expect("parsed seed value")
        );
        assert_eq!(
            parsed.generated,
            field(output, "generated")
                .as_bool()
                .expect("generated flag")
        );
        assert_eq!(
            calls.get() as u64,
            field(row, "freshCalls").as_u64().expect("fresh calls")
        );
    }
    let fresh_rows: &Vec<Value> = field(parse_group, "freshUnvalidated")
        .as_array()
        .expect("freshUnvalidated rows");
    for row in fresh_rows {
        let input: &Value = field(row, "input");
        let text: &str = field(input, "text").as_str().expect("fresh text");
        let fresh_value: f64 = field(input, "freshValue").as_f64().expect("fresh value");
        let calls: Cell<u32> = Cell::new(0);
        let parsed: ParsedSeed = parse_seed(text, || {
            calls.set(calls.get() + 1);
            return fresh_value;
        })
        .expect("fresh callback value passes through");
        let output: &Value = field(row, "output");
        assert_eq!(
            parsed.seed,
            field(output, "seed").as_f64().expect("fresh seed value")
        );
        assert!(parsed.generated);
        assert_eq!(
            calls.get() as u64,
            field(row, "freshCalls").as_u64().expect("fresh calls")
        );
    }
    let rejected: &Vec<Value> = field(parse_group, "rejected")
        .as_array()
        .expect("parse rejected rows");
    for row in rejected {
        let input: &Value = field(row, "input");
        let text: &str = field(input, "text").as_str().expect("rejected parse text");
        let fresh_value: f64 = field(input, "freshValue")
            .as_f64()
            .expect("rejected fresh value");
        let calls: Cell<u32> = Cell::new(0);
        let error: SeededRandomError = parse_seed(text, || {
            calls.set(calls.get() + 1);
            return fresh_value;
        })
        .expect_err("captured rejected text fails");
        assert_error_matches(&error, field(row, "error"));
        assert_eq!(
            calls.get() as u64,
            field(row, "freshCalls").as_u64().expect("fresh calls")
        );
    }
}

#[test]
fn javascript_number_spelling_matches_node_for_thresholds() {
    // Every expected spelling below was read from `node -e 'console.log(String(value))'`
    // on this machine, including the exponent thresholds and both infinity words.
    assert_eq!(javascript_number_to_string(0.0), "0");
    assert_eq!(javascript_number_to_string(-0.0), "0");
    assert_eq!(javascript_number_to_string(1.5), "1.5");
    assert_eq!(javascript_number_to_string(-1.0), "-1");
    assert_eq!(
        javascript_number_to_string(9007199254740992.0),
        "9007199254740992"
    );
    assert_eq!(javascript_number_to_string(1e20), "100000000000000000000");
    assert_eq!(javascript_number_to_string(1e21), "1e+21");
    assert_eq!(javascript_number_to_string(1.23e21), "1.23e+21");
    assert_eq!(javascript_number_to_string(1e-6), "0.000001");
    assert_eq!(javascript_number_to_string(1e-7), "1e-7");
    assert_eq!(javascript_number_to_string(1.23e-7), "1.23e-7");
    assert_eq!(javascript_number_to_string(4294967296.0), "4294967296");
    assert_eq!(javascript_number_to_string(f64::NAN), "NaN");
    assert_eq!(javascript_number_to_string(f64::INFINITY), "Infinity");
    assert_eq!(javascript_number_to_string(f64::NEG_INFINITY), "-Infinity");
}

#[test]
fn integer_accepts_rust_integer_bounds_and_refuses_non_finite() {
    let mut random: SeededRandom = SeededRandom::new(3);
    let drawn: i64 = random
        .integer_i64(2, 4)
        .expect("small integer bounds are valid");
    assert!((2..=4).contains(&drawn));
    let nan_error: SeededRandomError = random
        .integer(f64::NAN, 1.0)
        .expect_err("NaN min is refused");
    assert_eq!(nan_error.message(), "invalid integer range NaN..1");
    let infinity_error: SeededRandomError = random
        .integer(0.0, f64::INFINITY)
        .expect_err("infinite max is refused");
    assert_eq!(
        infinity_error.message(),
        "invalid integer range 0..Infinity"
    );
}
