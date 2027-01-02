//! What:
//!  Controls that scan the wrapper source for the production abandonment-age declaration.
//! Why:
//!  The scenario ages killed scratch trees through the same grace the sweep uses,
//!  so a changed production constant must fail these controls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // leftover.unit.test.ts 'matches the abandonment age the crate declares'
//! ```

use crate::concurrent_leftovers_fixture::{
    leftover_fixture,
    scratch_directory,
};
use crate::concurrent_leftovers_scratch_age::SCRATCH_TREE_ABANDONED_AFTER_MS;
use crate::seeded_random_number_text::javascript_number_to_string;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  How a production source line starts the abandonment-age declaration.
/// Why:
///  The TypeScript test scans trimmed lines for this exact prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AGE_DECLARATION_HEAD = 'pub const SCRATCH_TREE_ABANDONED_AFTER: Duration = Duration::from_secs(';
/// ```
const AGE_DECLARATION_HEAD: &str =
    "pub const SCRATCH_TREE_ABANDONED_AFTER: Duration = Duration::from_secs(";

/// What:
///  How the production declaration line ends.
/// Why:
///  The expression lies between the head and this suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AGE_DECLARATION_TAIL = ');';
/// ```
const AGE_DECLARATION_TAIL: &str = ");";

/// What:
///  Collect every `.rs` file below a source directory without following links.
/// Why:
///  The production crate keeps its trait files wherever a split places them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sourceTreeFiles({ root }).filter((file) => file.endsWith('.rs'))
/// ```
fn rust_source_files_in(
    directory: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), String> {
    // What: Read one directory listing.
    // Why: The scan must visit every file of the production source tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = await readdir(directory, { withFileTypes: true });
    // ```
    let reading = fs::read_dir(directory).map_err(|error| {
        return error.to_string();
    })?;
    // What: Visit each entry without following symbolic links.
    // Why: Linked folders could revisit ancestors or leave the source tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of entries) { ... }
    // ```
    for listed in reading {
        // What: Read one directory entry or return its boundary error.
        // Why: A failed listing must not make the scan report zero declarations.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entry = await entryResult;
        // ```
        let entry = listed.map_err(|error| {
            return error.to_string();
        })?;
        // What: Build the child entry path.
        // Why: Metadata and reads need the absolute location.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(directory, entry.name);
        // ```
        let path: PathBuf = entry.path();
        // What: Read the entry's own type without following a link.
        // Why: A symbolic link is neither read as a file nor descended into.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const info = await lstat(path);
        // ```
        let metadata = fs::symlink_metadata(path.as_path()).map_err(|error| {
            return error.to_string();
        })?;
        if metadata.is_dir() {
            // What: Visit a real child directory.
            // Why: The crate's Rust sources may live in nested folders.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await visit(path);
            // ```
            rust_source_files_in(path.as_path(), files)?;
        } else if metadata.is_file()
            && path.extension().and_then(|extension| {
                return extension.to_str();
            }) == Some("rs")
        {
            // What: Keep a real Rust source file.
            // Why: Only `.rs` files can hold the production declaration.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (path.endsWith('.rs')) files.push(path);
            // ```
            files.push(path);
        }
    }
    // What: Return after visiting every entry.
    // Why: The caller reads the collected file list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  Read the abandonment age declared in one source tree,
///  in milliseconds.
/// Why:
///  The control compares the production declaration with the captured TypeScript value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// declaredScratchTreeAbandonedAge()
/// ```
fn declared_scratch_tree_abandoned_age(root: &Path) -> Result<f64, String> {
    // What: Collect the Rust source files below the supplied root.
    // Why: The scan searches the whole crate source tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = (await sourceTreeFiles({ root })).filter((file) => file.endsWith('.rs'));
    // ```
    let mut files: Vec<PathBuf> = Vec::new();
    rust_source_files_in(root, &mut files)?;
    // What: Collect trimmed lines matching the declaration shape.
    // Why: Exactly one declaration must exist in the source tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declarations = files.flatMap(...).filter((line) => line.startsWith(HEAD) && line.endsWith(TAIL));
    // ```
    let mut declarations: Vec<String> = Vec::new();
    for file in files {
        // What: Read one Rust source file as UTF-8 text.
        // Why: The declaration line is ASCII text and malformed files must surface.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = await readFile(file, 'utf8');
        // ```
        let text: String = fs::read_to_string(file.as_path()).map_err(|error| {
            return error.to_string();
        })?;
        for line in text.split('\n') {
            // What: Trim surrounding whitespace from the line.
            // Why: Indented declarations still count in the TypeScript scan.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const trimmed = line.trim();
            // ```
            let trimmed: &str = line.trim();
            if trimmed.starts_with(AGE_DECLARATION_HEAD) && trimmed.ends_with(AGE_DECLARATION_TAIL)
            {
                declarations.push(trimmed.to_owned());
            }
        }
    }
    if declarations.len() != 1 {
        // What: Reject a source tree with zero or multiple declarations.
        // Why: The test would otherwise read an arbitrary declaration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`found ${declarations.length} declaring line(s)`);
        // ```
        return Err(format!(
            "searched the crate's Rust sources for {AGE_DECLARATION_HEAD}<expression>{AGE_DECLARATION_TAIL} and found {} declaring line(s)",
            declarations.len()
        ));
    }
    // What: Extract the one declaring line.
    // Why: The expression sits between the fixed head and tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const declaration = declarations[0];
    // ```
    let declaration: &String = &declarations[0];
    // What: Read the expression text between the head and tail.
    // Why: The expression is a product of numeric factors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expression = declaration.slice(HEAD.length, -TAIL.length);
    // ```
    let expression: &str =
        &declaration[AGE_DECLARATION_HEAD.len()..declaration.len() - AGE_DECLARATION_TAIL.len()];
    // What: Split the expression into trimmed multiplication factors.
    // Why: The TypeScript guard accepts only canonical JavaScript number spellings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const factors = expression.split('*').map((part) => part.trim());
    // ```
    let mut factors: Vec<&str> = expression.split('*').map(str::trim).collect::<Vec<&str>>();
    // What: Multiply the factors starting from one.
    // Why: The result converts the seconds expression to milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let product = 1;
    // ```
    let mut product: f64 = 1.0;
    for factor in factors.drain(..) {
        if factor.is_empty() {
            // What: Reject an empty factor.
            // Why: A trailing or repeated star is not a readable expression.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`the declaration holds an expression this test cannot read: ${expression}`);
            // ```
            return Err(format!(
                "the abandoned scratch tree age declaration holds an expression this test cannot read: {expression}"
            ));
        }
        // What: Parse the factor as a JavaScript number.
        // Why: The reference rejects spellings that do not round-trip through String(Number(...)).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = Number(factor);
        // ```
        let value: f64 = factor.parse::<f64>().map_err(|_| {
            return format!(
                "the abandoned scratch tree age declaration holds an expression this test cannot read: {expression}"
            );
        })?;
        if javascript_number_to_string(value) != factor {
            // What: Reject a non-canonical number spelling.
            // Why: The TypeScript test checks String(Number(factor)) === factor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (String(value) !== factor) throw new Error(...);
            // ```
            return Err(format!(
                "the abandoned scratch tree age declaration holds an expression this test cannot read: {expression}"
            ));
        }
        product *= value;
    }
    // What: Convert seconds to milliseconds.
    // Why: The captured abandonment age is recorded in milliseconds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return product * 1_000;
    // ```
    return Ok(product * 1_000.0);
}

/// What:
///  Write one planted source sample into a disposable folder.
/// Why:
///  The scan guard is shown to fail on changed,
///  duplicate and unreadable declarations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(root, 'sample.rs'), sample);
/// ```
fn write_sample(
    root: &Path,
    sample: &str,
) -> PathBuf {
    // What: Create a disposable source file path.
    // Why: The scan walks a real directory tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = join(root, 'sample.rs');
    // ```
    let file: PathBuf = root.join("sample.rs");
    // What: Write the sample bytes unchanged.
    // Why: The scan reads the file from disk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeFile(file, sample);
    // ```
    fs::write(file.as_path(), sample).expect("the planted source sample is written");
    // What: Return the written sample path.
    // Why: The caller scans the containing directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return file;
    // ```
    return file;
}

/// What:
///  Compare the production declaration with the captured TypeScript age.
/// Why:
///  A drift between the wrapper grace and the fixture would age trees wrongly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(SCRATCH_TREE_ABANDONED_AFTER_MS).toBe(await declaredScratchTreeAbandonedAge());
/// ```
#[test]
fn production_declaration_matches_captured_age() {
    let fixture = leftover_fixture();
    // What: Locate the production crate source tree beside this sidecar crate.
    // Why: The declaration lives in the waits-logs-and-checksums crate rather than the test crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crateSources = join(import.meta.dirname, '..', '..', 'waits-logs-and-checksums', 'core-rust', 'src');
    // ```
    let crate_sources: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("waits-logs-and-checksums")
        .join("core-rust")
        .join("src");
    // What: Read the production abandonment age and compare it with the capture.
    // Why: Both the fixture and the scenario helper must share the production grace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(SCRATCH_TREE_ABANDONED_AFTER_MS).toBe(await declaredScratchTreeAbandonedAge());
    // ```
    let declared: f64 = declared_scratch_tree_abandoned_age(crate_sources.as_path())
        .expect("the production source declares one readable abandonment age");
    assert_eq!(
        declared,
        fixture
            .scratch_age
            .scratch_tree_abandoned_after_milliseconds as f64
    );
    assert_eq!(declared, SCRATCH_TREE_ABANDONED_AFTER_MS as f64);
}

/// What:
///  Show the production declaration guard fails on planted source defects.
/// Why:
///  A guard that cannot fail would not protect the shared grace period.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(wrong).not.toBe(captured);
/// await expect(malformed).rejects.toThrow();
/// await expect(duplicate).rejects.toThrow();
/// ```
#[test]
fn production_declaration_guard_rejects_planted_samples() {
    let fixture = leftover_fixture();
    let captured: f64 = fixture
        .scratch_age
        .scratch_tree_abandoned_after_milliseconds as f64;
    // What: Scan a sample declaring a changed age.
    // Why: A wrong production grace must disagree with the capture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(await declaredScratchTreeAbandonedAge(wrongRoot)).toBe(10_800_000);
    // ```
    let wrong_root = scratch_directory("concurrent-leftovers-age-wrong-");
    write_sample(
        wrong_root.path(),
        include_str!("../fixtures/concurrent-leftovers/planted_wrong_abandonment_age.rs.fixture"),
    );
    let wrong = declared_scratch_tree_abandoned_age(wrong_root.path())
        .expect("the planted wrong-age sample is readable");
    assert_ne!(wrong, captured);
    assert_eq!(wrong, 10_800_000.0);
    // What: Scan a sample with an unreadable factor.
    // Why: The guard rejects expressions the TypeScript test cannot read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(declaredScratchTreeAbandonedAge(unreadableRoot)).rejects.toThrow();
    // ```
    let unreadable_root = scratch_directory("concurrent-leftovers-age-unreadable-");
    write_sample(
        unreadable_root.path(),
        include_str!(
            "../fixtures/concurrent-leftovers/planted_unreadable_abandonment_age.rs.fixture"
        ),
    );
    let unreadable = declared_scratch_tree_abandoned_age(unreadable_root.path())
        .expect_err("the planted unreadable sample is rejected");
    assert!(unreadable.contains("cannot read"), "{unreadable}");
    // What: Scan a sample with two declarations.
    // Why: The guard requires exactly one declaring line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(declaredScratchTreeAbandonedAge(duplicateRoot)).rejects.toThrow();
    // ```
    let duplicate_root = scratch_directory("concurrent-leftovers-age-duplicate-");
    write_sample(
        duplicate_root.path(),
        include_str!(
            "../fixtures/concurrent-leftovers/planted_duplicate_abandonment_age.rs.fixture"
        ),
    );
    let duplicate = declared_scratch_tree_abandoned_age(duplicate_root.path())
        .expect_err("the planted duplicate sample is rejected");
    assert!(duplicate.contains("found 2"), "{duplicate}");
    // What: Scan an empty source directory.
    // Why: A missing declaration must also be rejected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await expect(declaredScratchTreeAbandonedAge(emptyRoot)).rejects.toThrow();
    // ```
    let empty_root = scratch_directory("concurrent-leftovers-age-empty-");
    let empty = declared_scratch_tree_abandoned_age(empty_root.path())
        .expect_err("a source tree with no declaration is rejected");
    assert!(empty.contains("found 0"), "{empty}");
}
