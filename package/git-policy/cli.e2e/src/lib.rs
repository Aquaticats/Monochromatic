//! Git wrapper end-to-end tests.
//!
//! Replays a fixed concurrent schedule and verifies child effects against the wrapper's command definitions.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// What:
///  Declares the JavaScript number rules shared by the trace parsers and the limit check.
/// Why:
///  The reference implementation reads counts and sizes through `Number` and `Number.isSafeInteger`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { jsNumber, safeIntegerFromNumber } from './commit_shape_js_number.ts';
/// ```
pub mod commit_shape_js_number;
/// What:
///  Declares the `git log --raw --numstat -z` parser.
/// Why:
///  The miner and its malformed-input controls need the pure log parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseCommitShapeLog } from './commit-shape-log-fixture.ts';
/// ```
pub mod commit_shape_log_parser;
/// What:
///  Declares the shared trace error type.
/// Why:
///  Blob sizes and the trace reader raise one named rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommitShapeTraceError } from './commit-shape-trace-fixture.ts';
/// ```
pub mod commit_shape_trace_error;
/// What:
///  Declares blob ID collection and batch-check parsing.
/// Why:
///  The miner asks Git for every needed blob size in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectBlobOids, parseBlobSizes } from './commit-shape-trace-fixture.ts';
/// ```
pub mod commit_shape_blob_sizes;
/// What:
///  Declares the anonymized trace model and its one-commit-per-line writer.
/// Why:
///  The miner writes the trace format and the reader returns the same model.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anonymizeCommitShapes, serializeCommitShapeTrace } from './commit-shape-trace-fixture.ts';
/// ```
pub mod commit_shape_trace;
/// What:
///  Declares the trace reader and validator.
/// Why:
///  Formats kept in the repository are checked by both implementations on accepted and rejected inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { assertCommitShapeTrace } from './commit-shape-trace-fixture.ts';
/// ```
pub mod commit_shape_trace_reader;
/// What:
///  Declares the miner's option defaults and limit validation.
/// Why:
///  The CLI rejects bad `--limit` text with the captured `RangeError` message before reading Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseGeneratorOptions } from './commit-shape-trace-generator.ts';
/// ```
pub mod commit_shape_miner_options;
