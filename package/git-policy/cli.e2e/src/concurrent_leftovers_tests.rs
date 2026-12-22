//! What:
//!  Captured-fixture and real-tree controls for leftover classification.
//! Why:
//!  Every unit-test classification case,
//!  nested listing and observation identity must match the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // leftover.unit.test.ts classifyLeftovers cases
//! ```

use crate::concurrent_leftovers::{
    classify_leftovers,
    leftover_identities_in_common_dir,
};
use crate::concurrent_leftovers_fixture::{
    leftover_fixture,
    scratch_directory,
};
use std::fs;
use std::path::Path;

/// What:
///  Report whether one captured listing entry names a directory in that listing.
/// Why:
///  The fixture records only relative paths,
///  so a directory is the entry that is a prefix of another entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// entries.some((other) => other.startsWith(`${entry}/`))
/// ```
fn is_listed_directory(
    entries: &[String],
    entry: &str,
) -> bool {
    // What: Build the child path prefix for this entry.
    // Why: A directory in a recursive listing always has at least one descendant entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `${entry}/`;
    // ```
    let prefix: String = format!("{entry}/");
    // What: Search for any descendant entry.
    // Why: The captured listing has no empty directories.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return entries.some((other) => other.startsWith(prefix));
    // ```
    return entries.iter().any(|other| {
        return other.starts_with(prefix.as_str());
    });
}

/// What:
///  Materialize the captured nested directory listing in a disposable root.
/// Why:
///  The walker test must read a real directory tree matching the capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of entries) {
///   const path = join(root, entry);
///   if (isDirectory(entry)) await mkdir(path, { recursive: true });
///   else { await mkdir(dirname(path), { recursive: true }); await writeFile(path, ''); }
/// }
/// ```
fn materialize_listing(
    root: &Path,
    entries: &[String],
) {
    for entry in entries {
        // What: Build this entry's disposable path.
        // Why: The captured relative path uses `/` separators.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(root, entry);
        // ```
        let path = root.join(entry.as_str());
        if is_listed_directory(entries, entry.as_str()) {
            // What: Create a listed directory and any parents.
            // Why: A directory may be created before or after its descendants.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await mkdir(path, { recursive: true });
            // ```
            fs::create_dir_all(path.as_path()).expect("a fixture directory is created");
        } else {
            if let Some(parent) = path.parent() {
                // What: Make sure the file's parent directory exists.
                // Why: Files can appear before their directory entry in the listing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // await mkdir(dirname(path), { recursive: true });
                // ```
                fs::create_dir_all(parent).expect("a fixture file parent is created");
            }
            // What: Write an empty file for the listed leaf entry.
            // Why: The classifier depends only on names.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await writeFile(path, '');
            // ```
            fs::write(path.as_path(), "").expect("a fixture file is written");
        }
    }
}

/// What:
///  Compare every captured `classifyLeftovers` case.
/// Why:
///  Persistent roots,
///  ignored objects,
///  nested roots and deduplication must match the TypeScript output exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(classifyLeftovers(case.input)).toEqual(case.output);
/// ```
#[test]
fn classify_leftovers_matches_captured_cases() {
    let fixture = leftover_fixture();
    // What: Check the fixture names the captured source and normalization.
    // Why: The oracle's origin must stay recorded beside the cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(fixture.source.revision).toBe(...);
    // ```
    assert_eq!(
        fixture.source.revision,
        "05ebeceef77c305fc473a743cab99ed153af6618"
    );
    assert_eq!(fixture.schema_version, 1);
    assert!(!fixture.source.files.is_empty());
    assert!(fixture.source.files.iter().any(|file| {
        return file.ends_with("leftover.unit.test.ts");
    }));
    assert!(fixture.normalization.normalized_fields.is_empty());
    assert!(!fixture.normalization.note.is_empty());
    for test_case in &fixture.classify_leftovers {
        // What: Classify one captured entry list.
        // Why: Every ignored and reported root is compared under its case name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(classifyLeftovers(testCase.input)).toEqual(testCase.output);
        // ```
        let actual: Vec<String> = classify_leftovers(&test_case.input);
        assert_eq!(actual, test_case.output, "{}", test_case.name);
    }
}

/// What:
///  Compare classification of the captured nested listing.
/// Why:
///  The fixture entries are read as a list before the real-tree walk is checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(classifyLeftovers(entries)).toEqual(output);
/// ```
#[test]
fn nested_listing_classification_matches_capture() {
    let fixture = leftover_fixture();
    // What: Classify the captured directory entries.
    // Why: The nested case exercises the same root reduction as the unit cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(classifyLeftovers(nested.entries)).toEqual(nested.output);
    // ```
    let actual: Vec<String> = classify_leftovers(&fixture.nested_leftovers.entries);
    assert_eq!(
        actual, fixture.nested_leftovers.output,
        "{}",
        fixture.nested_leftovers.name
    );
}

/// What:
///  Walk a real disposable nested tree and compare the observation identities.
/// Why:
///  The observation consumes `.git/...` identities read from a real common directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(classifyLeftovers(await readdir(root, { recursive: true }))).toEqual(output);
/// ```
#[tokio::test]
async fn real_nested_leftovers_return_captured_identities() {
    let fixture = leftover_fixture();
    // What: Create a disposable directory for the nested common tree.
    // Why: The walker must read real filesystem entries and not fixture strings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = await mkdtempDisposable(...);
    // ```
    let root = scratch_directory("concurrent-leftovers-nested-");
    materialize_listing(root.path(), &fixture.nested_leftovers.entries);
    // What: Walk the real tree and collect `.git/`-prefixed identities.
    // Why: This is the function `observeRun` consumes for leftover checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identities = classifyLeftovers(entries).map((entry) => `.git/${entry}`);
    // ```
    let identities: Vec<String> = leftover_identities_in_common_dir(root.path())
        .await
        .expect("the nested common directory is readable");
    assert_eq!(
        identities, fixture.nested_leftovers.observation_identities,
        "{}",
        fixture.nested_leftovers.name
    );
    // What: Ask the walker for a directory that does not exist.
    // Why: A missing common directory must be a rejected input, not an empty list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(readdir(missing)).rejects.toThrow();
    // ```
    let missing: std::path::PathBuf = root.path().join("does-not-exist");
    let error: String = leftover_identities_in_common_dir(missing.as_path())
        .await
        .expect_err("a missing common directory is rejected");
    assert!(error.to_ascii_lowercase().contains("no such file"));
}
