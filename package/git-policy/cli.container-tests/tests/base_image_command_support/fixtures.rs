//! Fixture loading and digest checks for the base image command reference tests.

use serde_json::Value;
use std::path::PathBuf;

pub fn fixture_root() -> PathBuf {
    return std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/base-image-command");
}

pub fn read_fixture_json(path: &str) -> Value {
    let bytes: Vec<u8> = std::fs::read(fixture_root().join(path))
        .expect("base image command fixture is readable");
    return serde_json::from_slice(&bytes).expect("base image command fixture is valid JSON");
}

pub fn cases_of(file_name: &str) -> Vec<Value> {
    let fixture = super::current_toolchain::using_current_toolchain(
        read_fixture_json(file_name),
        &fixture_root(),
        &read_fixture_json("cases/base-image.json"),
    );
    return fixture["cases"]
        .as_array()
        .expect("fixture case list is present")
        .clone();
}

pub fn case_name(case: &Value) -> String {
    return case["name"]
        .as_str()
        .expect("case name is a string")
        .to_owned();
}

pub fn string_list(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("value is a list")
        .iter()
        .map(|item| return item.as_str().expect("list item is a string").to_owned())
        .collect();
}

pub fn fixture_calls(value: &Value) -> Vec<Vec<String>> {
    return value
        .as_array()
        .expect("calls are a list")
        .iter()
        .map(|call| return string_list(call))
        .collect();
}
