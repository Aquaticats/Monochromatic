//! What:
//! Unit tests of the seam,
//! read through the recording fake every other provider's controls use.
//! Why:
//! The fake is the reason a provider's tests assert arguments without installing anything,
//! so its own rules (a prefix matches,
//! an unmatched program succeeds) are the behaviour every other control rests on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-seam-that-starts-a-program-tests.ts
//! test('the fake records requests, answers by prefix, and defaults to success', () => { ... });
//! ```

/// Imports the recording runner,
/// which lives beside the other test doubles.
use super::super::fakes::FakeRunner;
/// Imports what this control uses from `super`:
/// the seam whose method it calls and the request it builds.
use super::{
    RunRequest,
    Runner,
};

#[test]
fn the_fake_records_requests_answers_by_prefix_and_defaults_to_success() {
    let runner = FakeRunner::new();
    runner.answer("cargo binstall", "installed", 0);
    runner.fail("rustup toolchain install", "no such toolchain");
    let installed = runner.run(&RunRequest::new(
        "/some/dir/cargo",
        &["binstall", "--no-confirm", "fd-find"],
    ));
    assert_eq!(installed.stdout, "installed");
    let failed = runner.run(&RunRequest::new(
        "rustup",
        &["toolchain", "install", "nightly"],
    ));
    assert_eq!(failed.code, 1);
    assert_eq!(failed.stderr, "no such toolchain");
    let unmatched = runner.run(&RunRequest::new("anything", &["else"]));
    assert!(unmatched.succeeded());
    assert_eq!(
        runner.lines(),
        vec![
            "cargo binstall --no-confirm fd-find".to_string(),
            "rustup toolchain install nightly".to_string(),
            "anything else".to_string()
        ]
    );
    assert_eq!(
        runner.calls()[0].line(),
        "/some/dir/cargo binstall --no-confirm fd-find"
    );
}
