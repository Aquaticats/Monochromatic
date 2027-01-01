//! Replays every committed TypeScript case of `fixtures/remote-verification-machine` against the production machine
//! binding and its disposable stand-in executables.

use monochromatic_empty_home as _;

#[path = "remote_verification_machine_support/capture.rs"]
mod capture;
#[path = "remote_verification_machine_support/case_paths.rs"]
mod case_paths;
#[path = "remote_verification_machine_support/corpus.rs"]
mod corpus;
#[path = "remote_verification_machine_support/json_object.rs"]
mod json_object;
#[path = "remote_verification_machine_support/normalizer.rs"]
mod normalizer;
#[path = "recordings_that_name_the_repository_path/recording_as_read_in_this_checkout.rs"]
mod recording_as_read_in_this_checkout;
#[path = "remote_verification_machine_support/replay.rs"]
mod replay;
#[path = "remote_verification_machine_support/scratch.rs"]
mod scratch;
#[path = "remote_verification_machine_support/snapshot_probe.rs"]
mod snapshot_probe;
#[path = "remote_verification_machine_support/standin_env.rs"]
mod standin_env;
#[path = "remote_verification_machine_support/string_fields.rs"]
mod string_fields;

use serde_json::Value;

#[test]
fn remote_verification_machine_corpus_replays_every_case() {
    let corpus: Value = corpus::load_corpus();
    assert_eq!(corpus["schemaVersion"].as_u64(), Some(1));
    assert_eq!(
        corpus["captureCommit"].as_str(),
        Some("879c2d54de180254dbb6ec76b9501a296f7b9bf3")
    );
    assert_eq!(
        corpus["normalizedFields"]
            .as_array()
            .expect("normalization list")
            .len(),
        14
    );
    let cases: &Vec<Value> = corpus["cases"].as_array().expect("cases list");
    assert_eq!(cases.len(), 24);
    for case in cases {
        replay::replay_case(case);
    }
}
