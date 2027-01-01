//! What:
//!  Constants shared by the scenario preparation steps.
//! Why:
//!  The TypeScript `scenario-setup-fixture.ts` names the hook events its setup
//!  commits disable and the per-commit trace change cap once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const ALL_HOOK_EVENTS: readonly HookEvent[] = ['pre-commit', 'prepare-commit-msg', 'commit-msg', 'post-commit'];
//! export const TRACE_MAX_CHANGES = 16;
//! ```

/// What:
///  The imported hook event type.
/// Why:
///  This module exposes the suite's closed set of four Git hook events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HookEvent } from './hook-program-fixture.ts';
/// ```
use crate::commit_helper_hook_program::HookEvent;

/// What:
///  Every commit hook event the hook scenarios install.
/// Why:
///  Setup commits disable all four events in this order before committing with real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ALL_HOOK_EVENTS: readonly HookEvent[] = ['pre-commit', 'prepare-commit-msg', 'commit-msg', 'post-commit'];
/// ```
pub const ALL_HOOK_EVENTS: [HookEvent; 4] = HookEvent::ALL;

/// What:
///  Per-commit change cap for trace replay.
/// Why:
///  Trace replay scenarios plan the same change limit as the TypeScript suite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const TRACE_MAX_CHANGES = 16;
/// ```
pub const TRACE_MAX_CHANGES: usize = 16;
