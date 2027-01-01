//! What:
//!     Controls for notice claiming and retrying in `delivery.rs`.
//! Why:
//!     A claim that is interrupted by a dead recipient process
//!     must be retried only once and then reported as uncertain,
//!     so a wall notice is neither lost nor delivered twice forever.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('delivery', () => { ... });
//! ```

/// Everything of the delivery module under test.
/// `super` is the module that declared this test module,
/// so `claim`,
/// `ack` and `Signals` come into scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as delivery from './delivery.ts';
/// ```
use super::*;
/// The database schema initializer the tests use to build an in-memory wall.
/// What:
///     `store` is the crate's own module that creates the SQLite tables posts,
///     sessions,
/// names and deliveries.
/// Why:
///     Claiming and sending notices query those tables,
///     and `store::send` creates the queued rows this test claims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as store from './store.ts';
/// ```
use crate::store;

/// What:
///     Sends one passive group notice and one direct notice to a session,
///     interrupts both claims by faking a reused process identity,
///     and checks that only the unacknowledged direct notice is retried once.
/// Why:
///     The recipient may crash between claiming notices and acknowledging them,
///     and the wall must neither drop the notice nor retry it without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a lost claim retries at most once for the same run', () => { ... });
/// ```
#[test]
fn a_lost_claim_retries_at_most_once_for_the_same_run() -> Result<()> {
    let mut db = Connection::open_in_memory()?;
    store::init(&db)?;
    let pid = std::process::id();
    let run = sessions::register(
        &db,
        sessions::Registration {
            agent: "claude",
            id: "current",
            name: Some("fern"),
            pid,
            wake: "file",
            endpoint: "",
        },
    )?;
    let runtime = tempfile::tempdir()?;
    let mut signals = Signals::default();
    store::send(
        &mut db,
        sessions::Sender::Shell,
        &["@claude".into()],
        Some("Passive"),
        None,
    )?;
    assert!(claim(&db, run, pid, true)?.is_empty());
    store::send(
        &mut db,
        sessions::Sender::Shell,
        &["@fern".into()],
        Some("Direct"),
        None,
    )?;
    let first = claim(&db, run, pid, true)?;
    assert_eq!(first.len(), 2);
    assert!(first[0].wake && !first[1].wake);
    ack(&db, run, &[first[1].id])?;
    // A PID reused by a different process must count as a lost claim.
    let interrupt = "UPDATE deliveries SET birth='previous process' WHERE state='claimed'";
    db.execute(interrupt, [])?;
    signals.tick(&db, runtime.path())?;
    let retry = claim(&db, run, pid, true)?;
    assert_eq!(retry.len(), 1);
    assert_eq!(first[0].id, retry[0].id);
    db.execute(interrupt, [])?;
    signals.tick(&db, runtime.path())?;
    assert!(claim(&db, run, pid, true)?.is_empty());
    assert!(crate::history::status(&db, first[0].id)?.contains("uncertain"));
    return Ok(());
}
