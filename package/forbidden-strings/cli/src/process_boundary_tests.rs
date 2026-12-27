//! What:
//!  Process-level positive controls for redacted panic output.
//! Why:
//!  A passing absence assertion is meaningful only if the default hook demonstrably prints the synthetic payload.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Run the same named panicking operation in separate default-hook and protected child processes.
//! ```

/// Import the actual process boundary and ordinary native subprocess API.
use super::{
    omit_panic_payload,
    run,
};
use std::process::{
    Command,
    ExitCode,
    Output,
};

/// Env var selecting this exact child probe and carrying its fixture mode.
const FORBIDDEN_STRINGS_BOUNDARY_TEST: &str = "FORBIDDEN_STRINGS_BOUNDARY_TEST";
/// Exact libtest result line of one passing test.
const ONE_TEST_PASSED: &str = "test result: ok. 1 passed; 0 failed";
/// Marker the child prints only after it ran its fixture branch.
const BOUNDARY_PROBE_RAN: &str = "BOUNDARY PROBE RAN";

/// Deliberate fault exists only in the test binary,
///  never behind a production environment trigger.
fn synthetic_panic() -> anyhow::Result<i32> {
    panic!("SYNTHETIC_PRIVATE_PAYLOAD_7f1c");
}

/// Ordinary setup errors keep their established CLI diagnostic.
fn ordinary_failure() -> anyhow::Result<i32> {
    return Err(anyhow::anyhow!("ordinary fixture failure"));
}

/// A successful callback retains its policy exit code.
fn ordinary_success() -> anyhow::Result<i32> {
    return Ok(1);
}

/// Child entry selected by its exact test name;
///  no hook is changed in the ordinary parent test process.
#[test]
fn isolated_boundary_probe() {
    let Ok(mode) = std::env::var(FORBIDDEN_STRINGS_BOUNDARY_TEST) else {
        return;
    };
    if mode == "protected" {
        std::panic::set_hook(Box::new(omit_panic_payload));
        assert_eq!(run(synthetic_panic), ExitCode::from(2));
    } else if mode == "default" {
        assert_eq!(run(synthetic_panic), ExitCode::from(2));
    } else if mode == "ordinary" {
        std::panic::set_hook(Box::new(omit_panic_payload));
        assert_eq!(run(ordinary_failure), ExitCode::from(2));
        assert_eq!(run(ordinary_success), ExitCode::from(1));
    } else {
        panic!("unknown fixture mode");
    }
    eprintln!("{BOUNDARY_PROBE_RAN}");
}

/// Invoke the exact child test with its own process-wide hook state,
///  and fail here unless that child ran its one test and passed it.
fn probe(mode: &str) -> Output {
    let output: Output = Command::new(std::env::current_exe().expect("test executable"))
        .args([
            "--exact",
            "process_boundary::tests::isolated_boundary_probe",
            "--nocapture",
        ])
        .env(FORBIDDEN_STRINGS_BOUNDARY_TEST, mode)
        .output()
        .expect("isolated boundary probe");
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "the boundary probe child failed in mode {mode} with {}:\n{stdout}\n{stderr}",
        output.status
    );
    assert!(
        stdout.contains(ONE_TEST_PASSED),
        "the boundary probe child ran no test in mode {mode} (a name that matches no test ends successfully and runs nothing):\n{stdout}\n{stderr}"
    );
    return output;
}

/// Default output is a positive control;
///  protected output retains the error without private payloads.
#[test]
fn process_owner_redacts_payloads_without_turning_panics_into_success() {
    let default: Output = probe("default");
    assert!(default.status.success());
    assert!(String::from_utf8_lossy(&default.stdout).contains(ONE_TEST_PASSED));
    let default_stderr = String::from_utf8_lossy(&default.stderr);
    assert!(
        default_stderr.contains(BOUNDARY_PROBE_RAN),
        "{default_stderr}"
    );
    assert!(default_stderr.contains("SYNTHETIC_PRIVATE_PAYLOAD_7f1c"));
    let protected: Output = probe("protected");
    assert!(protected.status.success());
    assert!(String::from_utf8_lossy(&protected.stdout).contains(ONE_TEST_PASSED));
    let stderr: String = String::from_utf8_lossy(&protected.stderr).into_owned();
    assert!(stderr.contains(BOUNDARY_PROBE_RAN), "{stderr}");
    assert!(!stderr.contains("SYNTHETIC_PRIVATE_PAYLOAD_7f1c"));
    assert!(stderr.contains("scanner operation panicked; no complete scan result is available."));
    let ordinary: Output = probe("ordinary");
    assert!(ordinary.status.success());
    let ordinary_stderr = String::from_utf8_lossy(&ordinary.stderr);
    assert!(
        ordinary_stderr.contains(BOUNDARY_PROBE_RAN),
        "{ordinary_stderr}"
    );
    assert!(ordinary_stderr.contains("forbidden-strings: ordinary fixture failure"));
}
