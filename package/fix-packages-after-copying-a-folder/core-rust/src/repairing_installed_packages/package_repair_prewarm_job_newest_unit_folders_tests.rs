//! What:
//!  Controls of which unit folders a filling keeps:
//!  only the newest result of one unit,
//!  only the package versions the current lock names,
//!  and both versions when the lock names both.
//! Why:
//!  A source build directory holds many old hash folders beside the newest,
//!  and a filter that copied them all made every filling grow by the hour.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(staleUnitFolders(source, new Set(), lock)).toEqual(new Set([oldHash]));
//! ```

use super::*;
use crate::repairing_installed_packages::package_repair_prewarm_job_lock_packages::{
    LockPackages,
    packages_in_lock,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};

/// Write one unit folder with a fingerprint role and a dep-info version.
fn a_unit(
    source: &Path,
    profile: &str,
    package: &str,
    hash: &str,
    role: &str,
    version: &str,
) {
    let folder: PathBuf = source.join(profile).join("build").join(package).join(hash);
    std::fs::create_dir_all(folder.join("fingerprint")).expect("the fingerprint folder");
    std::fs::create_dir_all(folder.join("out")).expect("the output folder");
    std::fs::write(folder.join("fingerprint").join(role), b"").expect("the fingerprint role");
    std::fs::write(
        folder.join("out").join(format!("{package}-{hash}.d")),
        format!(
            "/out.d: /registry/src/index.crates.io-1949cf8c6b5b557f/{package}-{version}/src/lib.rs\n"
        ),
    )
    .expect("the dep-info file");
}

/// A lock naming the three versions the controls ask about.
fn a_lock() -> LockPackages {
    let text: &str = "version = 3\n\n[[package]]\nname = \"library\"\nversion = \"1.0.0\"\n\n[[package]]\nname = \"library\"\nversion = \"2.0.0\"\n\n[[package]]\nname = \"other\"\nversion = \"9.0.0\"\n";
    return packages_in_lock(text);
}

/// What:
///  Two results of one unit leave the older hash folder out,
///  and a hash folder whose package version the lock no longer names is left out too.
#[test]
fn only_the_newest_result_of_each_unit_the_lock_names_is_kept() {
    let source: PathBuf = fixture("newest-unit-folds");
    std::fs::create_dir_all(source.join("debug")).expect("the profile folder");
    std::fs::write(source.join("debug/.cargo-build-lock"), b"").expect("the profile lock");
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "oldhash",
        "lib-library",
        "1.0.0",
    );
    std::thread::sleep(std::time::Duration::from_millis(20));
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "newhash",
        "lib-library",
        "2.0.0",
    );
    std::thread::sleep(std::time::Duration::from_millis(20));
    a_unit(
        source.as_path(),
        "debug",
        "library",
        "gonehash",
        "lib-library",
        "0.9.0",
    );
    let stale: BTreeSet<PathBuf> =
        stale_unit_folders(source.as_path(), &BTreeSet::new(), &a_lock());
    assert_eq!(
        stale,
        BTreeSet::from([
            PathBuf::from("debug/build/library/gonehash"),
            PathBuf::from("debug/build/library/oldhash"),
        ])
    );
    let left_out: crate::repairing_installed_packages::package_repair_prewarm_job_what_the_clone_leaves_out::WhatTheCloneLeavesOut =
        crate::repairing_installed_packages::package_repair_prewarm_job_what_the_clone_leaves_out::WhatTheCloneLeavesOut {
            local_packages: BTreeSet::new(),
            packages_in_the_lock: a_lock().names,
            has_a_lock: true,
            stale_unit_folders: stale,
        };
    assert!(left_out.leaves_out(source.as_path(), Path::new("debug/build/library/oldhash")));
    assert!(!left_out.leaves_out(source.as_path(), Path::new("debug/build/library/newhash")));
    assert!(left_out.leaves_out(source.as_path(), Path::new("debug/build/library/gonehash")));
    assert!(left_out.leaves_out(source.as_path(), Path::new("debug/build/removed")));
    remove(source.as_path());
}

/// What:
///  When the lock names two versions of one package,
///  a result of each version is kept.
/// Why:
///  Cargo can build both versions into one profile,
///  and dropping one would make the new worktree compile it again.
#[test]
fn both_versions_the_lock_names_are_kept() {
    let source: PathBuf = fixture("newest-unit-two-versions");
    std::fs::create_dir_all(source.join("release")).expect("the profile folder");
    std::fs::write(source.join("release/.cargo-build-lock"), b"").expect("the profile lock");
    a_unit(
        source.as_path(),
        "release",
        "library",
        "hashone",
        "lib-library",
        "1.0.0",
    );
    a_unit(
        source.as_path(),
        "release",
        "library",
        "hashtwo",
        "lib-library",
        "2.0.0",
    );
    let stale: BTreeSet<PathBuf> =
        stale_unit_folders(source.as_path(), &BTreeSet::new(), &a_lock());
    assert!(
        stale.is_empty(),
        "both versions the lock names stay: {stale:?}"
    );
    remove(source.as_path());
}
