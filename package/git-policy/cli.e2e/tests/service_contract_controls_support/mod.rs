//! What:
//!  Shared fixture and guard support for the service contract controls.
//! Why:
//!  The lease,
//!  socket path and service word controls read one committed reference and keep their
//!  rejection checks in small named functions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as support from './service-contract-controls-support/mod.ts';
//! ```

/// Expose the typed reference fixture and its field records.
/// What:
///     `service_contract_fixture` parses the committed TypeScript capture into typed records.
/// Why:
///     Every control compares the live Rust declarations against one durable reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as fixture from './fixture.ts';
/// ```
#[path = "fixture.rs"]
pub(crate) mod fixture;

/// Expose the small guards and production conversion helpers.
/// What:
///     The guards decide equality or dispatch acceptance and the conversion wraps the
///     linked wrapper lease.
/// Why:
///     Tests call each guard with allowed and rejected inputs so a vacuous assertion is visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as guards from './guards.ts';
/// ```
#[path = "guards.rs"]
pub(crate) mod guards;
