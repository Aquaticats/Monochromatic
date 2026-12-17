//! What:
//!  Controls for semantic-version precedence and the chosen patch rise.
//! Why:
//!  A higher hand-written version must stay and an equal or lower one must become
//!  higher than the first parent's version.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(chooseVersionRise({ name, candidate, base })).toEqual(...);
//! ```
use super::{
    VersionRise,
    candidate_is_higher,
    compare_semver,
};
use crate::planning_version_bumps_of_dependents::dependent_version_release::{
    ReleaseBump,
    UnsupportedVersion,
};
use std::cmp::Ordering;

#[test]
fn orders_plain_release_versions_by_numeric_components() {
    assert_eq!(compare_semver("1.2.3", "1.2.4"), Some(Ordering::Less));
    assert_eq!(compare_semver("1.10.0", "1.9.9"), Some(Ordering::Greater));
    assert_eq!(compare_semver("01.0.0", "1.0.0"), None);
    assert_eq!(compare_semver("1.0", "1.0.0"), None);
    assert!(candidate_is_higher("2.0.0", "1.9.9"));
    assert!(!candidate_is_higher("1.0.0", "1.0.0"));
}

#[test]
fn orders_prereleases_below_the_release_and_ignores_build_metadata() {
    assert_eq!(compare_semver("1.0.0-alpha", "1.0.0"), Some(Ordering::Less));
    assert_eq!(
        compare_semver("1.0.0-alpha.2", "1.0.0-alpha.1"),
        Some(Ordering::Greater)
    );
    assert_eq!(
        compare_semver("1.0.0-alpha.1", "1.0.0-alpha.beta"),
        Some(Ordering::Less)
    );
    assert_eq!(
        compare_semver("1.0.0+build.1", "1.0.0+build.2"),
        Some(Ordering::Equal)
    );
}

#[test]
fn keeps_a_higher_candidate_and_rises_an_equal_or_lower_one() {
    assert_eq!(
        super::choose_version_rise("pkg", "1.1.0", "1.0.0"),
        VersionRise::Keep
    );
    assert_eq!(
        super::choose_version_rise("pkg", "1.0.0", "1.0.0"),
        VersionRise::Bump(ReleaseBump {
            from: String::from("1.0.0"),
            to: String::from("1.0.1"),
        })
    );
    assert_eq!(
        super::choose_version_rise("pkg", "1.0.1", "1.0.2"),
        VersionRise::Bump(ReleaseBump {
            from: String::from("1.0.1"),
            to: String::from("1.0.3"),
        })
    );
}

#[test]
fn reports_a_version_that_cannot_be_bumped_automatically() {
    assert_eq!(
        super::choose_version_rise("pkg", "1.0.0-alpha", "1.0.0-alpha"),
        VersionRise::Unsupported(UnsupportedVersion {
            name: String::from("pkg"),
            version: "1.0.0-alpha".encode_utf16().collect(),
        })
    );
    assert_eq!(
        super::choose_version_rise("pkg", "1.0.0", "1.0.0-alpha"),
        VersionRise::Keep
    );
}
