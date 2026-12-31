//! What:
//!  Replays every committed snapshot source fixture against the Rust port.
//! Why:
//!  The captured TypeScript answers stay the oracle until the old implementation is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-wrapper-snapshot.unit.test.ts';
//! // import './native-layered-build.unit.test.ts';
//! ```

use monochromatic_empty_home as _;

/// The recorded crates a replay declares in its made-up repository.
#[path = "recorded_wrapper_crates/mod.rs"]
mod recorded_wrapper_crates;

/// Shared fixture access,
/// tree manifests and disposable fixture writers.
#[path = "source_snapshot_fixture_cases/source_snapshot_support.rs"]
mod source_snapshot_support;

/// The wrapper crate and entry table replay.
#[path = "source_snapshot_fixture_cases/source_snapshot_entries.rs"]
mod source_snapshot_entries;

/// The entry copy tree and refusal replay.
#[path = "source_snapshot_fixture_cases/source_snapshot_copy_entries.rs"]
mod source_snapshot_copy_entries;

/// The wrapper,
/// end-to-end and gate source snapshot replay.
#[path = "source_snapshot_fixture_cases/source_snapshot_copy_snapshots.rs"]
mod source_snapshot_copy_snapshots;

/// The Cargo vendoring and cargo-nextest snapshot replay.
#[path = "source_snapshot_fixture_cases/source_snapshot_scanner_and_nextest.rs"]
mod source_snapshot_scanner_and_nextest;

/// The layered build line and dependency stand-in replay.
#[path = "source_snapshot_fixture_cases/source_snapshot_layered.rs"]
mod source_snapshot_layered;

/// The fixture index digest and case list check.
#[path = "source_snapshot_fixture_cases/source_snapshot_fixture_index.rs"]
mod source_snapshot_fixture_index;
