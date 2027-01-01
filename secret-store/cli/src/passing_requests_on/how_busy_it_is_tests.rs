//! What:
//! Waiting until nothing happens any more.
//! Why:
//! The service must never stop under an open connection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('how busy it is', () => {});
//! ```

/// What:
/// A value that several owners share.
/// Why:
/// The task that waits needs its own share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object can be shared.
/// ```
use std::sync::Arc;

/// What:
/// A length of time.
/// Why:
/// The tests turn a clock of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// A clock that a test can turn.
/// Why:
/// Nobody has to wait for real hours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mock } from 'node:test';
/// ```
use tokio::time::{
    Instant,
    sleep,
};

/// What:
/// The type under test.
/// Why:
/// Every test begins and ends some work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Work } from './how_busy_it_is.ts';
/// ```
use super::Work;

/// How long the tests wait for quiet.
/// The clock of a test jumps over it.
const QUIET: Duration = Duration::from_secs(60);

/// Without any work the waiting ends right after the time.
#[tokio::test(start_paused = true)]
async fn quiet_from_the_start() {
    let begun: Instant = Instant::now();
    Arc::new(Work::default()).nothing_for(QUIET).await;
    assert_eq!(begun.elapsed(), QUIET);
}

/// An open connection holds the end up for as long as it lasts,
/// and the time starts when it ends.
#[tokio::test(start_paused = true)]
async fn an_open_connection_counts() {
    let work: Arc<Work> = Arc::new(Work::default());
    let open = work.begin();
    tokio::spawn(async move {
        sleep(QUIET * 5).await;
        drop(open);
    });
    let begun: Instant = Instant::now();
    work.nothing_for(QUIET).await;
    assert_eq!(begun.elapsed(), QUIET * 6);
}

/// A short connection just before the end starts the time anew.
#[tokio::test(start_paused = true)]
async fn a_short_connection_starts_anew() {
    let work: Arc<Work> = Arc::new(Work::default());
    let other: Arc<Work> = Arc::clone(&work);
    tokio::spawn(async move {
        sleep(QUIET / 2).await;
        drop(other.begin());
    });
    let begun: Instant = Instant::now();
    work.nothing_for(QUIET).await;
    assert_eq!(begun.elapsed(), QUIET / 2 + QUIET);
}
