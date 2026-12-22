//! What:
//!  Shared disposable command harness,
//!  fixture readers and captured-case controls for the concurrent repository port.
//! Why:
//!  The integration test binary drives real Git and key generation through the
//!  same command trait production code uses and compares every answer with the
//!  committed TypeScript reference corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test support for repository-fixture, repository-setup-fixture,
//! // real-git-fixture and wrapper-selection-fixture
//! ```

/// Expose the disposable command harness that implements the production runner trait.
/// What:
///     The harness runs exact commands with a bound and builds shared process outcomes.
/// Why:
///     Tests must not depend on another module's still-unwritten process fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as commandHarness from './disposable-command-harness.ts';
/// ```
#[path = "concurrent_repository_command_harness.rs"]
pub mod concurrent_repository_command_harness;

/// Expose fixture document readers and normalization helpers.
/// What:
///     These functions parse the committed JSON corpus and build repository options.
/// Why:
///     Every accepted and rejected captured case is driven from the durable oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as fixtureDocuments from './fixture-documents.ts';
/// ```
#[path = "concurrent_repository_fixture_documents.rs"]
pub mod concurrent_repository_fixture_documents;

/// Expose filesystem and JSON-shape helpers for rebuilding the captured fact record.
/// What:
///     These helpers build option views,
///     walk trees and inspect installed tools.
/// Why:
///     Setup tests compare one whole normalized fact document with each fixture case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as inspectionFiles from './repository-inspection-files.ts';
/// ```
#[path = "concurrent_repository_inspection_files.rs"]
pub mod concurrent_repository_inspection_files;

/// Expose real-Git query helpers for the captured fact record.
/// What:
///     These helpers ask real Git for status,
///     refs,
///     message and worktree facts.
/// Why:
///     Git behavior is pinned through the production real-Git helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as inspectionGit from './repository-inspection-git.ts';
/// ```
#[path = "concurrent_repository_inspection_git.rs"]
pub mod concurrent_repository_inspection_git;

/// Expose repository inspection that rebuilds the captured fact record.
/// What:
///     The helper combines filesystem views,
///     signing facts and Git facts into the captured document shape.
/// Why:
///     Setup tests compare one whole normalized fact document with each fixture case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as inspection from './repository-inspection.ts';
/// ```
#[path = "concurrent_repository_inspection.rs"]
pub mod concurrent_repository_inspection;

/// Include the captured wrapper selection controls.
/// What:
///     This module checks every parse and verification row of the wrapper fixture.
/// Why:
///     Wrapper selection errors and ELF checks are part of the durable oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './wrapper-selection-capture-tests.ts';
/// ```
#[path = "concurrent_repository_wrapper_selection_capture_tests.rs"]
pub mod concurrent_repository_wrapper_selection_capture_tests;

/// Include the captured repository setup controls.
/// What:
///     These tests create real repositories and compare them with every accepted and rejected case.
/// Why:
///     Repository setup is the main real-Git behavior of this port group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './repository-setup-capture-tests.ts';
/// ```
#[path = "concurrent_repository_setup_capture_tests.rs"]
pub mod concurrent_repository_setup_capture_tests;

/// Include the captured real Git and configure controls.
/// What:
///     These tests check stdout,
///     failure messages and sequential config writes against the real Git fixture.
/// Why:
///     Real Git command behavior is the boundary every scenario fixture builds on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './real-git-capture-tests.ts';
/// ```
#[path = "concurrent_repository_real_git_capture_tests.rs"]
pub mod concurrent_repository_real_git_capture_tests;
