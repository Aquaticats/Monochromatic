//! What:
//!  Additional controls for the added listing deadline and explicit scratch cleanup.
//! Why:
//!  The TypeScript had no listing deadline,
//!  so the port's timeout refusal needs its own control,
//!  and the explicit close path must remove only its own context tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await context[Symbol.asyncDispose](); // leaves sibling logs and base alone
//! ```

/// Import the listing request and function under test.
use git_policy_cli_container_tests::image_retention_image_names::{
    PodmanListing,
    local_image_names_with,
};
/// Import the scratch context constructor under test.
use git_policy_cli_container_tests::image_retention_scratch::create_native_context_in;
/// Import the shared corpus helpers.
use crate::image_retention_corpus_values::{
    disposable_parent,
    object,
};
/// Import JSON values for the stand-in outcome record.
use serde_json::Value;
/// Import filesystem and path types for disposable fixtures.
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

/// The environment variable the native stand-in reads for its fixture directory.
///
/// What:
///     names the disposable folder whose `outcome.json` asks for a delayed answer.
/// Why:
///     the stand-in is handed this directory on the child only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variable = 'IMAGE_RETENTION_PODMAN_STAND_IN_DIR';
/// ```
const STAND_IN_DIRECTORY_VARIABLE: &str = "IMAGE_RETENTION_PODMAN_STAND_IN_DIR";

/// The short listing ceiling of the timeout control.
///
/// What:
///     fifty milliseconds,
///     far below the production 600,000 ms ceiling.
/// Why:
///     the stand-in sleeps longer while the control waits only for this bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bound = 50;
/// ```
const LISTING_BOUND_MILLISECONDS: u64 = 50;

/// Milliseconds the stand-in sleeps to outlive the listing bound.
///
/// What:
///     twenty times the listing ceiling.
/// Why:
///     the child is certainly still running when the ceiling stops it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const delay = bound * 20;
/// ```
const STAND_IN_SLEEP_MILLISECONDS: u64 = LISTING_BOUND_MILLISECONDS * 20;

/// Prove a delayed stand-in listing is refused with the deadline class and sentence.
///
/// What:
///     writes a delayed outcome for the native stand-in and waits under a short listing bound.
/// Why:
///     the port adds a bounded wait the TypeScript did not have,
///     so its refusal branch must be exercised and named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Rust-only bound: localImageNames throws CommandStoppedAtItsDeadlineError after the ceiling
/// ```
#[test]
fn standin_listing_past_its_bound_refuses_with_the_deadline_class() {
    let parent: PathBuf = disposable_parent();
    let case_dir =
        tempfile::tempdir_in(parent.as_path()).expect("timeout case folder is made");
    let outcome: Value = object(vec![
        ("status", Value::from(0)),
        ("stdout", Value::String(String::new())),
        ("stderr", Value::String(String::new())),
        (
            "delayMilliseconds",
            Value::from(STAND_IN_SLEEP_MILLISECONDS),
        ),
    ]);
    let encoded: Vec<u8> = serde_json::to_vec(&outcome).expect("slow outcome serializes");
    fs::write(case_dir.path().join("outcome.json"), encoded)
        .expect("slow outcome file is written");
    let listing = PodmanListing {
        program: PathBuf::from(env!("CARGO_BIN_EXE_image_retention_podman_stand_in")),
        environment: vec![(
            String::from(STAND_IN_DIRECTORY_VARIABLE),
            case_dir.path().to_string_lossy().into_owned(),
        )],
        deadline: Duration::from_millis(LISTING_BOUND_MILLISECONDS),
    };
    let outcome_result = local_image_names_with(&listing);
    let error = match outcome_result {
        Ok(_) => panic!("a listing past its bound is refused"),
        Err(error) => error,
    };
    assert_eq!(error.name(), "CommandStoppedAtItsDeadlineError");
    assert_eq!(
        error.to_string(),
        format!(
            "podman images was still running after {} ms, the bound it is given, so it and everything it started were stopped.",
            LISTING_BOUND_MILLISECONDS
        )
    );
}

/// Prove explicit close removes only the context directory and leaves its base sibling.
///
/// What:
///     creates one context under a base holding a sibling log,
///     writes a nested file,
///     closes the context and checks only its tree vanished.
/// Why:
///     cleanup owns one uniquely named child and never deletes the shared base or sibling files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using context = await createNativeContext({ base, prefix });
/// // scope exit removes only context.path
/// ```
#[test]
fn scratch_close_removes_only_its_own_tree() {
    let parent: PathBuf = disposable_parent();
    let fixture =
        tempfile::tempdir_in(parent.as_path()).expect("explicit close fixture is made");
    let base: PathBuf = fixture.path().join("base");
    fs::create_dir_all(base.as_path()).expect("scratch base is created");
    let sibling: PathBuf = base.join("sibling.log");
    fs::write(sibling.as_path(), "earlier run").expect("sibling log is written");
    let context = create_native_context_in("image-retention-close-", base.as_path())
        .expect("scratch context is created");
    let context_path: PathBuf = context.path().to_path_buf();
    fs::write(context_path.join("nested.txt"), "context file")
        .expect("nested context file is written");
    context.close().expect("explicit scratch cleanup succeeds");
    assert!(!context_path.exists(), "the closed context directory is gone");
    assert!(base.exists(), "the shared base directory remains");
    assert_eq!(
        fs::read_to_string(sibling.as_path()).expect("sibling log remains readable"),
        "earlier run",
        "the sibling log is untouched"
    );
}
