//! Replays pinned release cases read from fixture lock text.

use super::support::{
    assert_error,
    input_text,
    object_value,
    ok_value,
};
use git_policy_cli_container_tests::remote_machine_pins::{
    PinsFailure,
    RentedMachinePinArtifact,
    RentedMachinePins,
    rented_machine_pins,
    rented_machine_pins_from_text,
};
use serde_json::Value;

fn artifact_value(artifact: &RentedMachinePinArtifact) -> Value {
    return object_value(vec![
        ("release", Value::String(artifact.release.clone())),
        ("tarballUrl", Value::String(artifact.tarball_url.clone())),
        (
            "tarballSha256",
            Value::String(artifact.tarball_sha256.clone()),
        ),
    ]);
}

fn pins_value(pins: &RentedMachinePins) -> Value {
    return object_value(vec![
        ("rust", Value::String(pins.rust.clone())),
        ("nextest", Value::String(pins.nextest.clone())),
        ("pnpm", artifact_value(&pins.pnpm)),
        ("node", artifact_value(&pins.node)),
        ("lint", artifact_value(&pins.lint)),
        ("pants", artifact_value(&pins.pants)),
        ("pwsh", artifact_value(&pins.pwsh)),
    ]);
}

fn assert_pins_result(
    result: Result<RentedMachinePins, PinsFailure>,
    expected: &Value,
    id: &str,
) {
    match result {
        Ok(pins) => assert_eq!(pins_value(&pins), *ok_value(expected, id), "case {id}"),
        Err(failure) => assert_error(expected, failure.name(), failure.message(), id),
    }
}

pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    if operation != "rentedMachinePins" {
        return false;
    }
    if let Some(lock_path) = input.get("lockPath").and_then(Value::as_str) {
        assert_pins_result(rented_machine_pins(Some(lock_path)), expected, id);
        return true;
    }
    let text: &str = input_text(input, "lockText");
    assert_pins_result(
        rented_machine_pins_from_text(text, "lock.json"),
        expected,
        id,
    );
    return true;
}
