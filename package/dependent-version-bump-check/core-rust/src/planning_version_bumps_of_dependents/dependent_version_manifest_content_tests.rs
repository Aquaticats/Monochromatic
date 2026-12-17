//! What:
//!  Controls for reading a manifest's shipped-content fields.
//! Why:
//!  `files` and built output entries decide which tracked paths count.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(readPackageContentFacts(path, text)).toEqual({ name, version, files, buildsOutput });
//! ```
use super::{
    PackageContentFacts,
    read_package_content_facts,
};
use crate::planning_version_bumps_of_dependents::dependent_version_content::WhatMakesAPolicyCheckIncomplete;
use crate::planning_version_bumps_of_dependents::dependent_version_manifest::shape;

const PATH: &[u8] = b"package/module/a/package.json";

fn units(text: &str) -> Vec<u16> {
    return text.encode_utf16().collect();
}

#[test]
fn reads_files_versions_and_built_output_entries() {
    let facts: PackageContentFacts = read_package_content_facts(
        PATH,
        r#"{"name":"pkg","version":"1.2.3","files":["dist/final","src","README.md"],"exports":{".":"./dist/final/index.mjs"}}"#,
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(
        facts,
        PackageContentFacts {
            name: String::from("pkg"),
            version: Some(units("1.2.3")),
            files: Some(vec![
                String::from("dist/final"),
                String::from("src"),
                String::from("README.md"),
            ]),
            builds_output: true,
        }
    );
}

#[test]
fn keeps_absent_and_empty_files_apart() {
    let absent: PackageContentFacts = read_package_content_facts(PATH, r#"{"name":"pkg"}"#)
        .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(absent.files, None);
    assert_eq!(absent.builds_output, false);
    let empty: PackageContentFacts =
        read_package_content_facts(PATH, r#"{"name":"pkg","files":[]}"#)
            .unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(empty.files, Some(Vec::new()));
}

#[test]
fn finds_built_output_in_nested_entry_maps_and_bin_targets() {
    let nested: PackageContentFacts = read_package_content_facts(
        PATH,
        r#"{"name":"pkg","exports":{".":{"import":["./bundle/node/index.mjs"]}}}"#,
    )
    .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(nested.builds_output);
    let bin: PackageContentFacts =
        read_package_content_facts(PATH, r#"{"name":"pkg","bin":{"tool":"dist/cli.mjs"}}"#)
            .unwrap_or_else(|error| panic!("{error:?}"));
    assert!(bin.builds_output);
}

#[test]
fn refuses_a_non_array_files_field() {
    assert_eq!(
        read_package_content_facts(PATH, r#"{"name":"pkg","files":"src"}"#),
        Err(shape(PATH, "has a non-array \"files\""))
    );
    assert_eq!(
        read_package_content_facts(PATH, r#"{"name":"pkg","files":[1]}"#),
        Err(shape(PATH, "has a \"files\" entry that is not a string"))
    );
    assert_eq!(
        read_package_content_facts(PATH, "[]"),
        Err(WhatMakesAPolicyCheckIncomplete::ManifestShape {
            path: PATH.to_vec(),
            problem: String::from("package/module/a/package.json is not a JSON object"),
        })
    );
}
