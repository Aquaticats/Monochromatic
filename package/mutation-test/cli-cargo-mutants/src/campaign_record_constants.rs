//! What:
//!  Fixed file names,
//!  exit statuses and protocol values used by the campaign record modules.
//! Why:
//!  One capture elsewhere can use the same record layout without repeating bare strings or numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export const reportDirectoryName = 'mutants.out';
//! ```

/// What:
///  `REPORT_DIRECTORY_NAME` is the directory below a campaign or attempt directory where cargo-mutants writes its output.
///       `&str` borrows static text because the name never changes and needs no allocation.
/// Why:
///  Every list,
///  outcome file and composed report lives under this one name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const reportDirectoryName = 'mutants.out';
/// ```
pub const REPORT_DIRECTORY_NAME: &str = "mutants.out";

/// What:
///  `CAUGHT_LIST_NAME` is the list file cargo-mutants appends caught mutant names to.
/// Why:
///  The report reader and writer address each outcome list by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scoredListNames[0]
/// ```
pub const CAUGHT_LIST_NAME: &str = "caught.txt";

/// What:
///  `MISSED_LIST_NAME` is the list file cargo-mutants appends missed mutant names to.
/// Why:
///  The report reader and writer address each outcome list by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scoredListNames[1]
/// ```
pub const MISSED_LIST_NAME: &str = "missed.txt";

/// What:
///  `TIMEOUT_LIST_NAME` is the list file cargo-mutants appends timed-out mutant names to.
/// Why:
///  The report reader and writer address each outcome list by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scoredListNames[2]
/// ```
pub const TIMEOUT_LIST_NAME: &str = "timeout.txt";

/// What:
///  `UNVIABLE_LIST_NAME` is the list file cargo-mutants appends unviable mutant names to.
/// Why:
///  The report reader and writer address each outcome list by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scoredListNames[3]
/// ```
pub const UNVIABLE_LIST_NAME: &str = "unviable.txt";

/// What:
///  `SCORED_LIST_NAMES` lists the four scored outcome list names in report order.
///       `[&str; 4]` is a fixed-size array (siblings `Vec<&str>` and `&[&str]`);
///  the count is fixed by the four outcomes so no heap allocation is needed.
/// Why:
///  Reading,
///  seeding and composing walk the four lists in one stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const scoredListNames = ['caught.txt', 'missed.txt', 'timeout.txt', 'unviable.txt'] as const;
/// ```
pub const SCORED_LIST_NAMES: [&str; 4] = [
    CAUGHT_LIST_NAME,
    MISSED_LIST_NAME,
    TIMEOUT_LIST_NAME,
    UNVIABLE_LIST_NAME,
];

/// What:
///  `SEED_FILE_NAME` is the file cargo-mutants `--iterate` reads to skip already scored mutants.
/// Why:
///  A resumed attempt seeds every earlier outcome into this one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seedFileName = 'previously_caught.txt';
/// ```
pub const SEED_FILE_NAME: &str = "previously_caught.txt";

/// What:
///  `ATTEMPT_PREFIX` starts every per-attempt directory name.
/// Why:
///  The ledger lists and numbers attempt directories by this prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attemptPrefix = 'attempt-';
/// ```
pub const ATTEMPT_PREFIX: &str = "attempt-";

/// What:
///  `ATTEMPT_DIGITS` is the number of zero-padded digits an attempt directory name carries.
///       `usize` is the index and length type of Rust slices and `String::pad_start`-like padding (siblings `u32`,
///  `u64`).
/// Why:
///  Attempt directories sort lexicographically in attempt order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attemptDigits = 3;
/// ```
pub const ATTEMPT_DIGITS: usize = 3;

/// What:
///  `CAMPAIGN_KEY_LENGTH` is the number of hexadecimal digits kept from the campaign SHA-256 digest.
///       `usize` is the length type used to slice the digest string (siblings `u32`,
///  `u64`).
/// Why:
///  Every product and the fixture corpus expect a twelve-digit key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const campaignKeyLength = 12;
/// ```
pub const CAMPAIGN_KEY_LENGTH: usize = 12;

/// What:
///  `WORLD_WRITABLE_MODE` is the permission bits that let a container user write attempt report directories.
///       `u32` holds Unix mode bits (siblings `u16`,
///  `i32`).
/// Why:
///  The container user can differ from the host user in campaign images.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worldWritableMode = 0o777;
/// ```
pub const WORLD_WRITABLE_MODE: u32 = 0o777;

/// What:
///  `MISSED_EXIT_STATUS` is cargo-mutants' exit status when mutants were missed and none timed out.
///       `i32` matches process exit statuses (siblings `u8`,
///  `u32`).
/// Why:
///  A finished campaign's status follows its whole report,
///  not the last attempt alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const missedExitStatus = 2;
/// ```
pub const MISSED_EXIT_STATUS: i32 = 2;

/// What:
///  `TWO_PASS_COUNT` is the number of passes recorded for a two-pass campaign.
///       `i64` is the JSON integer type written into `campaign.json` (siblings `u8`,
///  `u32`).
/// Why:
///  The identity record writes the number two and compares parsed passes with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // passes: 2
/// ```
pub const TWO_PASS_COUNT: i64 = 2;

/// What:
///  `TIMEOUT_EXIT_STATUS` is cargo-mutants' exit status when at least one mutant timed out.
/// Why:
///  Timeout wins over missed mutants when the campaign status is computed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const timeoutExitStatus = 3;
/// ```
pub const TIMEOUT_EXIT_STATUS: i32 = 3;

/// What:
///  `ATTEMPT_PROTOCOL_FILE_NAME` is the per-attempt record that says its runner writes the started marker.
/// Why:
///  The protocol record belongs to one attempt and never vouches for an older runner's attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const attemptProtocolFile = 'attempt-protocol.json';
/// ```
pub const ATTEMPT_PROTOCOL_FILE_NAME: &str = "attempt-protocol.json";

/// What:
///  `STARTED_MARKER_PROTOCOL_VERSION` is the protocol version recorded in the attempt protocol file.
///       `u8` is a small unsigned integer (siblings `u32`,
///  `u64`);
///  the version number is only compared and written as JSON,
///  so one byte is enough.
/// Why:
///  A future protocol change can recognize attempts written under this version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const startedMarkerProtocolVersion = 1;
/// ```
pub const STARTED_MARKER_PROTOCOL_VERSION: u8 = 1;

/// What:
///  `IDENTITY_FILE_NAME` is the campaign directory's identity record.
/// Why:
///  The shortened key prefix can clash,
///  so the file refuses a directory belonging to another campaign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(evidence, 'campaign.json')
/// ```
pub const IDENTITY_FILE_NAME: &str = "campaign.json";

/// What:
///  `OUTCOMES_FILE_NAME` is the cargo-mutants outcome record inside a report directory.
/// Why:
///  Attempt reports and the composed report both use this file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(attempt, reportDirectoryName, 'outcomes.json')
/// ```
pub const OUTCOMES_FILE_NAME: &str = "outcomes.json";

/// What:
///  `MUTANTS_FILE_NAME` is the cargo-mutants list of every mutant a campaign planned.
/// Why:
///  The plan count and the composed report copy read this one file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(attempt, reportDirectoryName, 'mutants.json')
/// ```
pub const MUTANTS_FILE_NAME: &str = "mutants.json";

/// What:
///  `LOG_DIRECTORY_NAME` is the report subdirectory that cargo-mutants appends run logs to.
/// Why:
///  The composed report carries the later attempt's log files alongside earlier ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // copySubdirectory({ attempts, composed, name: 'log' })
/// ```
pub const LOG_DIRECTORY_NAME: &str = "log";

/// What:
///  `DIFF_DIRECTORY_NAME` is the report subdirectory that keeps mutant diffs.
/// Why:
///  The composed report carries the later attempt's diffs alongside earlier ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // copySubdirectory({ attempts, composed, name: 'diff' })
/// ```
pub const DIFF_DIRECTORY_NAME: &str = "diff";
