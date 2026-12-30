//! What:
//!  Unit checks of the manifest comparison that leaves out outside library version requirements.
//! Why:
//!  Only a version requirement of an outside library is ignored,
//!  while every other manifest change still counts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compareManifests(fromText, toText);
//! ```

/// Import the comparison under test and its answer type.
use super::{
    ManifestComparison,
    compare_manifests,
};

/// The base manifest whose dependencies are outside libraries.
const BASE_MANIFEST: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\"] }\nserde = \">=1.0.157\"\n\n[workspace.dependencies]\nlibc = \">=0.2.192\"\n";

/// A manifest that differs only in outside library version requirements is the same.
#[test]
fn only_outside_library_version_requirements_are_left_out() {
    let changed: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \">=1.55.1\", features = [\"rt\"] }\nserde = \">=1.0.158\"\n\n[workspace.dependencies]\nlibc = \">=0.2.193\"\n";
    let comparison: ManifestComparison =
        compare_manifests(BASE_MANIFEST, changed).expect("both manifests parse");
    assert!(comparison.same_except_outside_library_versions);
    assert_eq!(
        comparison.ignored_version_requirements,
        ["libc", "serde", "tokio"]
    );
}

/// A version requirement in a target dependency table is left out too.
#[test]
fn a_target_dependency_version_requirement_is_left_out() {
    let from: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\n\n[target.'cfg(unix)'.dependencies]\nlibc = \">=0.2.192\"\n";
    let to: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\n\n[target.'cfg(unix)'.dependencies]\nlibc = \">=0.2.193\"\n";
    let comparison: ManifestComparison = compare_manifests(from, to).expect("both manifests parse");
    assert!(comparison.same_except_outside_library_versions);
    assert_eq!(comparison.ignored_version_requirements, ["libc"]);
}

/// A feature added to an outside library still counts as a change.
#[test]
fn a_feature_added_still_counts() {
    let changed: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\", \"sync\"] }\nserde = \">=1.0.157\"\n\n[workspace.dependencies]\nlibc = \">=0.2.192\"\n";
    let comparison: ManifestComparison =
        compare_manifests(BASE_MANIFEST, changed).expect("both manifests parse");
    assert!(!comparison.same_except_outside_library_versions);
}

/// A change to default-features still counts.
#[test]
fn a_default_features_change_still_counts() {
    let from: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\n\n[dependencies]\nsysinfo = { version = \">=0.40.5\", default-features = false }\n";
    let to: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\n\n[dependencies]\nsysinfo = { version = \">=0.40.5\", default-features = true }\n";
    let comparison: ManifestComparison = compare_manifests(from, to).expect("both manifests parse");
    assert!(!comparison.same_except_outside_library_versions);
}

/// Adding or removing a dependency still counts.
#[test]
fn an_added_or_removed_dependency_still_counts() {
    let added: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\"] }\nserde = \">=1.0.157\"\n\n[workspace.dependencies]\nlibc = \">=0.2.192\"\nclap = \">=4.6.10\"\n";
    let added_comparison: ManifestComparison =
        compare_manifests(BASE_MANIFEST, added).expect("both manifests parse");
    assert!(!added_comparison.same_except_outside_library_versions);
    let removed: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\"] }\n\n[workspace.dependencies]\nlibc = \">=0.2.192\"\n";
    let removed_comparison: ManifestComparison =
        compare_manifests(BASE_MANIFEST, removed).expect("both manifests parse");
    assert!(!removed_comparison.same_except_outside_library_versions);
}

/// Replacing an outside library with a path dependency still counts.
#[test]
fn a_path_dependency_still_counts() {
    let changed: &str = "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { path = \"../../other/core-rust\", version = \">=1.55.0\", features = [\"rt\"] }\nserde = \">=1.0.157\"\n\n[workspace.dependencies]\nlibc = \">=0.2.192\"\n";
    let comparison: ManifestComparison =
        compare_manifests(BASE_MANIFEST, changed).expect("both manifests parse");
    assert!(!comparison.same_except_outside_library_versions);
}

/// A profile,
/// lint table,
/// edition or build script change still counts.
#[test]
fn a_profile_lint_edition_or_build_script_change_still_counts() {
    let changes: [&str; 4] = [
        "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2024\"\nbuild = \"build.rs\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\"] }\nserde = \">=1.0.157\"\n\n[workspace.dependencies]\nlibc = \">=0.2.192\"\n",
        "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\"] }\nserde = \">=1.0.157\"\n\n[workspace.dependencies]\nlibc = \">=0.2.192\"\n",
        "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\"] }\nserde = \">=1.0.157\"\n\n[lints.clippy]\ncomplexity = \"deny\"\n\n[workspace.dependencies]\nlibc = \">=0.2.192\"\n",
        "[package]\nname = \"used\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\ntokio = { version = \">=1.55.0\", features = [\"rt\"] }\nserde = \">=1.0.157\"\n\n[workspace.dependencies]\nlibc = \">=0.2.192\"\n\n[profile.dev]\nopt-level = 1\n",
    ];
    for changed in changes {
        let comparison: ManifestComparison =
            compare_manifests(BASE_MANIFEST, changed).expect("both manifests parse");
        assert!(
            !comparison.same_except_outside_library_versions,
            "{changed}"
        );
    }
}

/// A manifest that is not TOML is refused.
#[test]
fn a_manifest_that_is_not_toml_is_refused() {
    let refusal: String = compare_manifests(BASE_MANIFEST, "[dependencies\ntokio = \"1\"\n")
        .expect_err("the broken manifest is refused");
    assert!(refusal.contains("not TOML"), "{refusal}");
}
