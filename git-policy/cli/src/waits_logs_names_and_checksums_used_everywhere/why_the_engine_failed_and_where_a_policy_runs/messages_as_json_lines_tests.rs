//! What:
//!  Encoding and field-order controls for wrapper-made JSONL events.
//! Why:
//!  Every event must be one valid JSON object on one line,
//!  whatever a path or configuration key contains,
//!  with the field order existing consumers saw.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(renderEngineFailure(0, 'config-invalid', 'x')).toBe(JSON.stringify({ ... }) + '\n');
//! ```

/// Import the rendering under test,
///  the hint table it holds and the field a line carries a hint in.
use super::{
    EngineFailureCode,
    LEGACY_CONFIG_IGNORED_CODE,
    SCHEMA_VERSION,
    engine_failure_code_name,
    engine_failure_hint,
    json_string,
    push_hint_field,
    render_configuration_warning,
    render_engine_failure,
};
/// The traditional-hooks warning's code,
/// whose hint names the doctor.
use crate::your_settings_for_this_wrapper::hooks_a_repository_configures::warning_about_hooks_in_the_hooks_folder::TRADITIONAL_HOOKS_UNSUPPORTED_CODE;
/// The warn-unsafe hint the escaping control names.
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::hints_after_a_finding::WARN_UNSAFE_HINT;

/// The engine failure line without its additive hint field,
/// which the incumbent's shape does not have.
fn bare_engine_failure(
    sequence: u64,
    code: EngineFailureCode,
    message: &str,
) -> String {
    return monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::strip_hint_fields(
        render_engine_failure(sequence, code, message).as_str(),
    );
}

/// The configuration warning line without its additive hint field.
fn bare_configuration_warning(
    sequence: u64,
    code: &str,
    message: &str,
    path: &str,
) -> String {
    return monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::strip_hint_fields(
        render_configuration_warning(sequence, code, message, path).as_str(),
    );
}

/// Every code has the incumbent's wire spelling.
#[test]
fn failure_codes_have_stable_wire_spellings() {
    assert_eq!(SCHEMA_VERSION, 1);
    assert_eq!(LEGACY_CONFIG_IGNORED_CODE, "legacy-config-ignored");
    for (code, name) in [
        (EngineFailureCode::ConfigInvalid, "config-invalid"),
        (EngineFailureCode::CoreIncomplete, "core-incomplete"),
        (EngineFailureCode::ContentUnavailable, "content-unavailable"),
        (
            EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
            "policy-incomplete",
        ),
        (EngineFailureCode::PatchInvalid, "patch-invalid"),
        (EngineFailureCode::PatchConflict, "patch-conflict"),
        (EngineFailureCode::FixCycle, "fix-cycle"),
        (EngineFailureCode::FixPassLimit, "fix-pass-limit"),
        (EngineFailureCode::TransactionFailed, "transaction-failed"),
    ] {
        assert_eq!(engine_failure_code_name(code), name);
    }
}

/// Strings are encoded exactly as `JSON.stringify` encodes them.
#[test]
fn json_strings_match_json_stringify() {
    for (input, expected) in [
        ("", r#""""#),
        ("plain", r#""plain""#),
        ("say \"hi\"", r#""say \"hi\"""#),
        ("back\\slash", r#""back\\slash""#),
        ("line\nfeed", r#""line\nfeed""#),
        ("carriage\rreturn", r#""carriage\rreturn""#),
        ("tab\tstop", r#""tab\tstop""#),
        ("\u{8}\u{c}", r#""\b\f""#),
        ("\u{0}\u{1}\u{1f}", r#""\u0000\u0001\u001f""#),
        ("\u{b}", r#""\u000b""#),
        // The first character that needs no escape, DEL, and non-ASCII text pass through.
        (" \u{7f}é\u{2028}\u{1F600}", "\" \u{7f}é\u{2028}\u{1F600}\""),
        ("</script>'", r#""</script>'""#),
        (
            "\"}\n{\"type\":\"finding\"",
            r#""\"}\n{\"type\":\"finding\"""#,
        ),
    ] {
        assert_eq!(json_string(input), expected, "{input:?}");
    }
}

/// An engine failure is one line with the incumbent field order.
#[test]
fn engine_failure_is_one_compact_line() {
    assert_eq!(
        bare_engine_failure(
            0,
            EngineFailureCode::ConfigInvalid,
            "Unknown configuration key: x."
        ),
        "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"config-invalid\",\"message\":\"Unknown configuration key: x.\"}\n"
    );
    assert_eq!(
        bare_engine_failure(7, EngineFailureCode::TransactionFailed, ""),
        "{\"schemaVersion\":1,\"sequence\":7,\"type\":\"engine-failure\",\"code\":\"transaction-failed\",\"message\":\"\"}\n"
    );
    // A message that tries to end the string, the object and the line stays inside one string.
    let hostile: String = bare_engine_failure(
        18_446_744_073_709_551_615,
        EngineFailureCode::ConfigInvalid,
        "/repo/a\"}\n{\"type\":\"finding\"}\\",
    );
    assert_eq!(
        hostile,
        "{\"schemaVersion\":1,\"sequence\":18446744073709551615,\"type\":\"engine-failure\",\"code\":\"config-invalid\",\"message\":\"/repo/a\\\"}\\n{\\\"type\\\":\\\"finding\\\"}\\\\\"}\n"
    );
    assert_eq!(hostile.matches('\n').count(), 1);
    assert!(hostile.ends_with("}\n"));
}

/// A configuration warning is one line carrying code,
///  message and path,
///  each encoded.
#[test]
fn configuration_warning_is_one_compact_line() {
    assert_eq!(
        bare_configuration_warning(
            2,
            LEGACY_CONFIG_IGNORED_CODE,
            "Legacy configuration is ignored.",
            "/repo/cli-git.config.ts"
        ),
        "{\"schemaVersion\":1,\"sequence\":2,\"type\":\"configuration-warning\",\"code\":\"legacy-config-ignored\",\"message\":\"Legacy configuration is ignored.\",\"path\":\"/repo/cli-git.config.ts\"}\n"
    );
    let hostile: String = bare_configuration_warning(0, "a\"b", "m\nn", "p\\q\t");
    assert_eq!(
        hostile,
        "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":\"a\\\"b\",\"message\":\"m\\nn\",\"path\":\"p\\\\q\\t\"}\n"
    );
    assert_eq!(hostile.matches('\n').count(), 1);
}

/// Every engine failure code,
/// with an exhaustive match so a new variant stops compilation here.
fn every_engine_failure() -> Vec<EngineFailureCode> {
    let all = vec![
        EngineFailureCode::ConfigInvalid,
        EngineFailureCode::CoreIncomplete,
        EngineFailureCode::ContentUnavailable,
        EngineFailureCode::WhatMakesAPolicyCheckIncomplete,
        EngineFailureCode::PatchInvalid,
        EngineFailureCode::PatchConflict,
        EngineFailureCode::FixCycle,
        EngineFailureCode::FixPassLimit,
        EngineFailureCode::TransactionFailed,
    ];
    for code in &all {
        match code {
            EngineFailureCode::ConfigInvalid
            | EngineFailureCode::CoreIncomplete
            | EngineFailureCode::ContentUnavailable
            | EngineFailureCode::WhatMakesAPolicyCheckIncomplete
            | EngineFailureCode::PatchInvalid
            | EngineFailureCode::PatchConflict
            | EngineFailureCode::FixCycle
            | EngineFailureCode::FixPassLimit
            | EngineFailureCode::TransactionFailed => {}
        }
    }
    return all;
}

/// Every engine failure code has a hint that opens with the common marker and offers a next step.
#[test]
fn every_engine_failure_code_has_a_hint() {
    for code in every_engine_failure() {
        let name: &str = engine_failure_code_name(code);
        let hint: &str = engine_failure_hint(name).unwrap_or_else(|| panic!("{name} has no hint"));
        assert!(hint.starts_with("Hint: "), "{name}: {hint}");
        assert!(hint.len() > 80, "{name} is too thin to help: {hint}");
    }
    assert!(engine_failure_hint(LEGACY_CONFIG_IGNORED_CODE).is_some());
    let traditional: &str = engine_failure_hint(TRADITIONAL_HOOKS_UNSUPPORTED_CODE)
        .expect("the traditional-hooks warning has a hint");
    assert!(
        traditional.starts_with("Hint: ")
            && traditional.contains("git monochromatic-git-policy-cli doctor"),
        "{traditional}"
    );
    assert_eq!(engine_failure_hint("not-a-code"), None);
}

/// The hint field is appended as escaped JSON,
/// and nothing is appended without a hint.
#[test]
fn the_hint_field_is_escaped_json_and_absent_without_a_hint() {
    let mut line: String = String::from("{\"message\":\"m\"");
    push_hint_field(&mut line, None);
    assert_eq!(line, "{\"message\":\"m\"");
    push_hint_field(&mut line, Some("Hint: a \"quoted\" word\nnext"));
    assert_eq!(
        line,
        "{\"message\":\"m\",\"hint\":\"Hint: a \\\"quoted\\\" word\\nnext\""
    );
    assert!(WARN_UNSAFE_HINT.starts_with("Hint: if you"));
}
