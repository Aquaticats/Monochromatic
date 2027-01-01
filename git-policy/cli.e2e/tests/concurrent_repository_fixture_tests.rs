//! What:
//!  Fixture-driven integration controls for the concurrent scenario repository port.
//! Why:
//!  The captured TypeScript corpus pins repository setup,
//!  real Git commands and wrapper selection before removal of the old implementation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './repository-fixture.ts' and compare with the captured corpus
//! ```

use monochromatic_empty_home as _;

/// Load the shared support modules and test modules of this integration binary.
/// What:
///     `concurrent_repository_fixture_support` owns the disposable command harness,
///     fixture readers and captured-case tests.
/// Why:
///     Each support file stays under the package's code-line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './concurrent_repository_fixture_support/mod.ts';
/// ```
mod concurrent_repository_fixture_support;
