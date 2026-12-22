//! Shared Rust support for mutation testing.
//!
//! Keeps the shared mutation operations separate from the Git-specific controls.
//! See the accepted comparison and removal protocol in `doc/planning/git-policy-cli-typescript-to-rust.md`.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `claim_identity_number_text.rs`:
//!   JavaScript number and digit naming helpers.
//! - `claim_identity_errors.rs`:
//!   typed tooling and system failures.
//! - `claim_identity_proc_files.rs`:
//!   injected read-only process and cgroup files.
//! - `claim_identity_record.rs`:
//!   claim file text,
//!   claimed paths and generations.
//! - `claim_identity_process_identity.rs`:
//!   start ticks,
//!   birth,
//!   boot id and namespaces.
//! - `claim_identity_foreign_process_scan.rs`:
//!   owner scan across PID namespaces.
//! - `claim_identity_claim_liveness.rs`:
//!   whether a recorded owner is alive.
//! - `claim_identity_process_limits.rs`:
//!   task limits,
//!   case widths and diagnostics.

/// What:
///  JavaScript number parsing and rendering shared by the claim identity modules.
/// Why:
///  Status ids,
///  cgroup limits and environment values follow JavaScript number rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(text); String(value);
/// ```
pub mod claim_identity_number_text;

/// What:
///  Typed tooling and system failures of the claim identity modules.
/// Why:
///  Application refusals keep exact sentences while system errors keep Node codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
pub mod claim_identity_errors;

/// What:
///  Read-only filesystem access for process and cgroup readers.
/// Why:
///  Production reads the host paths while tests hand in disposable fake trees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile, readlink, readdir } from 'node:fs/promises';
/// ```
pub mod claim_identity_proc_files;

/// What:
///  Claim record text,
///  claim paths and claim generation listings.
/// Why:
///  A claim file records a released owner or a process identity in one text grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { encodeClaimRecord, decodeClaimRecord, claimPath, listGenerations } from './claim-record.ts';
/// ```
pub mod claim_identity_record;

/// What:
///  Process identity reads for start time,
///  birth text,
///  boot id and PID namespace.
/// Why:
///  A process id alone is reused and meaningful only inside its PID namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startTicksFromStat, parseBirth, readBootId, readProcessBirth, readPidNamespace, currentProcessIdentity } from './process-identity.ts';
/// ```
pub mod claim_identity_process_identity;

/// What:
///  Search visible process entries for an owner from another PID namespace.
/// Why:
///  Only a matching inner id and start time or a complete view can decide the owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { innerPidFromStatus, scanForOwner } from './foreign-process-scan.ts';
/// ```
pub mod claim_identity_foreign_process_scan;

/// What:
///  Liveness judgement for a recorded claim owner.
/// Why:
///  No file age ends a claim;
///  evidence about the recorded process does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { liveOwnerPid, noLiveOwner } from './claim-liveness.ts';
/// ```
pub mod claim_identity_claim_liveness;

/// What:
///  Process limits,
///  test case widths and process-limit diagnostics.
/// Why:
///  A control group counts threads as well as processes and bounds concurrent cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nearestPidsLimit, ownPidsLimit, casesWithin, casesWithinRun, processLimitMessage, mentionsProcessLimit } from './process-limits.ts';
/// ```
pub mod claim_identity_process_limits;
