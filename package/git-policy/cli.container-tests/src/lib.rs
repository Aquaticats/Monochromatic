//! Git wrapper release checks,
//! test images and gate evidence.
//!
//! Uses the same process supervisor as the Git wrapper to run verification commands.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// What:
///  The refusal type installation helpers return for a person-actionable failure.
/// Why:
///  Captured install rejections name the same `NativeGateError` class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
pub mod installation_gate_error;

/// What:
///  ECMAScript-compatible whitespace trimming for installation text.
/// Why:
///  Captured timing and lock checks trim code points differently from Rust's `str::trim`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim();
/// ```
pub mod installation_javascript_text;

/// What:
///  Release metadata,
///  version lines and semantic release precedence.
/// Why:
///  An install names releases and decides root-mode answers from this metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareReleases, rootModesFirstRelease } from './native-install-steps-the-release-version.ts';
/// ```
pub mod installation_release_version;

/// What:
///  Install step planning,
///  summary filtering and timing text.
/// Why:
///  The captured install steps and report lines are decided without running an installer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installSteps, summaryLinesOf } from './native-install-steps.ts';
/// ```
pub mod installation_steps;

/// What:
///  UTC second-precision formatting for `journalctl --since`.
/// Why:
///  The captured install report formats its sample-commit journal start in UTC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journalSince } from './native-install-steps.ts';
/// ```
pub mod installation_journal_since;

/// What:
///  Machine-global toolchain lock paths,
///  row reading and repair planning.
/// Why:
///  An install moves an older wrapper lock row through this planned command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { globalLockPath, globalLockVersion, machineGlobalLockRepair } from './native-install-global-lock.ts';
/// ```
pub mod installation_global_lock;

/// What:
///  Bounded Git query for one checkout's common Git directory.
/// Why:
///  The install finds the shared timing record beside the repository's common Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitCommonDirectory } from './native-install-steps.ts';
/// ```
pub mod installation_git_common_directory;
