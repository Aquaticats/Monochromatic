//! What:
//!  Controls of which unit folders a filling leaves out:
//!  same unit key with changed rustc/deps/config/rustflags is left out,
//!  another mode,
//!  feature set,
//!  target kind or missing fingerprint stays,
//!  and a removed package or version stays out.
use super::*;
use crate::repairing_installed_packages::package_repair_prewarm_job_lock_packages::{
    LockPackages,
    packages_in_lock,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};

/// Write one unit folder with a complete fingerprint JSON and dep-info version.
fn a_unit(
    source: &Path,
    profile: &str,
    package: &str,
    hash: &str,
    role: &str,
    version: &str,
    fingerprint: serde_json::Value,
) {
    let folder: PathBuf = source.join(profile).join("build").join(package).join(hash);
    std::fs::create_dir_all(folder.join("fingerprint")).expect("the fingerprint folder");
    std::fs::create_dir_all(folder.join("out")).expect("the output folder");
    std::fs::write(folder.join("fingerprint").join(role), b"").expect("the fingerprint role");
    std::fs::write(
        folder.join("fingerprint").join(format!("{role}.json")),
        fingerprint.to_string(),
    )
    .expect("the fingerprint JSON");
    std::fs::write(
        folder.join("out").join(format!("{package}-{hash}.d")),
        format!(
            "/out.d: /registry/src/index.crates.io-1949cf8c6b5b557f/{package}-{version}/src/lib.rs\n"
        ),
    )
    .expect("the dep-info file");
}

/// One fingerprint JSON with every field the filter reads.
fn a_fingerprint(
    target: u64,
    profile: u64,
    features: &str,
    compile_kind: u64,
    rustc: u64,
    deps: serde_json::Value,
    config: u64,
    rustflags: serde_json::Value,
) -> serde_json::Value {
    let text: String = format!(
        "{{\"rustc\":{rustc},\"features\":{features:?},\"declared_features\":\"[\\\"default\\\"]\",\"target\":{target},\"profile\":{profile},\"path\":7,\"deps\":{deps},\"rustflags\":{rustflags},\"config\":{config},\"compile_kind\":{compile_kind}}}"
    );
    return serde_json::from_str(text.as_str()).expect("the fingerprint JSON");
}

/// The lock the controls ask about.
fn a_lock() -> LockPackages {
    let text: &str = "version = 3\n\n[[package]]\nname = \"library\"\nversion = \"1.0.0\"\n\n[[package]]\nname = \"library\"\nversion = \"2.0.0\"\n\n[[package]]\nname = \"other\"\nversion = \"9.0.0\"\n";
    return packages_in_lock(text);
}

/// Create a source folder with the debug profile lock.
fn a_source(name: &str) -> PathBuf {
    let source: PathBuf = fixture(name);
    std::fs::create_dir_all(source.join("debug")).expect("the profile folder");
    std::fs::write(source.join("debug/.cargo-build-lock"), b"").expect("the profile lock");
    return source;
}

/// What:
///  An older result of the same unit with another rustc,
///  deps,
///  config or rustflags stays out;
///  a different feature set,
///  compile mode or target kind is another unit and stays.
#[test]
fn only_a_changed_rustc_deps_config_or_rustflags_leaves_the_older_result_out() {
    let source: PathBuf = a_source("unit-key-fields");
    let empty: serde_json::Value = serde_json::Value::Array(Vec::new());
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "oldrustc",
        "lib-library",
        "1.0.0",
        a_fingerprint(1, 2, "[\"a\"]", 0, 10, empty.clone(), 4, empty.clone()),
    );
    std::thread::sleep(std::time::Duration::from_millis(10));
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "newrustc",
        "lib-library",
        "1.0.0",
        a_fingerprint(1, 2, "[\"a\"]", 0, 11, empty.clone(), 4, empty.clone()),
    );
    std::thread::sleep(std::time::Duration::from_millis(10));
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "otherfeatures",
        "lib-library",
        "1.0.0",
        a_fingerprint(
            1,
            2,
            "[\"a\",\"b\"]",
            0,
            10,
            empty.clone(),
            4,
            empty.clone(),
        ),
    );
    std::thread::sleep(std::time::Duration::from_millis(10));
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "otherprofile",
        "lib-library",
        "1.0.0",
        a_fingerprint(1, 9, "[\"a\"]", 0, 10, empty.clone(), 4, empty.clone()),
    );
    std::thread::sleep(std::time::Duration::from_millis(10));
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "otherkind",
        "lib-library",
        "1.0.0",
        a_fingerprint(1, 2, "[\"a\"]", 3, 10, empty.clone(), 4, empty.clone()),
    );
    let stale: BTreeSet<PathBuf> =
        stale_unit_folders(source.as_path(), &BTreeSet::new(), &a_lock());
    assert_eq!(
        stale,
        BTreeSet::from([PathBuf::from("debug/build/library/oldrustc")])
    );
    remove(source.as_path());
}

/// What:
///  Older results whose deps or rustflags changed stay out,
///  while a folder with a missing or incomplete fingerprint is copied.
#[test]
fn changed_deps_or_flags_are_left_out_and_a_missing_fingerprint_is_copied() {
    let source: PathBuf = a_source("unit-key-deps-incomplete");
    let empty: serde_json::Value = serde_json::Value::Array(Vec::new());
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "olddeps",
        "lib-library",
        "2.0.0",
        a_fingerprint(
            1,
            2,
            "[]",
            0,
            10,
            serde_json::from_str("[[1,\"a\"]]").expect("deps JSON"),
            4,
            empty.clone(),
        ),
    );
    std::thread::sleep(std::time::Duration::from_millis(10));
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "newdeps",
        "lib-library",
        "2.0.0",
        a_fingerprint(
            1,
            2,
            "[]",
            0,
            10,
            serde_json::from_str("[[2,\"b\"]]").expect("deps JSON"),
            4,
            empty.clone(),
        ),
    );
    std::thread::sleep(std::time::Duration::from_millis(10));
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "oldflags",
        "lib-library",
        "2.0.0",
        a_fingerprint(
            1,
            3,
            "[]",
            0,
            10,
            serde_json::from_str("[[2,\"b\"]]").expect("deps JSON"),
            4,
            empty.clone(),
        ),
    );
    std::thread::sleep(std::time::Duration::from_millis(10));
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "newflags",
        "lib-library",
        "2.0.0",
        a_fingerprint(
            1,
            3,
            "[]",
            0,
            10,
            serde_json::from_str("[[2,\"b\"]]").expect("deps JSON"),
            4,
            serde_json::from_str("[\"--cfg=two\"]").expect("rustflags JSON"),
        ),
    );
    let incomplete: PathBuf = source.join("debug/build/library/incomplete");
    std::fs::create_dir_all(incomplete.join("fingerprint")).expect("the fingerprint folder");
    std::fs::write(incomplete.join("fingerprint/lib-library"), b"").expect("the role");
    std::fs::write(
        incomplete.join("fingerprint/lib-library.json"),
        "{\"rustc\":1}",
    )
    .expect("an incomplete fingerprint");
    let stale: BTreeSet<PathBuf> =
        stale_unit_folders(source.as_path(), &BTreeSet::new(), &a_lock());
    assert_eq!(
        stale,
        BTreeSet::from([
            PathBuf::from("debug/build/library/olddeps"),
            PathBuf::from("debug/build/library/oldflags"),
        ])
    );
    remove(source.as_path());
}

/// What:
///  A removed package or a package version absent from the lock stays out,
///  and both versions the lock names are kept.
#[test]
fn the_lock_leaves_out_removed_packages_and_versions() {
    let source: PathBuf = a_source("unit-key-lock");
    let empty: serde_json::Value = serde_json::Value::Array(Vec::new());
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "goneversion",
        "lib-library",
        "0.9.0",
        a_fingerprint(1, 2, "[]", 0, 10, empty.clone(), 4, empty.clone()),
    );
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "one",
        "lib-library",
        "1.0.0",
        a_fingerprint(1, 2, "[]", 0, 10, empty.clone(), 4, empty.clone()),
    );
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "two",
        "lib-library",
        "2.0.0",
        a_fingerprint(1, 2, "[]", 0, 10, empty.clone(), 4, empty.clone()),
    );
    let stale: BTreeSet<PathBuf> =
        stale_unit_folders(source.as_path(), &BTreeSet::new(), &a_lock());
    assert_eq!(
        stale,
        BTreeSet::from([PathBuf::from("debug/build/library/goneversion")])
    );
    remove(source.as_path());
}
