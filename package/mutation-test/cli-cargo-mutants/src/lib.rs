//! Shared Rust support for mutation testing.
//!
//! Keeps the shared mutation operations separate from the Git-specific controls.
//! See the accepted comparison and removal protocol in
//! `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// What:
///  Fixed record names,
///  exit statuses and protocol values of mutation campaigns.
/// Why:
///  Ledger,
///  protocol and report modules share one spelling for every persistent record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as constants from './constants.ts';
/// ```
pub mod campaign_record_constants;

/// What:
///  The shared failure type with JavaScript error names and Node error codes.
/// Why:
///  Record readers and writers must keep the exact refusal behavior TypeScript provided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class CargoMutantsToolingError extends Error {}
/// ```
pub mod campaign_record_error;

/// What:
///  The insertion-ordered JSON value tree and its JavaScript-compatible writers.
/// Why:
///  Campaign identity and composed outcomes compare byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(value, null, 2) + '\n'
/// ```
pub mod campaign_record_json;

/// What:
///  The JSON parser that fills the insertion-ordered value tree.
/// Why:
///  Record files need JavaScript `JSON.parse` semantics and key order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text)
/// ```
pub mod campaign_record_json_parse;

/// What:
///  JavaScript-compatible compact and pretty writers for the ordered JSON tree.
/// Why:
///  Campaign keys and evidence files need exact JSON.stringify bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(value, null, 2) + '\n'
/// ```
pub mod campaign_record_json_write;

/// What:
///  A self-contained SHA-256 digest for campaign keys.
/// Why:
///  The package's locked dependencies hold no hash library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // createHash('sha256').update(text).digest('hex')
/// ```
pub mod campaign_record_sha256;

/// What:
///  The path join helper used by every record module.
/// Why:
///  Evidence and attempt paths join the way Node's `path.join` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { join } from 'node:path';
/// ```
pub mod campaign_record_path;

/// What:
///  The one-pass and two-pass campaign modes.
/// Why:
///  Identity records and resume checks name the mode without magic numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passes?: 2
/// ```
pub mod campaign_record_passes;

/// What:
///  The scored mutant names grouped by outcome,
///  with count and union helpers.
/// Why:
///  Readers,
///  seeds and reports share one typed record for the four outcome lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type ScoredNames = { caught: string[]; missed: string[]; timeout: string[]; unviable: string[] };
/// ```
pub mod campaign_record_scored_names;

/// What:
///  Shared text and JSON file reads for campaign records.
/// Why:
///  Record readers decode and parse files with one failure classification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await readFile(path, 'utf8'); JSON.parse(text);
/// ```
pub mod campaign_record_files;

/// What:
///  The campaign key,
///  identity record,
///  attempt directories and scored list readers.
/// Why:
///  A campaign finds and resumes its evidence directory through these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as ledger from './campaign-ledger.ts';
/// ```
pub mod campaign_record_ledger;

/// What:
///  The started-marker protocol record of an attempt directory.
/// Why:
///  A later reader distinguishes attempts made by a marker-aware runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // recordStartedMarkerProtocol(attemptDirectory)
/// ```
pub mod campaign_record_protocol;

/// What:
///  Readers and copiers of per-attempt report files.
/// Why:
///  Report composition reads outcomes and copies logs,
///  diffs and the mutant list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as attempts from './campaign-report-attempts.ts';
/// ```
pub mod campaign_record_report_attempts;

/// What:
///  The composed campaign report and cumulative status.
/// Why:
///  Callers read one report and status after every attempt or two passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as report from './campaign-report.ts';
/// ```
pub mod campaign_record_report;

/// What:
///  The resume record reader and writer for the next campaign attempt.
/// Why:
///  Opening an attempt reads earlier scored names and seeds the names to leave out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const attempt = await openAttempt({ evidence, inherited });
/// ```
pub mod campaign_record_resume;
