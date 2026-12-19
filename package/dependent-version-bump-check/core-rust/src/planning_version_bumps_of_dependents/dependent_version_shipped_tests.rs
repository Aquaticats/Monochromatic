//! What:
//!  Controls for shipped-content membership over the five package kinds.
//! Why:
//!  The rule must include what `pnpm pack` ships,
//!  exclude unlisted files when a manifest has `files`,
//!  and include tracked build inputs only when the manifest names built output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(pathIsShipped({ packageDirectory, path, manifest })).toBe(true);
//! ```
use super::path_is_shipped;
use crate::planning_version_bumps_of_dependents::dependent_version_manifest_content::PackageContentFacts;

const DIRECTORY: &[u8] = b"package/module/pkg";

fn manifest(
    files: Option<Vec<&str>>,
    builds_output: bool,
) -> PackageContentFacts {
    return PackageContentFacts {
        name: String::from("pkg"),
        version: Some("1.0.0".encode_utf16().collect()),
        files: files.map(|list| {
            return list
                .iter()
                .map(|entry: &&str| return String::from(*entry))
                .collect();
        }),
        builds_output,
    };
}

fn shipped(
    path: &str,
    facts: &PackageContentFacts,
) -> bool {
    return path_is_shipped(DIRECTORY, path.as_bytes(), facts);
}

#[test]
fn a_files_list_ships_its_entries_and_always_included_files() {
    let facts: PackageContentFacts = manifest(
        Some(vec!["index.json", "example.dprint.json", "LICENSES"]),
        false,
    );
    assert!(shipped("package/module/pkg/index.json", &facts));
    assert!(shipped("package/module/pkg/LICENSE", &facts));
    assert!(shipped("package/module/pkg/LICENSES/GPL.txt", &facts));
    assert!(shipped("package/module/pkg/README.md", &facts));
    assert!(shipped("package/module/pkg/package.json", &facts));
    assert!(!shipped(
        "package/module/pkg/pnp.example.dprint.json",
        &facts
    ));
    assert!(!shipped(
        "package/module/pkg/src/index.unit.test.ts",
        &facts
    ));
}

#[test]
fn a_package_without_files_ships_every_tracked_file() {
    let facts: PackageContentFacts = manifest(None, false);
    assert!(shipped("package/module/pkg/src/index.ts", &facts));
    assert!(shipped("package/module/pkg/src/index.unit.test.ts", &facts));
    assert!(shipped("package/module/pkg/TROUBLESHOOTING.md", &facts));
}

#[test]
fn a_src_directory_listing_ships_tests_that_live_in_src() {
    let facts: PackageContentFacts = manifest(Some(vec!["dist/final", "src", "LICENSES"]), true);
    assert!(shipped("package/module/pkg/src/index.ts", &facts));
    assert!(shipped("package/module/pkg/src/index.unit.test.ts", &facts));
    assert!(shipped("package/module/pkg/src/glyphs.svg", &facts));
}

#[test]
fn a_built_output_package_counts_tracked_source_and_build_inputs_but_not_tests() {
    let facts: PackageContentFacts = manifest(Some(vec!["dist/final", "LICENSES"]), true);
    assert!(shipped("package/module/pkg/src/index.ts", &facts));
    assert!(!shipped(
        "package/module/pkg/src/index.unit.test.ts",
        &facts
    ));
    assert!(shipped("package/module/pkg/mise.toml", &facts));
    assert!(shipped(
        "package/module/pkg/rolldown.node.config.ts",
        &facts
    ));
    assert!(!shipped("package/module/pkg/doc/design.md", &facts));
    assert!(shipped("package/module/pkg/dist/final/index.mjs", &facts));
}

#[test]
fn a_glob_entry_matches_only_its_directory_level() {
    let facts: PackageContentFacts = manifest(Some(vec!["locale/*.json"]), false);
    assert!(shipped("package/module/pkg/locale/en.json", &facts));
    assert!(!shipped("package/module/pkg/locale/nested/en.json", &facts));
    assert!(!path_is_shipped(
        DIRECTORY,
        b"package/other/pkg/locale/en.json",
        &facts
    ));
}
