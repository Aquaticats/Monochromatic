//! What:
//!  Controls of reading one unit's fingerprint and deciding whether an older result is unusable.
//! Why:
//!  A missing,
//!  unreadable or incomplete JSON must copy the folder rather than leave it out.
use super::*;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};

/// A complete fingerprint JSON.
fn a_fingerprint() -> serde_json::Value {
    return serde_json::from_str(
        "{\"rustc\":1,\"features\":\"[]\",\"declared_features\":\"[]\",\"target\":2,\"profile\":3,\"path\":4,\"deps\":[],\"rustflags\":[],\"config\":5,\"compile_kind\":6}",
    )
    .expect("the fingerprint JSON");
}

/// What:
///  A complete JSON is read,
///  and a missing JSON or missing field yields nothing.
#[test]
fn a_complete_fingerprint_is_read_and_an_incomplete_one_is_not() {
    let folder: PathBuf = fixture("unit-fingerprint-read");
    std::fs::create_dir_all(folder.join("fingerprint")).expect("the fingerprint folder");
    std::fs::write(folder.join("fingerprint/lib-a"), b"").expect("the role");
    std::fs::write(
        folder.join("fingerprint/lib-a.json"),
        a_fingerprint().to_string(),
    )
    .expect("the JSON");
    let read: UnitFingerprint =
        read_unit_fingerprint(folder.as_path(), "lib-a").expect("the complete JSON");
    assert_eq!(read.rustc, 1);
    assert!(read.identity.contains("profile=3"));
    std::fs::write(folder.join("fingerprint/lib-a.json"), "{\"rustc\":1}")
        .expect("an incomplete JSON");
    assert!(read_unit_fingerprint(folder.as_path(), "lib-a").is_none());
    std::fs::remove_file(folder.join("fingerprint/lib-a.json")).expect("remove the JSON");
    assert!(read_unit_fingerprint(folder.as_path(), "lib-a").is_none());
    remove(folder.as_path());
}

/// What:
///  Only a changed rustc,
///  deps,
///  config or rustflags makes an older result unusable;
///  another identity key is another unit.
#[test]
fn only_the_four_rebuild_fields_make_an_older_result_unusable() {
    let old: UnitFingerprint = UnitFingerprint {
        identity: String::from("same"),
        rustc: 1,
        deps: serde_json::Value::Array(Vec::new()),
        config: 2,
        rustflags: serde_json::Value::Array(Vec::new()),
    };
    let mut new: UnitFingerprint = old.clone();
    assert!(!unusable_beside_newest(&old, &new));
    new.rustc = 2;
    assert!(unusable_beside_newest(&old, &new));
    new.rustc = 1;
    new.deps = serde_json::from_str("[[1]]").expect("the deps JSON");
    assert!(unusable_beside_newest(&old, &new));
    new.deps = serde_json::Value::Array(Vec::new());
    new.config = 3;
    assert!(unusable_beside_newest(&old, &new));
    new.config = 2;
    new.rustflags = serde_json::from_str("[\"--cfg=x\"]").expect("the rustflags JSON");
    assert!(unusable_beside_newest(&old, &new));
    new.rustflags = serde_json::Value::Array(Vec::new());
    new.identity = String::from("other");
    assert!(!unusable_beside_newest(&old, &new));
}
