//! What:
//!     The named settings of the `score` command:
//!     how many neighbours each place takes,
//!     the lowest similarity a candidate pair needs,
//!     how many search threads and request workers run,
//!     the threshold for the second reranker,
//!     the equal-text score,
//!     and how long one commit batch gathers answers.
//! Why:
//!     Every number the accepted plan names lives in one named constant with its source beside it,
//!     so tests and code never repeat a literal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scoringSettings.ts
//! export const NEAREST_NEIGHBOURS_PER_PLACE = 10;
//! export const MINIMUM_CANDIDATE_SIMILARITY = 0.5;
//! export const DEFAULT_SEARCH_THREADS = 4;
//! export const SECOND_MODEL_THRESHOLD = 0.65;
//! ```

/// Import `Duration` for the commit batch wait.
/// What:
///     `Duration` is a length of time;
///     its sibling `Instant` is a point on the monotonic clock.
/// Why:
///     The writer waits at most one named span before committing a batch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     How many nearest neighbours each place compares with.
/// Why:
///     Step 2 of "The method for places",
///     in `doc/planning/finding-prose-that-says-the-same-thing-twice.md`,
///     takes each place's ten nearest places in other files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEAREST_NEIGHBOURS_PER_PLACE = 10;
/// ```
pub const NEAREST_NEIGHBOURS_PER_PLACE: usize = 10;

/// What:
///     The lowest cosine similarity a neighbour needs to become a candidate pair.
/// Why:
///     Step 2 of "The method for places",
///     in `doc/planning/finding-prose-that-says-the-same-thing-twice.md`,
///     keeps the ten nearest places in other files only with a similarity of 0.5 or more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINIMUM_CANDIDATE_SIMILARITY = 0.5;
/// ```
pub const MINIMUM_CANDIDATE_SIMILARITY: f32 = 0.5;

/// What:
///     How many worker threads the neighbour search uses unless `--threads` is given.
/// Why:
///     The accepted plan's "Memory and time of the neighbour search" section says the tool uses four threads unless told otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_SEARCH_THREADS = 4;
/// ```
pub const DEFAULT_SEARCH_THREADS: usize = 4;

/// What:
///     The first model's average from which a pair is scored again by the second model.
/// Why:
///     The owner chose 0.65 on 2026-12-26,
///     after the first run over this repository:
///     42 percent of the pairs passed the first value,
///     0.55,
///     and the second model costs more than the first.
///     Every judged pair that the report shows passes 0.65
///     (`doc/planning/finding-prose-that-says-the-same-thing-twice.md`,
///     "Which pairs the second model reads").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND_MODEL_THRESHOLD = 0.65;
/// ```
pub const SECOND_MODEL_THRESHOLD: f64 = 0.65;

/// What:
///     The score of two places with the same text in different files.
/// Why:
///     The brief fixes a score of 1 for equal texts without asking Voyage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDENTICAL_TEXT_SCORE = 1.0;
/// ```
pub const IDENTICAL_TEXT_SCORE: f64 = 1.0;

/// What:
///     How many requests the score command sends at once unless `--requests-at-once` is given.
/// Why:
///     The brief records twelve requests at once and 5024 of them in 38 seconds without a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_REQUESTS_AT_ONCE = 12;
/// ```
pub const DEFAULT_REQUESTS_AT_ONCE: usize = 12;

/// What:
///     The most time one writer batch gathers answers before committing them.
/// Why:
///     The brief asks one thread to store several requests' answers in one transaction,
///     at most a second's worth:
///     the disks here are often busy and each SQLite commit waits for the disk,
///     and a power loss then costs at most a second of answers,
///     worth a fraction of a cent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCORE_COMMIT_BATCH_WAIT = 1000; // milliseconds
/// ```
pub const SCORE_COMMIT_BATCH_WAIT: Duration = Duration::from_secs(1);
