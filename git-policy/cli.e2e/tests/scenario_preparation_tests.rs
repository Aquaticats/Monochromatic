//! What:
//!  Fixture-driven controls for the scenario preparation Rust port.
//! Why:
//!  The captured TypeScript corpus pins seed commits,
//!  amend bases,
//!  partial staging and the staging queue before the TypeScript is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // compare scenario-setup-fixture.ts and staging-one-at-a-time-fixture.ts with fixtures/scenario-preparation
//! ```

use monochromatic_empty_home as _;

/// Load the shared support modules and captured-case controls.
/// What:
///     `scenario_preparation_support` owns the disposable Git harness,
///     recording stand-ins and captured-case assertions.
/// Why:
///     One support module keeps every Rust test file under the package line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './scenario-preparation-support/mod.ts';
/// ```
mod scenario_preparation_support;
