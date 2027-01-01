//! What:
//!  Staging queue release controls after a throwing or panicking command.
//! Why:
//!  A failed staging command must still release the shared turn so the next command runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runInStagingOrder cases from trace-replay.unit.test.ts
//! ```

/// Import the captured TypeScript staging throw answer.
/// What:
///     `staging_throw_capture` returns the expected order,
///     caught message and resolution flags.
/// Why:
///     The error-return control compares its behavior with the current TypeScript queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stagingThrowCapture } from './fixture_cases.ts';
/// ```
use super::fixture_cases::staging_throw_capture;
/// Import the one-at-a-time staging queue under test.
/// What:
///     `StagingQueue` owns the shared turn and `run_in_staging_order` awaits it around one command.
/// Why:
///     The controls enter through the real queue functions used by trace execution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runInStagingOrder, type StagingQueue } from './staging-one-at-a-time-fixture.ts';
/// ```
use git_policy_cli_e2e::scenario_preparation_staging_queue::{
    StagingQueue,
    run_in_staging_order,
};
/// Import shared ownership and recorded order containers.
/// What:
///     `Arc` shares the queue and event order with spawned tasks,
///     and `Mutex` protects the event order vector.
/// Why:
///     Both commands run as tasks that record their start order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const queue = { tail: Promise.resolve() };
/// const order: string[] = [];
/// ```
use std::sync::{
    Arc,
    Mutex,
};
/// Import the duration for the test bound.
/// What:
///     `Duration` expresses the maximum wait for a staging task to finish.
/// Why:
///     A leak of the turn after a throw or panic must fail boundedly instead of hanging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_WAIT_LIMIT_MS = 5000;
/// ```
use std::time::Duration;
/// Import one-shot channels for deterministic barriers.
/// What:
///     `oneshot` sends one signal from a command or task to the test.
/// Why:
///     The first command is held until the test releases it and the second is queued first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let release: () => void;
/// const released = new Promise((resolve) => { release = resolve; });
/// ```
use tokio::sync::oneshot;

/// What:
///  Maximum wait for one staging task in these controls.
/// Why:
///  A broken turn release fails with a named timeout instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_WAIT_LIMIT_MS = 5000;
/// ```
const TEST_WAIT_LIMIT: Duration = Duration::from_secs(5);

/// What:
///  Read the recorded command order behind its lock.
/// Why:
///  Both controls assert the exact start order after settlement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return [...order];
/// ```
fn recorded_order(order: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    let guard = order.lock().expect("the recorded order lock is healthy");
    return guard.clone();
}

/// What:
///  Check that a command returning an error releases the next staging turn.
/// Why:
///  The TypeScript test pins the caught error and the `first`,
///  `second` order after rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('releases the next staging turn when a staging command throws')
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn releases_next_staging_turn_when_a_staging_command_throws() {
    // What: Read the captured TypeScript staging throw answer.
    // Why: The order and caught message are compared with the reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = JSON.parse(...);
    // ```
    let expected = staging_throw_capture();
    // What: Create one shared staging queue.
    // Why: Both commands must compete for the same turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queue = { tail: Promise.resolve() };
    // ```
    let queue = Arc::new(StagingQueue::new());
    // What: Create the shared order log.
    // Why: Each command records its start to prove order and release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order: string[] = [];
    // ```
    let order: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    // What: Build the barrier that reports when the first command holds the turn.
    // Why: The test releases the first command only after it started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entered = Promise.withResolvers<void>();
    // ```
    let (entered_sender, entered_receiver) = oneshot::channel();
    let (release_sender, release_receiver) = oneshot::channel();
    // What: Share the queue and order with the first spawned command.
    // Why: A spawned task owns the borrowed queue until it settles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = runInStagingOrder({ queue, command: async () => { ... } });
    // ```
    let first_queue = Arc::clone(&queue);
    let first_order = Arc::clone(&order);
    let first = tokio::spawn(async move {
        return run_in_staging_order(&first_queue, async move {
            first_order
                .lock()
                .expect("the recorded order lock is healthy")
                .push(String::from("first"));
            let _ = entered_sender.send(());
            let _ = release_receiver.await;
            return Err::<(), &'static str>("planted staging failure");
        })
        .await;
    });
    entered_receiver
        .await
        .expect("the first command entered its turn");
    // What: Prepare a barrier reporting the second task has started.
    // Why: The second task queues behind the held first turn before release.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = runInStagingOrder({ queue, command: async () => { order.push('second'); } });
    // ```
    let (second_started_sender, second_started_receiver) = oneshot::channel();
    let second_queue = Arc::clone(&queue);
    let second_order = Arc::clone(&order);
    let second = tokio::spawn(async move {
        let _ = second_started_sender.send(());
        return run_in_staging_order(&second_queue, async move {
            second_order
                .lock()
                .expect("the recorded order lock is healthy")
                .push(String::from("second"));
            return Ok::<(), &'static str>(());
        })
        .await;
    });
    second_started_receiver
        .await
        .expect("the second task started");
    tokio::task::yield_now().await;
    // What: Confirm the second command has not run while the first holds the turn.
    // Why: The queue must serialize commands before the failure release is tested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(order).toEqual(['first']);
    // ```
    assert_eq!(recorded_order(&order), vec![String::from("first")]);
    release_sender
        .send(())
        .expect("the first release receiver is present");
    let first_result = tokio::time::timeout(TEST_WAIT_LIMIT, first)
        .await
        .expect("the first staging task joins within the bound")
        .expect("the first staging task joins");
    let second_result = tokio::time::timeout(TEST_WAIT_LIMIT, second)
        .await
        .expect("the second staging task joins within the bound")
        .expect("the second staging task joins");
    let caught = first_result.expect_err("the first staging command returns an error");
    // What: Compare the caught message with the captured TypeScript error.
    // Why: The error was propagated instead of swallowed by the queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(caught.message).toBe(expected.caught.message);
    // ```
    assert_eq!(caught, expected.caught.message);
    assert_eq!(expected.caught.name, "Error");
    assert!(expected.failed_rejected);
    // What: Confirm the second command resolved and both ran in order.
    // Why: A failed turn must release the next one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(secondResult).toBeUndefined();
    // expect(order).toEqual(['first', 'second']);
    // ```
    assert!(second_result.is_ok());
    assert!(expected.second_resolved);
    assert_eq!(recorded_order(&order), expected.order);
    assert_eq!(
        expected.name,
        "releases the next staging turn when a staging command throws"
    );
}

/// What:
///  Check that a panicking staging command still releases the next turn.
/// Why:
///  A panic unwinds through the queue guard,
///  and the next command must not stay blocked behind a dead task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('releases the next staging turn when a staging command throws')
/// ```
#[tokio::test(flavor = "multi_thread")]
async fn releases_next_staging_turn_when_a_staging_command_panics() {
    // What: Create one shared staging queue for the panic control.
    // Why: Both commands must use the same turn lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const queue = { tail: Promise.resolve() };
    // ```
    let queue = Arc::new(StagingQueue::new());
    // What: Create the shared event order log.
    // Why: The order proves the second command ran after the first unwound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const order: string[] = [];
    // ```
    let order: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    // What: Build deterministic entry and release barriers for the first command.
    // Why: The first command panics only after the test has seen it hold the turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entered = Promise.withResolvers<void>();
    // const release = Promise.withResolvers<void>();
    // ```
    let (entered_sender, entered_receiver) = oneshot::channel();
    let (release_sender, release_receiver) = oneshot::channel();
    // What: Spawn the first command that records entry and then panics.
    // Why: A panic must drop the turn guard and let the second task proceed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = runInStagingOrder({ queue, command: async () => { order.push('first'); throw new Error('planted staging panic'); } });
    // ```
    let first_queue = Arc::clone(&queue);
    let first_order = Arc::clone(&order);
    let first = tokio::spawn(async move {
        return run_in_staging_order(&first_queue, async move {
            first_order
                .lock()
                .expect("the recorded order lock is healthy")
                .push(String::from("first"));
            let _ = entered_sender.send(());
            let _ = release_receiver.await;
            panic!("planted staging panic");
        })
        .await;
    });
    entered_receiver
        .await
        .expect("the panicking command entered its turn");
    // What: Spawn the second command behind the first turn.
    // Why: It proves the queue remains usable after an unwind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = runInStagingOrder({ queue, command: async () => { order.push('second'); } });
    // ```
    let (second_started_sender, second_started_receiver) = oneshot::channel();
    let second_queue = Arc::clone(&queue);
    let second_order = Arc::clone(&order);
    let second = tokio::spawn(async move {
        let _ = second_started_sender.send(());
        return run_in_staging_order(&second_queue, async move {
            second_order
                .lock()
                .expect("the recorded order lock is healthy")
                .push(String::from("second"));
            return Ok::<(), &'static str>(());
        })
        .await;
    });
    second_started_receiver
        .await
        .expect("the second task started");
    tokio::task::yield_now().await;
    // What: Confirm the second command waits while the first holds the turn.
    // Why: The release assertion exercises the turn lock rather than a free queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(order).toEqual(['first']);
    // ```
    assert_eq!(recorded_order(&order), vec![String::from("first")]);
    release_sender
        .send(())
        .expect("the panicking release receiver is present");
    let first_join = tokio::time::timeout(TEST_WAIT_LIMIT, first)
        .await
        .expect("the panicking staging task joins within the bound")
        .expect_err("the first staging task panics");
    let second_result = tokio::time::timeout(TEST_WAIT_LIMIT, second)
        .await
        .expect("the second staging task joins within the bound")
        .expect("the second staging task joins");
    // What: Confirm the first task ended by panic and the second completed.
    // Why: Both tasks are joined before the test ends,
    //  and the queue released the turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(firstJoinError.isPanic).toBe(true);
    // expect(secondResult).toBeUndefined();
    // ```
    assert!(first_join.is_panic());
    assert!(second_result.is_ok());
    assert_eq!(
        recorded_order(&order),
        vec![String::from("first"), String::from("second")]
    );
}
