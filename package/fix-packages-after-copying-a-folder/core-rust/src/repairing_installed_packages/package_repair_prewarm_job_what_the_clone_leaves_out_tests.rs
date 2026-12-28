//! What:
//!  Controls of the two decisions of what a filling does not clone:
//!  which folders,
//!  and which packages are local.
//! Why:
//!  A folder left out by mistake is a library compiled again,
//!  so the names that must stay are held beside those that must go.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(leftOut.leavesOut(source, 'debug/build/own')).toBe(true);
//! ```

use super::*;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};

/// Only a folder of a profile is judged,
/// at whatever depth Cargo made the profile.
#[test]
fn folders_are_left_out_only_inside_a_folder_cargo_marked_as_a_profile() {
    let source: PathBuf = fixture("clone-leaves-out-profiles");
    for (profile, lock) in PROFILES.iter().zip(PROFILE_LOCKS.iter().cycle()) {
        std::fs::create_dir_all(source.join(profile)).expect("the profile folder");
        std::fs::write(source.join(profile).join(lock), b"").expect("Cargo's lock");
    }
    // A package named like the folder of incremental state: its package folder is judged as a package's.
    let left_out: WhatTheCloneLeavesOut = WhatTheCloneLeavesOut {
        local_packages: BTreeSet::from([String::from("own")]),
        ..WhatTheCloneLeavesOut::default()
    };
    let asked = |relative: String| {
        return left_out.leaves_out(source.as_path(), Path::new(relative.as_str()));
    };
    for profile in PROFILES {
        assert!(asked(format!("{profile}/incremental")), "{profile}");
        assert!(asked(format!("{profile}/build/own")), "{profile}");
        assert!(
            !asked(format!("{profile}/build/registry_library")),
            "{profile}"
        );
        assert!(
            !asked(format!("{profile}/build/incremental")),
            "a registry package of that name ({profile})"
        );
        assert!(!asked(format!("{profile}/build")), "{profile}");
        assert!(!asked(format!("{profile}/own")), "{profile}");
        assert!(
            !asked(format!(
                "{profile}/build/registry_library/hash/out/incremental"
            )),
            "{profile}"
        );
        assert!(
            !asked(format!("{profile}/build/registry_library/own")),
            "{profile}"
        );
    }
    // No lock, no profile: a layout this filter does not know is cloned whole.
    assert!(!asked(String::from("elsewhere/incremental")));
    assert!(!asked(String::from("elsewhere/build/own")));
    assert!(!asked(String::from("incremental")));
    remove(source.as_path());
}

/// The profile folders Cargo makes:
/// the two built in,
/// one of another name,
/// and each below a target triple.
const PROFILES: [&str; 4] = ["debug", "release", "mine", "x86_64-unknown-linux-gnu/mine"];

/// A package without a source is local,
/// unless a package with a source bears its name too.
#[test]
fn a_local_package_that_shares_its_name_with_a_registry_library_keeps_its_folder() {
    let answer: &str = r#"{"packages":[
        {"name":"own","source":null},
        {"name":"beside","source":null},
        {"name":"shared","source":null},
        {"name":"shared","source":"registry+https://github.com/rust-lang/crates.io-index"},
        {"name":"library","source":"registry+https://github.com/rust-lang/crates.io-index"}
    ]}"#;
    assert_eq!(
        path_package_names(answer),
        Ok(BTreeSet::from([
            String::from("beside"),
            String::from("own")
        ]))
    );
    assert!(path_package_names("not an answer").is_err());
    assert!(path_package_names("{}").is_err());
}
