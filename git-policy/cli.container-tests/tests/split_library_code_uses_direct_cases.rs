//! What:
//!  Direct Rust controls for the split library code use public surface and rejections.
//! Why:
//!  These cover the facade exports,
//!  the mutable count helper and typed rejection of unknown spellings beyond the corpus cases.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(() => decode('unknown')).toThrow();
//! ```

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::split_library_code_uses::{
    CountsByBeginning,
    LIBRARY_PATH_BEGINNINGS,
    LibraryPathBeginning,
    Use,
    beginning_label_of,
    counted_by,
    crate_paths_in,
    no_paths_counted,
    total_of,
};
use std::collections::BTreeSet;

#[test]
fn split_library_code_uses_public_facade_reexports_every_operation() {
    assert_eq!(LIBRARY_PATH_BEGINNINGS.len(), 5);
    assert_eq!(
        beginning_label_of(LibraryPathBeginning::ManifestEntry),
        "a manifest entry::"
    );
    // The empty counts a fresh reading starts from.
    let counts: CountsByBeginning = no_paths_counted();
    assert_eq!(total_of(&counts), 0);
    assert_eq!(
        counted_by(&counts),
        "crate::0, super::0, self::0, a crate name::0"
    );
    // A path holding crate text preceded by a name character is not a path.
    let texts: Vec<String> = vec!["a".to_string()];
    assert!(crate_paths_in("my_monochromatic_a::x;", texts.as_slice()).is_empty());
    // A valid written crate name at the text start is read.
    let found = crate_paths_in("monochromatic_a::x;", texts.as_slice());
    assert_eq!(found.len(), 1);
}

#[test]
fn split_library_code_uses_count_add_and_count_cover_every_beginning() {
    // The counts each beginning receives.
    let amount: usize = 2;
    let mut counts: CountsByBeginning = no_paths_counted();
    let additions: [(LibraryPathBeginning, usize); 5] = [
        (LibraryPathBeginning::Crate, amount),
        (LibraryPathBeginning::Super, amount + 1),
        (LibraryPathBeginning::ThisModule, amount + 2),
        (LibraryPathBeginning::CrateName, amount + 3),
        (LibraryPathBeginning::ManifestEntry, amount + 4),
    ];
    for (beginning, value) in additions {
        counts.add(beginning, value);
        assert_eq!(counts.count(beginning), value);
    }
    assert_eq!(total_of(&counts), 2 + 3 + 4 + 5 + 6);
    assert_eq!(
        counted_by(&counts),
        "crate::2, super::3, self::4, a crate name::5, a manifest entry::6"
    );
}

#[test]
fn split_library_code_uses_rejects_unknown_enum_spellings() {
    assert!(serde_json::from_str::<LibraryPathBeginning>("\"unknown\"").is_err());
    assert!(serde_json::from_str::<LibraryPathBeginning>("\"crateName\"").is_ok());
    assert!(serde_json::from_str::<Use>("\"sideways\"").is_err());
    assert_eq!(
        serde_json::from_str::<Use>("\"unplaced\"").expect("use spelling is valid"),
        Use::Unplaced
    );
}

#[test]
fn split_library_code_uses_lifted_crate_requires_all_three_sets() {
    assert!(
        serde_json::from_str::<git_policy_cli_container_tests::split_library_code_uses::LiftedCrate>(
            "{\"chains\":[],\"items\":[]}"
        )
        .is_err()
    );
    // An empty lifted crate record is valid and holds three empty sets.
    let record: git_policy_cli_container_tests::split_library_code_uses::LiftedCrate =
        serde_json::from_str("{\"chains\":[],\"items\":[],\"programRoots\":[]}")
            .expect("empty lifted crate record is valid");
    assert_eq!(record.chains, BTreeSet::new());
    assert_eq!(record.items, BTreeSet::new());
    assert_eq!(record.program_roots, BTreeSet::new());
}
