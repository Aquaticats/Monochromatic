//! What:
//!  Direct public-API cases for the campaign record modules.
//! Why:
//!  The fixture corpus covers captured behavior,
//!  while these cases cover JSON edge kinds,
//!  number spelling,
//!  SHA-256 vectors and error classification branches.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('campaign record units', () => { it(...); });
//! ```

use monochromatic_empty_home as _;

use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_error::CampaignRecordError;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsNumber,
    JsObject,
    JsValue,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_parse::parse_json;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::{
    evidence_json,
    stringify_compact,
    stringify_pretty,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_passes::CampaignPasses;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_sha256::sha256_hex;
use std::error::Error;
use std::io::ErrorKind;

#[test]
fn js_object_keeps_insertion_order_and_overwrites_in_place() {
    let mut object = JsObject::new();
    assert!(object.entries().is_empty());
    object.set("b".to_string(), JsValue::number_from_integer(1));
    object.set("a".to_string(), JsValue::number_from_integer(2));
    object.set("b".to_string(), JsValue::number_from_integer(3));
    assert_eq!(
        stringify_compact(&JsValue::object(object)),
        r#"{"b":3,"a":2}"#
    );
    let mut second_object = JsObject::new();
    second_object.set("b".to_string(), JsValue::number_from_integer(1));
    second_object.set("a".to_string(), JsValue::Null);
    assert_eq!(
        second_object.get("b").map(stringify_compact),
        Some("1".to_string())
    );
    assert_eq!(second_object.get("missing"), None);
    assert_eq!(second_object.remove("missing"), None);
    assert_eq!(
        second_object
            .remove("b")
            .map(|value| return stringify_compact(&value)),
        Some("1".to_string())
    );
    assert_eq!(
        stringify_compact(&JsValue::object(second_object)),
        r#"{"a":null}"#
    );
    let default_object = JsObject::default();
    assert!(default_object.entries().is_empty());
    assert_eq!(default_object, JsObject::new());
}

#[test]
fn js_value_builders_and_inspectors_cover_every_kind() {
    assert_eq!(stringify_compact(&JsValue::string("x")), r#""x""#);
    assert_eq!(
        stringify_compact(&JsValue::strings(&["a".to_string(), "b".to_string()])),
        r#"["a","b"]"#
    );
    assert_eq!(
        stringify_compact(&JsValue::array(vec![JsValue::Bool(true)])),
        "[true]"
    );
    let mut object = JsObject::new();
    object.set("field".to_string(), JsValue::number_from_integer(4));
    let value = JsValue::object(object);
    assert_eq!(
        value.get("field").map(stringify_compact),
        Some("4".to_string())
    );
    assert_eq!(value.get("missing"), None);
    assert_eq!(JsValue::Null.get("field"), None);
    assert_eq!(stringify_compact(&JsValue::Null), "null");
    assert!(JsValue::Null.is_null());
    assert!(!JsValue::Bool(false).is_null());
    assert_eq!(
        JsValue::array(vec![JsValue::Null])
            .as_array()
            .map(|items| return items.len()),
        Some(1)
    );
    assert_eq!(JsValue::Null.as_array(), None);
    assert_eq!(JsValue::string("text").as_str(), Some("text"));
    assert_eq!(JsValue::Bool(true).as_str(), None);
    assert_eq!(
        JsValue::number_from_integer(7)
            .as_number()
            .map(|number| return number.as_f64()),
        Some(7.0)
    );
    assert_eq!(JsValue::Null.as_number(), None);
}

#[test]
fn js_number_prints_whole_fractional_negative_and_exponent_forms() {
    let cases: [(f64, &str); 12] = [
        (2.0, "2"),
        (1.5, "1.5"),
        (-0.0, "0"),
        (0.0, "0"),
        (f64::INFINITY, "null"),
        (f64::NAN, "null"),
        (0.000001, "0.000001"),
        (0.0000001, "1e-7"),
        (100000000000000000000.0, "100000000000000000000"),
        (1e21, "1e+21"),
        (1.2345e20, "123450000000000000000"),
        (-1e21, "-1e+21"),
    ];
    for (value, expected) in cases {
        let json = JsValue::number_from_f64(value);
        assert_eq!(stringify_compact(&json), expected);
    }
    assert_eq!(JsNumber::Integer(2).format_js(), "2");
    assert!(JsNumber::Integer(2).equals_number(2.0));
    assert!(!JsNumber::Integer(2).equals_number(3.0));
    assert_eq!(JsNumber::Float(1.5).format_js(), "1.5");
    assert_eq!(JsNumber::Float(1.5).as_f64(), 1.5);
}

#[test]
fn js_writers_match_javascript_escaping_and_layout() {
    let escaped = JsValue::string("a\n\"\\\u{0001}\u{2028}é😀");
    assert_eq!(
        stringify_compact(&escaped),
        "\"a\\n\\\"\\\\\\u0001\u{2028}é😀\""
    );
    let array = JsValue::array(vec![
        JsValue::Null,
        JsValue::Bool(true),
        JsValue::Bool(false),
        JsValue::number_from_integer(3),
        escaped,
    ]);
    assert_eq!(
        stringify_compact(&array),
        "[null,true,false,3,\"a\\n\\\"\\\\\\u0001\u{2028}é😀\"]"
    );
    let mut object = JsObject::new();
    object.set(
        "b".to_string(),
        JsValue::array(vec![JsValue::number_from_integer(1)]),
    );
    object.set("a".to_string(), JsValue::object(JsObject::new()));
    let value = JsValue::object(object);
    assert_eq!(
        stringify_pretty(&value),
        "{\n  \"b\": [\n    1\n  ],\n  \"a\": {}\n}"
    );
    assert_eq!(stringify_pretty(&JsValue::array(Vec::new())), "[]");
    assert_eq!(
        evidence_json(&value),
        "{\n  \"b\": [\n    1\n  ],\n  \"a\": {}\n}\n"
    );
}

#[test]
fn json_parser_keeps_order_escapes_and_rejects_torn_text() {
    let parsed = parse_json("{\"a\":1,\"b\":2,\"a\":3}").expect("duplicate-key JSON parses");
    assert_eq!(stringify_compact(&parsed), r#"{"a":3,"b":2}"#);
    let tricky = " {\"s\":\"\\u00e9\\ud83d\\ude00\\n\",\"n\":1.5e2,\"negative\":-3,\"truth\":true,\"nothing\":null} ";
    let escaped_parsed = parse_json(tricky).expect("escaped JSON parses");
    assert_eq!(
        stringify_compact(&escaped_parsed),
        "{\"s\":\"é😀\\n\",\"n\":150,\"negative\":-3,\"truth\":true,\"nothing\":null}"
    );
    for torn in ["", "{", "[1,]", "\"\\uD800\"", "{\"a\":1,}"] {
        let error = parse_json(torn).expect_err("malformed JSON must reject");
        assert_eq!(error.name(), "SyntaxError");
        assert_eq!(error.code(), None);
        assert!(!error.to_string().is_empty());
        assert!(!error.is_missing());
    }
}

#[test]
fn sha256_matches_node_vectors_across_padding_boundaries() {
    let thousand = "a".repeat(1000);
    let vectors: [(&str, &str); 7] = [
        (
            "empty",
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        ),
        (
            "abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        ),
        (
            "55a",
            "9f4390f8d30c2dd92ec9f095b65e2b9ae9b0a925a5258e241c9f1e910f734318",
        ),
        (
            "56a",
            "b35439a4ac6f0948b6d6f9e3c6af0f5f590ce20f1bde7090ef7970686ec6738a",
        ),
        (
            "64a",
            "ffe054fe7ae0cb6dc65c3af9b61d5209f439851db43d0ba5997337df154668eb",
        ),
        (
            "1000a",
            "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3",
        ),
        (
            "unicode",
            "1184d1f608158eea09d297565575892231550c403aaa913008d867a97cfd5c76",
        ),
    ];
    let inputs: [&str; 7] = [
        "",
        "abc",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        thousand.as_str(),
        "é😀",
    ];
    for index in 0..vectors.len() {
        let name = vectors[index].0;
        let expected = vectors[index].1;
        assert_eq!(sha256_hex(inputs[index].as_bytes()), expected, "{name}");
    }
}

#[test]
fn error_names_codes_sources_and_passes_cover_their_branches() {
    let tooling = CampaignRecordError::Tooling("message".to_string());
    assert_eq!(tooling.name(), "CargoMutantsToolingError");
    assert_eq!(tooling.code(), None);
    assert_eq!(tooling.to_string(), "message");
    assert!(!tooling.is_missing());
    assert!(tooling.source().is_none());
    let syntax = CampaignRecordError::JsonSyntax("bad".to_string());
    assert_eq!(syntax.name(), "SyntaxError");
    assert_eq!(syntax.code(), None);
    assert_eq!(syntax.to_string(), "bad");
    assert!(syntax.source().is_none());
    let kinds: [(ErrorKind, &str, bool); 6] = [
        (ErrorKind::NotFound, "ENOENT", true),
        (ErrorKind::AlreadyExists, "EEXIST", false),
        (ErrorKind::PermissionDenied, "EACCES", false),
        (ErrorKind::IsADirectory, "EISDIR", false),
        (ErrorKind::NotADirectory, "ENOTDIR", false),
        (ErrorKind::InvalidInput, "EIO", false),
    ];
    for (kind, code, missing) in kinds {
        let error: CampaignRecordError = std::io::Error::from(kind).into();
        assert_eq!(error.name(), "Error");
        assert_eq!(error.code(), Some(code));
        assert_eq!(error.is_missing(), missing);
        assert!(error.source().is_some());
        assert!(!error.to_string().is_empty());
    }
    assert!(!CampaignPasses::One.is_two());
    assert_eq!(CampaignPasses::One.recorded_passes(), None);
    assert_eq!(CampaignPasses::One.label(), "one-pass");
    assert!(CampaignPasses::Two.is_two());
    assert_eq!(CampaignPasses::Two.recorded_passes(), Some(2));
    assert_eq!(CampaignPasses::Two.label(), "two-pass");
    assert_eq!(join_path("/a", "b"), "/a/b");
    assert_eq!(join_path("/a/", "b"), "/a/b");
}
