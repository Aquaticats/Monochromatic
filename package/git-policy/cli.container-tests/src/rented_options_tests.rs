//! What:
//!  Unit checks for branches of the rented gate port that the recorded corpus does not spell out.
//! Why:
//!  JavaScript whitespace,
//!  number spelling,
//!  negative-zero rounding and empty optional fields need direct controls in addition to the fixture replay.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // direct assertions over the pure helper functions and exported error/type text
//! ```

/// What:
///  `GuestBackendKind` names the five backend kinds.
/// Why:
///  these controls check its word mapping and display spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GuestBackendKind } from 'git_policy_cli_container_tests';
/// ```
use crate::rented_options_guest_backend_kind::GuestBackendKind;

/// What:
///  the option parser and step type.
/// Why:
///  these controls check extra refusal branches and step display text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { RentedGateStep, rented_gate_options_of } from '...command_line';
/// ```
use crate::rented_options_command_line::{
    RentedGateStep,
    rented_gate_options_of,
};

/// What:
///  ECMAScript text,
///  number parsing and number formatting helpers.
/// Why:
///  these helpers define the port's exact JavaScript behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { epoch_milliseconds_of, is_ascii_digits, javascript_number_to_string, parse_javascript_number, safe_integer_of, trim_javascript_whitespace } from '...javascript_text';
/// ```
use git_policy_rented_try::rented_options_javascript_text::{
    MAX_SAFE_INTEGER,
    epoch_milliseconds_of,
    is_ascii_digits,
    javascript_number_to_string,
    parse_javascript_number,
    safe_integer_of,
};
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

/// What:
///  the machine sample record and memory peak function.
/// Why:
///  these controls check how invalid memory readings are ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { MachineSample } from '...log_lines'; import { MemoryPeak, highest_memory_mib_of } from '...timeline';
/// ```
use crate::rented_options_log_lines::MachineSample;
use crate::rented_options_rented_machine_error::RentedMachineError;
use crate::rented_options_step_seconds::seconds_rounded;
use crate::rented_options_timeline::{
    MemoryPeak,
    highest_memory_mib_of,
};

/// What:
///  the error keeps its class name,
///  sentence,
///  display text and equality.
/// Why:
///  fixture rejection checks read the name and display while callers print the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(error.name).toBe('RentedMachineError'); expect(error.message).toBe('refused');
/// ```
#[test]
fn the_error_keeps_its_class_name_sentence_and_display() {
    let error: RentedMachineError = RentedMachineError::new("a refusal sentence");
    assert_eq!(error.name(), "RentedMachineError");
    assert_eq!(error.message(), "a refusal sentence");
    assert_eq!(error.to_string(), "a refusal sentence");
    let equal_error: RentedMachineError = RentedMachineError::new("a refusal sentence");
    assert_eq!(error, equal_error);
    let other_error: RentedMachineError = RentedMachineError::new("another sentence");
    assert_ne!(error, other_error);
}

/// What:
///  every backend kind word maps to one enum value and prints the same word.
/// Why:
///  sizing and image lines branch on these five names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const kind of ['beam', 'gcloud', 'libvirt', 'auto', 'ovh']) expect(GUEST_BACKENDS[kind].kind).toBe(kind);
/// ```
#[test]
fn the_backend_kind_round_trips_every_word_and_display() {
    let words: [&str; 5] = ["beam", "gcloud", "libvirt", "auto", "ovh"];
    for word in words {
        let kind: GuestBackendKind = GuestBackendKind::from_name(word)
            .expect("every captured backend word maps to an enum value");
        assert_eq!(kind.as_str(), word);
        assert_eq!(kind.to_string(), word);
    }
    assert_eq!(GuestBackendKind::from_name("unknown"), None);
}

/// What:
///  every gate step prints its own word.
/// Why:
///  refusal lines and option records use the step word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(RENTED_GATE_STEPS).toEqual(['gate', 'checks', 'destroy']);
/// ```
#[test]
fn every_gate_step_prints_its_word() {
    assert_eq!(RentedGateStep::Gate.to_string(), "gate");
    assert_eq!(RentedGateStep::Checks.to_string(), "checks");
    assert_eq!(RentedGateStep::Destroy.to_string(), "destroy");
}

/// What:
///  JavaScript whitespace trimming and digit-run checks follow ECMAScript rules.
/// Why:
///  Rust's trim and ascii checks differ on U+FEFF and U+0085.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect('\uFEFF a \uFEFF'.trim()).toBe('a'); expect('\u0085a'.trim()).toBe('\u0085a'); expect('123'.length > 0 && /^[0-9]+$/.test('123')).toBe(true);
/// ```
#[test]
fn javascript_whitespace_and_digit_runs_follow_ecmascript() {
    assert_eq!(trim_javascript_whitespace("\u{FEFF} a \u{FEFF}"), "a");
    assert_eq!(trim_javascript_whitespace("\u{0085}a"), "\u{0085}a");
    assert_eq!(
        trim_javascript_whitespace(
            "\t\n\u{000B}\u{000C}\r \u{00A0}\u{1680}\u{2000}\u{200A}\u{2028}\u{2029}\u{202F}\u{205F}\u{3000}\u{FEFF}x\u{FEFF}"
        ),
        "x"
    );
    assert_eq!(trim_javascript_whitespace(""), "");
    assert!(is_ascii_digits("0"));
    assert!(is_ascii_digits("1796091000"));
    assert!(!is_ascii_digits(""));
    assert!(!is_ascii_digits("12.5"));
    assert!(!is_ascii_digits("-1"));
    assert!(!is_ascii_digits("١٢٣"));
}

/// What:
///  JavaScript Number spellings parse and unsafe or non-integral values stay absent.
/// Why:
///  control-count lines use Number and Number.isSafeInteger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Number('0x10')).toBe(16); expect(Number.isSafeInteger(Number('NaN'))).toBe(false);
/// ```
#[test]
fn javascript_number_spellings_parse_as_number_does() {
    let valid: [(&str, f64); 17] = [
        ("", 0.0),
        (" 4 ", 4.0),
        ("Infinity", f64::INFINITY),
        ("+Infinity", f64::INFINITY),
        ("-Infinity", f64::NEG_INFINITY),
        ("0x10", 16.0),
        ("0Xff", 255.0),
        ("0b101", 5.0),
        ("0B11", 3.0),
        ("0o10", 8.0),
        ("0O17", 15.0),
        (".5", 0.5),
        ("5.", 5.0),
        ("+4", 4.0),
        ("-4", -4.0),
        ("1e2", 100.0),
        ("4.0", 4.0),
    ];
    for (word, wanted) in valid {
        let parsed: f64 = parse_javascript_number(word).expect("valid JavaScript number word");
        assert_eq!(parsed, wanted, "word {word}");
    }
    for word in ["0x", "0b2", "inf", "NaN", "1,2", "4 of", "-0x4", "1e"] {
        assert_eq!(parse_javascript_number(word), None, "word {word}");
    }
    assert_eq!(safe_integer_of(0.0), Some(0));
    assert_eq!(safe_integer_of(4.0), Some(4));
    assert_eq!(safe_integer_of(-4.0), Some(-4));
    assert_eq!(
        safe_integer_of(MAX_SAFE_INTEGER),
        Some(9_007_199_254_740_991)
    );
    assert_eq!(safe_integer_of(MAX_SAFE_INTEGER + 1.0), None);
    assert_eq!(safe_integer_of(4.5), None);
    assert_eq!(safe_integer_of(f64::INFINITY), None);
    assert_eq!(safe_integer_of(f64::NAN), None);
}

/// What:
///  number formatting matches JavaScript `String(number)` for short,
///  decimal and exponential values.
/// Why:
///  gate lines print rounded seconds,
///  clocks and memory readings with this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(String(1e21)).toBe('1e+21'); expect(String(1e-7)).toBe('1e-7'); expect(String(-0)).toBe('0');
/// ```
#[test]
fn javascript_number_text_matches_shortest_spelling_and_special_values() {
    let cases: [(f64, &str); 15] = [
        (0.0, "0"),
        (-0.0, "0"),
        (39.0, "39"),
        (61.23, "61.23"),
        (-1.23, "-1.23"),
        (1e21, "1e+21"),
        (1.5e21, "1.5e+21"),
        (1e-7, "1e-7"),
        (1.2e-7, "1.2e-7"),
        (1e-6, "0.000001"),
        (1e20, "100000000000000000000"),
        (f64::NAN, "NaN"),
        (f64::INFINITY, "Infinity"),
        (f64::NEG_INFINITY, "-Infinity"),
        (-0.0, "0"),
    ];
    for (number, wanted) in cases {
        assert_eq!(
            javascript_number_to_string(number),
            wanted,
            "number {number:?}"
        );
    }
    assert_eq!(epoch_milliseconds_of("1796091000"), 1_796_091_000_000.0);
    assert_eq!(epoch_milliseconds_of("0010"), 10_000.0);
}

/// What:
///  rounded seconds,
///  including negative halves,
///  follow JavaScript Math.round.
/// Why:
///  the recorded negative-half cases show zero rather than -0.01 and preserve negative zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(secondsRounded({ milliseconds: -5 })).toBe(Math.round(-0.5) / 100);
/// ```
#[test]
fn seconds_rounding_matches_javascript_half_behavior() {
    assert_eq!(seconds_rounded(61_234.0), 61.23);
    assert_eq!(seconds_rounded(999.0), 1.0);
    assert_eq!(seconds_rounded(994.0), 0.99);
    assert_eq!(seconds_rounded(995.0), 1.0);
    assert_eq!(seconds_rounded(5.0), 0.01);
    assert_eq!(seconds_rounded(15.0), 0.02);
    assert_eq!(seconds_rounded(12_345.0), 12.35);
    assert_eq!(seconds_rounded(-1_234.0), -1.23);
    let negative_half: f64 = seconds_rounded(-5.0);
    assert_eq!(negative_half, 0.0);
    assert!(negative_half.is_sign_negative());
    let negative_small: f64 = seconds_rounded(-1.0);
    assert_eq!(negative_small, 0.0);
    assert!(negative_small.is_sign_negative());
}

/// What:
///  extra option refusals name their flag and an empty deadline is refused.
/// Why:
///  these branches exist in the parser beyond the recorded corpus rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => rentedGateOptionsOf({ argv: ['--prefix'] })).toThrow('--prefix needs a value after it');
/// ```
#[test]
fn extra_option_refusals_name_their_flag_and_empty_deadline() {
    let prefix_without_value: Vec<String> = vec![String::from("--prefix")];
    let prefix_error: RentedMachineError =
        rented_gate_options_of(&prefix_without_value).expect_err("missing prefix value is refused");
    assert_eq!(prefix_error.to_string(), "--prefix needs a value after it");

    let deadline_without_value: Vec<String> = vec![
        String::from("--prefix"),
        String::from("xb-"),
        String::from("gate"),
        String::from("xb-r1"),
        String::from("--checks-deadline-seconds"),
    ];
    let deadline_error: RentedMachineError = rented_gate_options_of(&deadline_without_value)
        .expect_err("missing deadline value is refused");
    assert_eq!(
        deadline_error.to_string(),
        "--checks-deadline-seconds needs a value after it"
    );

    let empty_deadline: Vec<String> = vec![
        String::from("--prefix"),
        String::from("xb-"),
        String::from("gate"),
        String::from("xb-r1"),
        String::from("--checks-deadline-seconds"),
        String::from(""),
    ];
    let empty_error: RentedMachineError =
        rented_gate_options_of(&empty_deadline).expect_err("empty deadline is refused");
    assert_eq!(
        empty_error.to_string(),
        "--checks-deadline-seconds takes a whole number of seconds, and this call gave ''"
    );
}

/// What:
///  the memory peak ignores negative and non-numeric readings and returns absence when none remain.
/// Why:
///  a failed /proc/meminfo read must never become a zero or NaN peak.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(highestMemoryMibOf({ samples })).toEqual({ found: true, peakMib: 30 });
/// ```
#[test]
fn memory_peak_ignores_negative_and_non_numeric_readings() {
    let samples: Vec<MachineSample> = vec![
        MachineSample {
            at_milliseconds: 1.0,
            used_mib: Some(-5.0),
            containers: Vec::new(),
        },
        MachineSample {
            at_milliseconds: 2.0,
            used_mib: Some(f64::NAN),
            containers: Vec::new(),
        },
        MachineSample {
            at_milliseconds: 3.0,
            used_mib: Some(30.0),
            containers: Vec::new(),
        },
        MachineSample {
            at_milliseconds: 4.0,
            used_mib: None,
            containers: Vec::new(),
        },
    ];
    assert_eq!(
        highest_memory_mib_of(&samples),
        MemoryPeak::Found {
            peak_mib: 30.0,
        }
    );
    let empty_samples: Vec<MachineSample> = Vec::new();
    assert_eq!(highest_memory_mib_of(&empty_samples), MemoryPeak::NotFound);
}
