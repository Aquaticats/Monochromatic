//! What:
//!  Shared helpers for the deferred-origin guest driver's fixture controls.
//! Why:
//!  Both integration test files read the committed reference corpus and need
//!  the same disposable case setup,
//!  native stand-ins and record builders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { runCase } from './support.ts';
//! ```

/// Fixture reading,
/// normalization and record builders.
pub mod check_guest_deferred_origin_fixture;

/// Capturing whole-run reporter for fixture comparisons.
pub mod check_guest_deferred_origin_reporter;

/// Installing the native stand-in links in one fixed PATH folder.
pub mod check_guest_deferred_origin_stand_in;

/// One disposable fixture case's setup,
/// execution and actual record.
pub mod check_guest_deferred_origin_case;
