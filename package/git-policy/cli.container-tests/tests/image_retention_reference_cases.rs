//! What:
//!  Replays the committed TypeScript image-retention reference corpus against the Rust port
//!  and proves its ownership,
//!  refusal and cancellation branches with disposable trees and a native stand-in Podman.
//! Why:
//!  The corpus is the durable oracle for behavior captured before any Rust edit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const case of cases) assert.equal(run(case.input), case.expected);
//! ```

use monochromatic_empty_home as _;

/// Corpus loading and JSON value comparison helpers.
#[path = "image_retention_reference_cases/image_retention_corpus_values.rs"]
mod image_retention_corpus_values;
/// Replay of image names,
/// unnamed image decisions,
/// image removal and gate identity cases.
#[path = "image_retention_reference_cases/image_retention_names_identity_cases.rs"]
mod image_retention_names_identity_cases;
/// Replay of disposable scratch context and stand-in Podman listing cases.
#[path = "image_retention_reference_cases/image_retention_scratch_standin_cases.rs"]
mod image_retention_scratch_standin_cases;
/// Additional timeout and scratch cleanup checks.
#[path = "image_retention_reference_cases/image_retention_standin_and_scratch_extra_tests.rs"]
mod image_retention_standin_and_scratch_extra_tests;
/// Additional deterministic and real-timer cancellation checks.
#[path = "image_retention_reference_cases/image_retention_wait_cancellation_tests.rs"]
mod image_retention_wait_cancellation_tests;
/// Replay of container ID file wait and announcement cases.
#[path = "image_retention_reference_cases/image_retention_wait_cases.rs"]
mod image_retention_wait_cases;
