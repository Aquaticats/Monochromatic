//! What:
//!  Replays the committed fuzz plan input fixtures against the Rust port.
//! Why:
//!  Every captured TypeScript answer,
//!  rejection path and copied tree must keep its result before the old implementation is removed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './fuzz_options_options.ts';
//! // import './fuzz_options_images.ts';
//! ```

use monochromatic_empty_home as _;

/// What:
///  Shared JSON and disposable fixture tree helpers for the fuzz plan replays.
/// Why:
///  Each replay test shares one set of typed fixture accessors and tree writers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './fuzz_options_support';
/// ```
#[path = "fuzz_options_fixture_cases/fuzz_options_support.rs"]
mod fuzz_options_support;

/// What:
///  The `fuzz-options.ts` option parser replay.
/// Why:
///  Accepted values and rejected command lines are compared with the captured fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz-options.unit.test.ts';
/// ```
#[path = "fuzz_options_fixture_cases/fuzz_options_options.rs"]
mod fuzz_options_options;

/// What:
///  The `fuzz-images.ts` image selection and container bound replay.
/// Why:
///  Image tag fallback and argument orders are compared with the captured fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz-images.unit.test.ts';
/// ```
#[path = "fuzz_options_fixture_cases/fuzz_options_images.rs"]
mod fuzz_options_images;

/// What:
///  The `native-wrapper-snapshot.ts` crate and entry list replay.
/// Why:
///  The copy input table must keep the captured wrapper source list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './native-wrapper-snapshot.unit.test.ts';
/// ```
#[path = "fuzz_options_fixture_cases/fuzz_options_snapshot.rs"]
mod fuzz_options_snapshot;

/// What:
///  The `fuzz-inputs.ts` PATH executable discovery replay.
/// Why:
///  Candidate order,
///  modes and not-found refusal are compared with the captured fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz-inputs.unit.test.ts';
/// ```
#[path = "fuzz_options_fixture_cases/fuzz_options_executable.rs"]
mod fuzz_options_executable;

/// What:
///  The `fuzz-inputs.ts` input copy replay.
/// Why:
///  The copied manifest and both refusal sentences are compared with the captured fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './fuzz-inputs.unit.test.ts';
/// ```
#[path = "fuzz_options_fixture_cases/fuzz_options_copy_inputs.rs"]
mod fuzz_options_copy_inputs;

/// What:
///  The `source-file-of-module.ts` module discovery replay.
/// Why:
///  Accepted paths,
///  refusals and the finder cache are compared with the captured fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './source-file-of-module.unit.test.ts';
/// ```
#[path = "fuzz_options_fixture_cases/fuzz_options_source_file.rs"]
mod fuzz_options_source_file;

/// What:
///  The verification-reader snapshot entries the fuzz copies add beside the wrapper entries.
/// Why:
///  The fuzz sidecar links these crates and their compile-time assets in build and planted copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // assert.deepEqual(verificationSnapshotEntries({ packageRoot, context }), expected);
/// ```
#[path = "fuzz_options_fixture_cases/fuzz_options_verification_inputs.rs"]
mod fuzz_options_verification_inputs;

/// What:
///  The files a verification crate embeds from outside its source folder,
///  each named by the snapshot table.
/// Why:
///  A copy without such a file does not compile,
///  which only the nightly fuzz run would show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // assert.deepEqual(embeddedOutsideSource(crate).filter(notInTable), []);
/// ```
#[path = "fuzz_options_fixture_cases/fuzz_options_files_a_crate_reads_while_it_compiles.rs"]
mod fuzz_options_files_a_crate_reads_while_it_compiles;
