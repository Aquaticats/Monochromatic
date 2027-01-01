//! What:
//! Tests for the workspace catalog reader:
//! catalogue entries,
//! override names,
//! package patterns,
//! and the missing-entry finding it adds to a manifest check.
//! Why:
//! A catalog reference is only as good as the list it names,
//! and the rule must judge only manifests the workspace patterns select.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(WorkspaceCatalog.fromYaml(bytes).hasEntry('default', 'zod')).toBe(true);
//! ```

/// Imports the reader,
/// its default catalog name and the manifest checks under test.
use super::{
    DEFAULT_CATALOG_NAME,
    WorkspaceCatalog,
};
/// Imports the manifest checks and the finding kind.
use crate::{
    FindingKind,
    check_manifest,
    check_manifest_bytes,
};

/// A workspace text with default and named catalogs,
/// overrides and two package patterns.
const WORKSPACE: &[u8] = br#"packages:
  - 'package/*/*'
  - 'package/ssg/example.org/serve'
catalog:
  'zod': '>=4.6.7'
catalogs:
  legacy:
    'react': '^18.0.0'
overrides:
  'fast-xml-parser': '>=5.7.0'
"#;

/// Reads `WORKSPACE` and fails the test with the reason it could not be read.
fn workspace() -> WorkspaceCatalog {
    let parsed: Result<WorkspaceCatalog, String> = WorkspaceCatalog::from_yaml(WORKSPACE);
    return match parsed {
        Ok(found) => found,
        Err(reason) => panic!("workspace should parse: {reason}"),
    };
}

/// Default and named catalog entries are looked up in their own catalog only.
#[test]
fn reads_default_and_named_catalog_entries() {
    let catalog = workspace();
    assert_eq!(DEFAULT_CATALOG_NAME, "default");
    assert!(catalog.has_entry("default", "zod"));
    assert!(!catalog.has_entry("default", "react"));
    assert!(catalog.has_entry("legacy", "react"));
    assert!(!catalog.has_entry("legacy", "zod"));
    assert!(!catalog.has_entry("absent", "zod"));
}

/// Override keys name a target package,
/// whatever their parent,
/// range or dependency type.
#[test]
fn reads_override_target_names() {
    let text = b"catalog:\n  'zod': '>=4.6.7'\noverrides:\n  'fast-xml-parser': '>=5.7.0'\n  'jspdf>canvg': '-'\n  'react-dom>react:peer': '^18.0.0'\n  '@scope/pkg@^1': '>=1.0.0'\n  'leaf@': '1.0.0'\n";
    let catalog: WorkspaceCatalog = WorkspaceCatalog::from_yaml(text).expect("workspace");
    assert!(catalog.has_override_for("fast-xml-parser"));
    assert!(catalog.has_override_for("canvg"));
    assert!(catalog.has_override_for("react"));
    assert!(catalog.has_override_for("@scope/pkg"));
    assert!(catalog.has_override_for("leaf"));
    assert!(!catalog.has_override_for("zod"));
}

/// The root manifest is always a member,
/// and the package patterns select the other workspace packages.
#[test]
fn reads_the_workspace_membership() {
    let catalog = workspace();
    assert!(catalog.is_member("package.json"));
    assert!(catalog.is_member("package/example/cli/package.json"));
    assert!(catalog.is_member("package/ssg/example.org/serve/package.json"));
    assert!(!catalog.is_member("package-paused/webapp-search/exa-search/package.json"));
    assert!(!catalog.is_member("package/only-one/package.json"));
    assert!(!catalog.is_member("package/example/cli/other.json"));
}

/// A negated pattern removes a directory the earlier positive pattern selected.
#[test]
fn a_negated_pattern_excludes_a_selected_directory() {
    let text =
        b"packages:\n  - 'package/*/*'\n  - '!package/legacy/*'\ncatalog:\n  'zod': '>=4.6.7'\n";
    let catalog: WorkspaceCatalog = WorkspaceCatalog::from_yaml(text).expect("workspace");
    assert!(catalog.is_member("package/ok/one/package.json"));
    assert!(!catalog.is_member("package/legacy/old/package.json"));
}

/// A workspace without a `packages` block has only the root package as its member.
#[test]
fn a_missing_packages_block_selects_only_the_root() {
    let catalog: WorkspaceCatalog =
        WorkspaceCatalog::from_yaml(b"catalog:\n  'zod': '>=4.6.7'\n").expect("workspace");
    assert!(catalog.is_member("package.json"));
    assert!(!catalog.is_member("package/example/cli/package.json"));
}

/// A catalog reference to a missing entry is a finding naming the manifest,
/// package,
/// catalog and override.
#[test]
fn a_missing_entry_names_manifest_package_catalog_and_override() {
    let catalog = workspace();
    let findings = check_manifest_bytes(
        "package/example/cli/package.json",
        br#"{"dependencies":{"fast-xml-parser":"catalog:"}}"#,
        Some(&catalog),
    );
    assert_eq!(findings.len(), 1);
    let finding = &findings[0];
    assert_eq!(finding.kind, FindingKind::MissingCatalogEntry);
    assert_eq!(finding.kind.as_str(), "missing-catalog-entry");
    assert_eq!(finding.path, "package/example/cli/package.json");
    assert_eq!(finding.section.as_deref(), Some("dependencies"));
    assert_eq!(finding.name.as_deref(), Some("fast-xml-parser"));
    assert_eq!(finding.catalog.as_deref(), Some("default"));
    assert!(finding.overridden);
    let text = format!("{finding}");
    assert!(text.contains("package/example/cli/package.json"), "{text}");
    assert!(text.contains("fast-xml-parser"), "{text}");
    assert!(text.contains("catalog 'default'"), "{text}");
    assert!(text.contains("overrides"), "{text}");
    assert!(text.contains("not a catalog entry"), "{text}");
}

/// A named catalog reference is looked up in its named catalog and names it.
#[test]
fn a_missing_named_entry_names_its_catalog_without_an_override_clause() {
    let catalog = workspace();
    let findings = check_manifest_bytes(
        "package/a/b/package.json",
        br#"{"dependencies":{"zod":"catalog:legacy"}}"#,
        Some(&catalog),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].kind, FindingKind::MissingCatalogEntry);
    assert_eq!(findings[0].catalog.as_deref(), Some("legacy"));
    assert!(!findings[0].overridden);
    let text = format!("{}", findings[0]);
    assert!(text.contains("catalog 'legacy'"), "{text}");
    assert!(text.contains("catalogs.legacy"), "{text}");
    assert!(!text.contains("overrides"), "{text}");
}

/// Existing entries in either catalog pass,
/// and a manifest outside the package patterns is not judged.
#[test]
fn an_existing_entry_passes_and_an_outside_manifest_is_not_judged() {
    let catalog = workspace();
    assert!(
        check_manifest_bytes(
            "package/a/b/package.json",
            br#"{"dependencies":{"zod":"catalog:","react":"catalog:legacy"}}"#,
            Some(&catalog),
        )
        .is_empty()
    );
    assert!(
        check_manifest(
            "package-paused/webapp-search/exa-search/package.json",
            br#"{"dependencies":{"tsdown":"catalog:"}}"#,
            Some(&catalog),
        )
        .is_empty()
    );
}

/// The workspace root manifest is judged,
/// and its present entry passes while a missing one is refused.
#[test]
fn the_root_manifest_is_judged() {
    let catalog = workspace();
    assert!(
        check_manifest(
            "package.json",
            br#"{"dependencies":{"zod":"catalog:"}}"#,
            Some(&catalog),
        )
        .is_empty()
    );
    let findings = check_manifest(
        "package.json",
        br#"{"dependencies":{"missing":"catalog:"}}"#,
        Some(&catalog),
    );
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].kind, FindingKind::MissingCatalogEntry);
}

/// Without a workspace file only the syntax rule judges a manifest.
#[test]
fn without_a_workspace_a_catalog_reference_passes_the_syntax_check() {
    assert!(
        check_manifest_bytes(
            "package/example/cli/package.json",
            br#"{"dependencies":{"missing":"catalog:"}}"#,
            None,
        )
        .is_empty()
    );
}

/// A workspace file this crate cannot read is refused by reason instead of passing silently.
#[test]
fn refuses_a_workspace_that_is_not_readable() {
    assert!(
        WorkspaceCatalog::from_yaml(&[0xFF, 0xFE])
            .expect_err("not UTF-8")
            .contains("UTF-8")
    );
    assert!(
        WorkspaceCatalog::from_yaml(b"catalog: []\n")
            .expect_err("catalog is not a mapping")
            .contains("`catalog` is not a mapping")
    );
    assert!(
        WorkspaceCatalog::from_yaml(b"catalog:\n  a: '1'\npackages: nope\n")
            .expect_err("packages is not a list")
            .contains("`packages` is not a list")
    );
    assert!(
        WorkspaceCatalog::from_yaml(b"catalog:\n  a: '1'\npackages:\n  - 1\n")
            .expect_err("pattern is not a string")
            .contains("not a string")
    );
    assert!(
        WorkspaceCatalog::from_yaml(b"- a\n")
            .expect_err("root is not a mapping")
            .contains("root is not a mapping")
    );
}
