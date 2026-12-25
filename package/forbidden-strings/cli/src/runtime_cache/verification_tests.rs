//! What:
//!  Source revalidation,
//!  refusal and feature-export controls against disposable authoritative bytes.
//! Why:
//!  A stale or unreadable source cannot authorize publication,
//!  a cached artifact cannot let refused text load,
//!  and fuzz-only exports need executed tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Compare a stored digest with matching, changed and removed source files; execute both codec verdicts.
//! ```

/// Import the encoder a fixture plants its artifact with.
use super::envelope::encode;
/// Import the real content digest and cache location,
///  so the planted file sits where a load looks for it.
use super::path::{
    cache_location,
    current_environment,
    current_platform,
    resolve_cache_root,
    source_digest,
};
/// Import the publisher a fixture plants its artifact with.
use super::publish::publish_artifact;
/// Import the two entry points that may answer from a cached artifact,
/// the question a host asks about one,
/// and what a load may write.
use super::{
    CacheAccess,
    artifact_exists,
    compile_rules_to_cache,
    load_or_compile,
};
/// Import the real source revalidation gate,
///  not a test substitute.
use crate::rules_list::RulesEntry;
use crate::rules_snapshot::RulesSnapshot;
/// Import the matcher the planted artifact is compiled from.
use crate::runtime_matcher::RuntimeRules;

/// Writes one rules file in a fresh scratch directory and reads it as a load does.
fn fixture_snapshot(
    label: &str,
    text: &str,
) -> (RulesEntry, RulesSnapshot) {
    let directory = crate::test_scratch::scratch_root()
        .join(format!("scanner-cached-{label}-{}", std::process::id()));
    // An earlier run that had the same process number may have left the folder; a missing one is no fault
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(&directory).expect("fresh fixture");
    let path = directory.join("rules");
    std::fs::write(&path, text).expect("fixture rules");
    let entry = RulesEntry {
        path,
        optional: false,
    };
    // `from_ref` lends the one entry as a list of one, without copying it
    let snapshot = RulesSnapshot::read(std::slice::from_ref(&entry)).expect("read fixture");
    return (entry, snapshot);
}

/// Publishes,
///  under this text's digest,
///  an artifact that holds another rule:
///  it stands for what a scanner of this version from before a refusal leaves behind for the text.
fn plant_artifact(snapshot: &RulesSnapshot) {
    let compiled = RuntimeRules::compile("PLANTED_ARTIFACT_LONG\n").expect("planted rules");
    // `as_bytes` views the text as the bytes the cache key is made from
    let digest = source_digest(snapshot.text().as_bytes()).expect("digest");
    let root =
        resolve_cache_root(&current_environment(), current_platform()).expect("test cache root");
    let bytes = encode(&compiled, digest).expect("encode");
    publish_artifact(&cache_location(&root, digest), &bytes).expect("publish");
    assert!(artifact_exists(snapshot));
}

/// The control for the refusals below:
///  a load of accepted text takes the planted artifact,
///  so the planting reaches the load.
#[test]
fn a_load_of_accepted_text_takes_the_cached_artifact() {
    let (_entry, snapshot) = fixture_snapshot("accepted", "ACCEPTED_SOURCE_LONG\n");
    plant_artifact(&snapshot);
    let loaded = load_or_compile(&snapshot, CacheAccess::ReadOnly).expect("accepted text loads");
    assert_eq!(
        loaded.compiled.literal_groups()[0].bytes,
        b"PLANTED_ARTIFACT_LONG".to_vec()
    );
    assert!(loaded.warnings.is_empty());
}

/// A cached artifact does not carry refused text past its refusal,
///  through a load or through `compile-rules`.
#[test]
fn a_cached_artifact_does_not_carry_refused_text_past_its_refusal() {
    let cases = [
        (
            "spaced",
            "==> qqq-planted <==\n/PLANTED spaced/\n",
            "line 2: a plain space",
        ),
        (
            "shared",
            "==> qqq-planted <==\n/PLANTED_SHARED/\nbare-word\n",
            "line 2: a '/PATTERN/FLAGS' line",
        ),
    ];
    for (label, text, reason) in cases {
        let (entry, snapshot) = fixture_snapshot(label, text);
        plant_artifact(&snapshot);
        // `.err()` keeps the failure and drops a success, which `expect` then reports
        let load = load_or_compile(&snapshot, CacheAccess::ReadWrite)
            .err()
            .expect("the load must be refused")
            .to_string();
        assert!(load.contains(reason), "{load}");
        assert!(!load.contains("PLANTED"), "{load}");
        let eager = compile_rules_to_cache(&[entry])
            .expect_err("compile-rules must be refused")
            .to_string();
        assert!(eager.contains(reason), "{eager}");
    }
}

/// Changed and missing source files fail the publication revalidation gate.
#[test]
fn source_revalidation_rejects_changed_or_missing_bytes() {
    // PathBuf owns a private fixture pathname derived from this process, never a real rules file.
    let directory = crate::test_scratch::scratch_root().join(format!(
        "scanner-source-revalidation-{}",
        std::process::id()
    ));
    std::fs::create_dir(&directory).expect("fresh fixture");
    let path = directory.join("rules");
    std::fs::write(&path, b"ORIGINAL_FIXTURE_LONG\n").expect("original fixture");
    let snapshot = RulesSnapshot::read(&[RulesEntry {
        path: path.clone(),
        optional: false,
    }])
    .expect("read fixture");
    assert!(snapshot.still_current());
    std::fs::write(&path, b"CHANGED_FIXTURE_LONG\n").expect("changed fixture");
    assert!(!snapshot.still_current());
    std::fs::remove_file(&path).expect("remove fixture source");
    assert!(!snapshot.still_current());
    std::fs::remove_dir(&directory).expect("remove fixture directory");
}

/// An optional entry that appears after the read fails the gate,
/// and one that stays absent passes it.
#[test]
fn source_revalidation_rejects_an_optional_file_that_appears() {
    let directory = crate::test_scratch::scratch_root()
        .join(format!("scanner-source-appears-{}", std::process::id()));
    std::fs::create_dir(&directory).expect("fresh fixture");
    let required = directory.join("shared");
    let optional = directory.join("local");
    std::fs::write(&required, b"SHARED_FIXTURE_LONG\n").expect("shared fixture");
    let snapshot = RulesSnapshot::read(&[
        RulesEntry {
            path: required.clone(),
            optional: false,
        },
        RulesEntry {
            path: optional.clone(),
            optional: true,
        },
    ])
    .expect("read fixture");
    assert!(snapshot.still_current());
    std::fs::write(&optional, b"LOCAL_FIXTURE_LONG\n").expect("local fixture");
    assert!(!snapshot.still_current());
    std::fs::remove_file(&optional).expect("remove local");
    std::fs::remove_file(&required).expect("remove shared");
    std::fs::remove_dir(&directory).expect("remove fixture directory");
}

/// Fuzz exports must both accept a real artifact and reject malformed or source-mismatched bytes.
#[cfg(feature = "fuzzing")]
#[test]
fn exported_fuzz_codec_has_positive_and_negative_controls() {
    let source = b"CODEC_FIXTURE_LONG\n";
    let digest = source_digest(source).expect("fixture digest");
    let compiled = crate::runtime_matcher::RuntimeRules::compile("CODEC_FIXTURE_LONG\n")
        .expect("fixture rules");
    let bytes = super::envelope::encode(&compiled, digest).expect("fixture artifact");
    assert!(super::decode_artifact_for_fuzzing(&bytes, source));
    assert!(!super::decode_artifact_for_fuzzing(b"invalid", source));
    assert!(!super::decode_artifact_for_fuzzing(
        &bytes,
        b"CHANGED_FIXTURE_LONG\n"
    ));
    assert!(crate::fuzz_api::load_from_text("FUZZ_FIXTURE_LONG\n").is_ok());
    assert!(crate::fuzz_api::load_from_text("").is_err());
    assert!(crate::fuzz_api::scanner_from_text_for_fuzzing("FUZZ_FIXTURE_LONG\n").is_ok());
    assert!(crate::fuzz_api::scanner_from_text_for_fuzzing("/PRIVATE_PATTERN_LONG/g\n").is_err());
}
