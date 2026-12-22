//! What:
//!  Additional controls for cancellation,
//!  the last look after settlement and deadline shortening of the ID file wait.
//! Why:
//!  The captured cases show the outcomes,
//!  while these controls exercise a pending client that settles during a long bound
//!  and an injectable clock that proves the wait never sleeps past its deadline.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await containerIdWhenWritten({ cidFile, ended: delayed, deadlineMilliseconds: 120_000 });
//! ```

/// Import the wait functions,
/// constants and outcome type.
use git_policy_cli_container_tests::image_retention_container_id_file::{
    CONTAINER_ID_DEADLINE_MILLISECONDS,
    ContainerIdWait,
    container_id_when_written,
    container_id_when_written_with,
};
/// Import the shared fixture helpers.
use crate::image_retention_corpus_values::{
    disposable_parent,
    sample_container_id,
};
/// Import future and interior mutability helpers for the synthetic clock.
use std::cell::Cell;
use std::cell::RefCell;
use std::future::Ready;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

/// Milliseconds a cancelled client waits before settling in these controls.
///
/// What:
///     a short delay far below the wait's 25 ms poll interval.
/// Why:
///     the client must settle while an interval is still pending to prove cancellation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const delay = 5;
/// ```
const CANCELLATION_DELAY_MILLISECONDS: u64 = 5;

/// Seconds the outer test timeout allows a cancellation result to return.
///
/// What:
///     a bound above the cancellation delay and far below the 120,000 ms deadline.
/// Why:
///     ignoring cancellation would otherwise hold the test for the whole deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // timeout(5000, wait)
/// ```
const OUTER_CANCELLATION_BOUND_SECONDS: u64 = 5;

/// Milliseconds used for a synthetic deadline shorter than the poll cap.
///
/// What:
///     twenty milliseconds,
///     below the captured 25 ms poll interval.
/// Why:
///     the wait must shorten its interval to the remaining twenty milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const boundMilliseconds = 20;
/// ```
const SHORT_DEADLINE_MILLISECONDS: u64 = 20;

/// Prove a client that settles during the wait returns at once without the deadline.
///
/// What:
///     starts a client future that settles after the short delay and waits under a five second outer bound.
/// Why:
///     cancellation must stop the wait instead of holding the gate for 120 seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await containerIdWhenWritten({ cidFile, ended: delayed })).toEqual({ kind: 'client-ended' });
/// ```
#[tokio::test]
async fn cancellation_ends_the_wait_before_the_long_deadline() {
    // What: `parent` is the crate build folder for disposable trees.
    // Why:  the ID file fixture never uses `/tmp`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = disposableParent();
    // ```
    let parent: PathBuf = disposable_parent();
    let case_dir =
        tempfile::tempdir_in(parent.as_path()).expect("cancellation case folder is made");
    let cid_path: PathBuf = case_dir.path().join("cid");
    let delay: Duration = Duration::from_millis(CANCELLATION_DELAY_MILLISECONDS);
    let ended = async move {
        tokio::time::sleep(delay).await;
    };
    let outer = Duration::from_secs(OUTER_CANCELLATION_BOUND_SECONDS);
    let waited: ContainerIdWait = tokio::time::timeout(
        outer,
        container_id_when_written(
            cid_path.as_path(),
            ended,
            CONTAINER_ID_DEADLINE_MILLISECONDS,
        ),
    )
    .await
    .expect("cancellation returns before the outer bound")
    .expect("cancellation wait succeeds");
    assert_eq!(waited, ContainerIdWait::ClientEnded);
}

/// Prove the last look after a client settles still reads an ID written just before.
///
/// What:
///     the client future writes the captured ID after the short delay and settles.
/// Why:
///     a fast client's ID must not be lost when the settlement wins the race.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await containerIdWhenWritten({ cidFile, ended: writer })).toEqual({ kind: 'written', id });
/// ```
#[tokio::test]
async fn cancellation_last_look_reads_a_just_written_id() {
    let parent: PathBuf = disposable_parent();
    let case_dir =
        tempfile::tempdir_in(parent.as_path()).expect("last-look case folder is made");
    let cid_path: PathBuf = case_dir.path().join("cid");
    let expected_id: String = sample_container_id();
    let write_path: PathBuf = cid_path.clone();
    let write_text: String = format!("{}\n", expected_id);
    let delay: Duration = Duration::from_millis(CANCELLATION_DELAY_MILLISECONDS);
    let ended = async move {
        tokio::time::sleep(delay).await;
        fs::write(write_path.as_path(), write_text)
            .expect("the client future writes its ID before settling");
    };
    let outer = Duration::from_secs(OUTER_CANCELLATION_BOUND_SECONDS);
    let waited: ContainerIdWait = tokio::time::timeout(
        outer,
        container_id_when_written(
            cid_path.as_path(),
            ended,
            CONTAINER_ID_DEADLINE_MILLISECONDS,
        ),
    )
    .await
    .expect("last look returns before the outer bound")
    .expect("last look wait succeeds");
    assert_eq!(
        waited,
        ContainerIdWait::Written {
            id: expected_id,
        }
    );
}

/// Prove the injectable clock stops at the deadline with a shortened interval.
///
/// What:
///     advances a synthetic clock by the interval closure and expects one 20 ms wait then Deadline.
/// Why:
///     the wait must never sleep past its deadline or call a longer interval than remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await containerIdWhenWritten({
///   cidFile, ended: pending, deadlineMilliseconds: 20,
///   wait: async (ms) => { calls.push(ms); now += ms; },
/// })).toEqual({ kind: 'deadline' });
/// ```
#[tokio::test]
async fn synthetic_clock_shortens_the_interval_and_returns_deadline() {
    let parent: PathBuf = disposable_parent();
    let case_dir =
        tempfile::tempdir_in(parent.as_path()).expect("synthetic deadline folder is made");
    let cid_path: PathBuf = case_dir.path().join("cid");
    let now_value: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let calls: Rc<RefCell<Vec<u64>>> = Rc::new(RefCell::new(Vec::new()));
    let now_handle: Rc<Cell<u64>> = Rc::clone(&now_value);
    let calls_handle: Rc<RefCell<Vec<u64>>> = Rc::clone(&calls);
    let wait = move |milliseconds: u64| -> Ready<()> {
        calls_handle.borrow_mut().push(milliseconds);
        now_handle.set(now_handle.get().saturating_add(milliseconds));
        return std::future::ready(());
    };
    let mut now = || -> u64 {
        return now_value.get();
    };
    let ended = std::future::pending::<()>();
    let waited: ContainerIdWait = container_id_when_written_with(
        cid_path.as_path(),
        ended,
        SHORT_DEADLINE_MILLISECONDS,
        wait,
        &mut now,
    )
    .await
    .expect("synthetic deadline wait succeeds");
    assert_eq!(waited, ContainerIdWait::Deadline);
    assert_eq!(
        *calls.borrow(),
        vec![SHORT_DEADLINE_MILLISECONDS],
        "the interval is shortened from the poll cap to the remaining deadline"
    );
}
