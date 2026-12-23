//! Bytewise identity of the host-side code that runs and judges planted controls.
//!
//! What:
//!  Reads every supplied harness source file in order,
//!  pairs its file name with the SHA-256 hex digest of its raw bytes,
//!  renders that array as compact JavaScript JSON and hashes the JSON bytes.
//! Why:
//!  A record of a passing run proves that this harness code,
//!  over its table of controls,
//!  noticed every removal,
//!  so a changed runner or judge must invalidate old proof.
//!  The caller supplies the Rust harness file list and folder,
//!  so the final integration can bind its own file list and identity literal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-harness.ts: plantedHarnessDigest
//! ```

/// Import the planted evidence error type that keeps JavaScript names and Node codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node fs errors carry name Error and code ENOENT/ENOTDIR/EISDIR
/// ```
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the shared SHA-256 lowercase hexadecimal encoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(bytes).digest('hex')
/// ```
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
/// Import the insertion-ordered JSON value tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries: [string, string][] = [];
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
/// Import the compact JavaScript-compatible JSON writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(entries)
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
/// Import file reading so selected sources are read as raw bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::fs;
/// Import borrowed and owned path types for joining a directory and relative file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Supplied harness source files and the directory that holds them.
///
/// What:
///  `files` borrows the file names in digest order and `directory` borrows their parent folder.
///  The siblings are owned `Vec<String>` and `PathBuf`,
///  which would copy the caller's names.
/// Why:
///  The final Rust harness integration supplies its own list and folder instead of a hard-coded list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedHarnessDigestInput = { readonly files: readonly string[]; readonly directory: string };
/// ```
pub struct PlantedHarnessSources<'sources> {
    /// What:
    ///  `files: &'sources [String]` borrows relative file names whose order changes the digest.
    ///  The sibling `Vec<String>` owns a copy of the names.
    /// Why:
    ///  The operation reads names without taking ownership,
    ///  so a test or binding can keep the same list for repeat calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly files: readonly string[]
    /// ```
    pub files: &'sources [String],
    /// What:
    ///  `directory: &'sources Path` borrows the folder that holds every harness source.
    ///  The sibling `PathBuf` owns a copy of the folder path.
    /// Why:
    ///  The caller chooses the root,
    ///  and the operation joins each relative name under it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly directory: string
    /// ```
    pub directory: &'sources Path,
}

/// Compute the bytewise identity of the supplied harness sources.
///
/// What:
///  Reads each selected file as raw bytes in list order,
///  digests each file's bytes with SHA-256 hex,
///  serializes `[file, digest]` pairs as compact JavaScript JSON,
///  and returns the SHA-256 hex digest of those JSON bytes.
/// Why:
///  Editing a byte,
///  reordering the list or changing a name changes the identity,
///  while an unselected file changes nothing.
///  A source that cannot be read returns an error instead of judging against unseen code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function plantedHarnessDigest({ files, directory }): Promise<string> {
///   const entries = await Promise.all(files.map(async (file) => [file, sha256(await readFile(join(directory, file)))]));
///   return sha256(JSON.stringify(entries));
/// }
/// ```
pub fn planted_harness_digest(
    sources: &PlantedHarnessSources<'_>
) -> Result<String, PlantedEvidenceError> {
    // What: `entries` collects one two-string array per selected source file.
    // Why:  The outer JSON array preserves the caller's file order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries: [string, string][] = [];
    // ```
    let mut entries: Vec<JsValue> = Vec::new();
    // What: `for file in sources.files.iter()` visits each relative name in list order.
    // Why:  Order is part of the identity,
    //  and every selected file must be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const file of files) { ... }
    // ```
    for file in sources.files.iter() {
        // What: `path` joins the supplied directory with one relative file name.
        // Why:  Each harness source is read from the folder the caller supplied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(directory, file);
        // ```
        let path: PathBuf = sources.directory.join(file.as_str());
        // What: `fs::read(path.as_path())` returns the file's raw bytes or an I/O error.
        // Why:  Exact bytes are hashed even when they are not UTF-8 text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await readFile(path)
        // ```
        let bytes: Vec<u8> = match fs::read(path.as_path()) {
            Ok(found) => found,
            Err(error) => {
                // What: `PlantedEvidenceError::from_io(&error)` maps the OS error kind to a Node error name and code.
                // Why:  A missing,
                //  directory or blocked path is rejected with the captured error shape.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // throw error;
                // ```
                return Err(PlantedEvidenceError::from_io(&error));
            }
        };
        entries.push(source_identity(file, &bytes));
    }
    return Ok(ordered_source_digest(entries));
}

/// The order of the encoded source pairs is part of the evidence.
fn ordered_source_digest(entries: Vec<JsValue>) -> String {
    // What: `JsValue::array(entries)` wraps all pairs in the outer JSON array.
    // Why:  JSON.stringify receives one array of two-text arrays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const array = entries;
    // ```
    let value: JsValue = JsValue::array(entries);
    // What: `stringify_compact(&value)` renders the compact JSON text matching JavaScript JSON.stringify.
    // Why:  The outer hash covers the exact UTF-8 JSON bytes,
    //  including file order and escaping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const serialized = JSON.stringify(value);
    // ```
    let serialized: String = stringify_compact(&value);
    // What: `sha256_hex(serialized.as_bytes())` hashes the rendered JSON bytes.
    // Why:  The identity is the hex SHA-256 of the compact serialization.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identity = createHash('sha256').update(serialized).digest('hex');
    // ```
    let identity: String = sha256_hex(serialized.as_bytes());
    return identity;
}

/// Tell whether a loaded identity literal equals the digest of the supplied harness sources.
///
/// What:
///  Computes the bytewise identity and compares it exactly with `loaded_identity`.
/// Why:
///  The final Rust harness binding supplies its own file list and literal,
///  so editing a source without rewriting the literal fails the binding test.
///  A source that cannot be read still returns an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedHarnessId === await plantedHarnessDigest({ files: plantedHarnessFiles });
/// ```
pub fn planted_harness_identity_matches(
    loaded_identity: &str,
    sources: &PlantedHarnessSources<'_>,
) -> Result<bool, PlantedEvidenceError> {
    // What: `?` propagates an unreadable-source error to the caller.
    // Why:  A missing source must never be compared as if its bytes were seen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identity = await plantedHarnessDigest(sources); // throws on unreadable source
    // ```
    let identity: String = planted_harness_digest(sources)?;
    // What: `identity.as_str() == loaded_identity` compares both texts exactly.
    // Why:  Any changed byte,
    //  changed order or stale literal must make old proof stop counting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return identity === loadedIdentity;
    // ```
    let matches: bool = identity.as_str() == loaded_identity;
    // What: `Ok(matches)` wraps the comparison in the success variant of `Result`.
    // Why:  The caller gets false for a changed literal and true only for an exact match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return matches;
    // ```
    return Ok(matches);
}

/// The controller must name the code that was compiled,
/// even if the checkout changes under it.
/// The control table has its own key.
/// The runner,
/// judge and process adapter form the harness.
macro_rules! embedded_source {
    ($name:literal) => {
        ($name, include_bytes!($name).as_slice())
    };
}

/// Names and bytes are paired once to keep the ordering independent of directory traversal.
const RUNNING_SOURCES: &[(&str, &[u8])] = &[
    embedded_source!("planted_guards_run_controls.rs"),
    embedded_source!("planted_guards_run_control.rs"),
    embedded_source!("planted_guards_commands.rs"),
    embedded_source!("planted_guards_host.rs"),
    embedded_source!("planted_guards_result.rs"),
    embedded_source!("planted_evidence_outcome.rs"),
    embedded_source!("../../cli.container-tests/src/fuzz_controls_plant.rs"),
    embedded_source!("../../cli.container-tests/src/base_image_command_process.rs"),
];

/// Combine a relative source name with the digest of precisely the supplied bytes.
fn source_identity(name: &str, bytes: &[u8]) -> JsValue {
    return JsValue::strings(&[name.to_owned(), sha256_hex(bytes)]);
}

/// Identify the compiled runner without trusting a stale literal or opening a mutable checkout.
pub fn running_planted_harness_id() -> String {
    let mut entries: Vec<JsValue> = Vec::with_capacity(RUNNING_SOURCES.len());
    for (file, bytes) in RUNNING_SOURCES {
        entries.push(source_identity(file, bytes));
    }
    return ordered_source_digest(entries);
}

/// The independent filesystem reader must reproduce the identity of the files compiled into this test.
#[cfg(test)]
mod tests {
    /// What:
    /// `PlantedHarnessSources` is the record of the folder and files the filesystem reader hashes,
    /// `RUNNING_SOURCES` lists the compiled-in runner and judge sources,
    /// `planted_harness_digest` digests one source file
    /// and `running_planted_harness_id` answers the compiled runner's identity.
    /// Why:
    /// this test compares the compiled-in identity against an independent filesystem read.
    use super::{PlantedHarnessSources, RUNNING_SOURCES, planted_harness_digest, running_planted_harness_id};
    /// What:
    /// `Path` is a borrowed filesystem path used here for the source folder;
    /// its sibling `PathBuf` would own a copy this test never needs.
    /// Why:
    /// the test joins its source folder with the manifest directory.
    use std::path::Path;

    /// What:
    /// `running_harness_names_the_sources_that_run_and_judge_the_controls()` checks the compiled runner identity matches the digest of the source files on disk.
    /// Why:
    /// the proof identity must name the runner and judge sources that actually run,
    /// not a stale literal.
    #[test]
    fn running_harness_names_the_sources_that_run_and_judge_the_controls() {
        let mut files: Vec<String> = Vec::with_capacity(RUNNING_SOURCES.len());
        for (name, _) in RUNNING_SOURCES {
            files.push((*name).to_owned());
        }
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let read = planted_harness_digest(&PlantedHarnessSources {
            directory: &folder,
            files: &files,
        }).expect("the runner and judge sources used at build time");
        assert_eq!(running_planted_harness_id(), read);
        assert!(files.iter().any(|file| return file.ends_with("planted_evidence_outcome.rs")));
        assert!(files.iter().any(|file| return file.ends_with("base_image_command_process.rs")));
        assert!(files.iter().any(|file| return file.ends_with("planted_guards_run_control.rs")));
    }
}
