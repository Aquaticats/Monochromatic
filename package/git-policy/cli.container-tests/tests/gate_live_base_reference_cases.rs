//! What:
//!  Nextest controls replaying the committed gate live base reference corpus through `LiveBase`.
//! Why:
//!  The corpus froze TypeScript execution-layer behavior before the Rust port,
//!  and these tests prove the public live layers match it on success and rejection paths.
//!  No Podman,
//!  container,
//!  image build,
//!  network or Node process runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await replayAll(fixtures/gate-live-base);
//! ```

use monochromatic_empty_home as _;

/// Import the crate's existing SHA-256 hex helper.
///
/// What:
///     `sha256_hex` returns the lowercase hexadecimal digest of bytes;
///     its sibling a new digest implementation would duplicate linked code.
/// Why:
///     the corpus index verification uses the crate's existing digest helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;

/// Replay the captured temporary context cleanup cases.
#[path = "gate_live_base_reference_support/gate_live_base_context_cases.rs"]
mod gate_live_base_context_cases;
/// Share the typed corpus readers and fixture root helpers.
#[path = "gate_live_base_reference_support/gate_live_base_corpus.rs"]
mod gate_live_base_corpus;
/// Cover construction and refusal branches outside the captured cases.
#[path = "gate_live_base_reference_support/gate_live_base_edge_tests.rs"]
mod gate_live_base_edge_tests;
/// Replay the captured gate command cases.
#[path = "gate_live_base_reference_support/gate_live_base_gate_command_cases.rs"]
mod gate_live_base_gate_command_cases;
/// Replay the captured test base command cases.
#[path = "gate_live_base_reference_support/gate_live_base_layer_cases.rs"]
mod gate_live_base_layer_cases;
/// Replay the captured selection and pass-one cases.
#[path = "gate_live_base_reference_support/gate_live_base_selection_cases.rs"]
mod gate_live_base_selection_cases;
/// Share the disposable stand-in folder and token helpers.
#[path = "gate_live_base_reference_support/gate_live_base_standin.rs"]
mod gate_live_base_standin;

/// Import the typed index and readers used by the digest control.
///
/// What:
///     `IndexFixture` holds the recorded fixture files and `read_fixture_json` parses it;
///     their sibling hardcoded file lists would drift from the corpus index.
/// Why:
///     the digest control reads the index and every listed fixture byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const index = JSON.parse(readFileSync(join(fixtureDir, 'index.json'), 'utf8'));
/// ```
use crate::gate_live_base_corpus::{
    IndexFixture,
    read_fixture_bytes,
    read_fixture_json,
};

/// Verify every committed corpus file still matches its recorded digest and size.
///
/// What:
///     `fixture_index_digests_match_committed_files` reads `index.json`,
///     hashes each listed fixture with the crate's SHA-256 helper,
///     and compares both digest and byte count;
///     its sibling trusting the files without hashes would miss corpus edits.
/// Why:
///     the captured corpus is the durable proof oracle,
///     so its bytes must stay pinned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const item of index.fixtureFiles) {
///   const bytes = readFileSync(join(fixtureDir, item.path));
///   expect(sha256(bytes)).toBe(item.sha256);
///   expect(bytes.length).toBe(item.bytes);
/// }
/// ```
#[test]
fn fixture_index_digests_match_committed_files() {
    // What: reads the recorded index with its fixture file digest list.
    // Why:  Every committed corpus file is verified through this list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = readFixtureJson('index.json');
    // ```
    let index: IndexFixture = read_fixture_json("index.json");
    // What: checks that the corpus index lists at least one fixture file.
    // Why:  An empty list would make the digest loop vacuous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(index.fixtureFiles.length).toBeGreaterThan(0);
    // ```
    assert!(
        !index.fixture_files.is_empty(),
        "the fixture index lists at least one file"
    );
    // What: visits every recorded fixture file record.
    // Why:  Each file's digest and byte count must match the committed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const record of index.fixtureFiles) { ... }
    // ```
    for record in &index.fixture_files {
        // What: reads the exact committed bytes of one fixture file.
        // Why:  Hashing and length checks use the bytes on disk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = readFileSync(join(fixtureDir, record.path));
        // ```
        let bytes: Vec<u8> = read_fixture_bytes(record.path.as_str());
        // What: computes the lowercase SHA-256 hex digest through the crate helper.
        // Why:  No new digest implementation is added for the corpus check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const digest = createHash('sha256').update(bytes).digest('hex');
        // ```
        let digest: String = sha256_hex(bytes.as_slice());
        // What: compares the digest with the recorded digest.
        // Why:  Any byte change in the oracle must fail the run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(digest).toBe(record.sha256);
        // ```
        assert_eq!(digest, record.sha256, "digest of {}", record.path);
        // What: compares the byte count with the recorded count.
        // Why:  Size pins accidental truncation or extension too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(bytes.length).toBe(record.bytes);
        // ```
        assert_eq!(bytes.len() as u64, record.bytes, "size of {}", record.path);
    }
}
