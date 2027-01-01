//! What:
//!  Captured-case controls for the one-at-a-time staging queue.
//! Why:
//!  The TypeScript unit test pins order,
//!  error propagation and release of the next turn after a staging command throws.
//!  The tests run on one thread,
//!  as the TypeScript did:
//!  a task that says it started goes on until the queue makes it wait,
//!  so the commands stand in the queue in the order they were spawned.
//!  On several threads a later command could enter the queue first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replay fixtures/scenario-preparation/staging_order_cases.json
//! ```

/// Import the staging queue API.
/// What:
///     `StagingQueue` and `run_in_staging_order` are the ported queue behavior.
/// Why:
///     Tests drive the same public entry points a scenario workload calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runInStagingOrder, type StagingQueue } from './staging-one-at-a-time-fixture.ts';
/// ```
use git_policy_cli_e2e::scenario_preparation_staging_queue::{
    StagingQueue,
    run_in_staging_order,
};
use serde_json::Value;
use std::sync::Arc;
use std::sync::Mutex;
use tokio::sync::oneshot;

/// What:
///  Read the committed staging queue fixture.
/// Why:
///  Every queue control compares its order and results with the TypeScript capture.
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../../fixtures/scenario-preparation/staging_order_cases.json"
    ))
    .expect("the staging queue fixture is JSON");
}

/// What:
///  Find one captured case by name.
/// Why:
///  The three queue controls share one committed document.
fn case_named<'a>(
    root: &'a Value,
    name: &str,
) -> &'a Value {
    for case in root["cases"].as_array().expect("staging cases are a list") {
        if case["name"].as_str() == Some(name) {
            return case;
        }
    }
    panic!("the staging fixture has case {name}");
}

/// What:
///  Parse a fixture string array.
/// Why:
///  Order lists compare directly with the recorded event strings.
fn string_list(value: &Value) -> Vec<String> {
    return serde_json::from_value(value.clone()).expect("a fixture string list parses");
}

/// What:
///  Read the recorded event order.
/// Why:
///  Every staging queue case asserts the exact command start and end order.
fn order_of(order: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    let guard = order.lock().expect("the test order lock is healthy");
    return guard.clone();
}

/// What:
///  Replay the captured case where the first command throws and releases the second.
/// Why:
///  Covers error propagation and the next staging turn after a failed command.
#[tokio::test]
async fn first_throws_releases_second() {
    let root: Value = fixture();
    let expected: &Value = case_named(&root, "first-throws");
    let queue = Arc::new(StagingQueue::new());
    let order: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (entered_sender, entered_receiver) = oneshot::channel();
    let (release_sender, release_receiver) = oneshot::channel();
    let first_queue = Arc::clone(&queue);
    let first_order = Arc::clone(&order);
    let first = tokio::spawn(async move {
        return run_in_staging_order(&first_queue, async move {
            first_order
                .lock()
                .expect("the test order lock is healthy")
                .push(String::from("first"));
            let _ = entered_sender.send(());
            let _ = release_receiver.await;
            return Err::<(), &'static str>("planted staging failure");
        })
        .await;
    });
    entered_receiver.await.expect("the first command entered");
    let (second_started_sender, second_started_receiver) = oneshot::channel();
    let second_queue = Arc::clone(&queue);
    let second_order = Arc::clone(&order);
    let second = tokio::spawn(async move {
        let _ = second_started_sender.send(());
        return run_in_staging_order(&second_queue, async move {
            second_order
                .lock()
                .expect("the test order lock is healthy")
                .push(String::from("second"));
            return Ok::<(), &'static str>(());
        })
        .await;
    });
    second_started_receiver
        .await
        .expect("the second command queued");
    tokio::task::yield_now().await;
    release_sender
        .send(())
        .expect("the release receiver is present");
    let first_result = first.await.expect("the first task joins");
    let second_result = second.await.expect("the second task joins");
    let caught = first_result.expect_err("the first staging command throws");
    assert_eq!(
        caught,
        expected["caught"]["message"]
            .as_str()
            .expect("caught message")
    );
    assert!(second_result.is_ok(), "the second staging command runs");
    assert_eq!(order_of(&order), string_list(&expected["order"]));
}

/// What:
///  Replay the captured case where a held first command queues later commands.
/// Why:
///  Covers strict one-at-a-time order and waiting until the first command settles.
#[tokio::test]
async fn held_first_queues_later_commands() {
    let root: Value = fixture();
    let expected: &Value = case_named(&root, "held-first-queues-later-commands");
    let queue = Arc::new(StagingQueue::new());
    let order: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (entered_sender, entered_receiver) = oneshot::channel();
    let (release_sender, release_receiver) = oneshot::channel();
    let first_queue = Arc::clone(&queue);
    let first_order = Arc::clone(&order);
    let first = tokio::spawn(async move {
        run_in_staging_order(&first_queue, async move {
            first_order
                .lock()
                .expect("the test order lock is healthy")
                .push(String::from("a-start"));
            let _ = entered_sender.send(());
            let _ = release_receiver.await;
            first_order
                .lock()
                .expect("the test order lock is healthy")
                .push(String::from("a-end"));
        })
        .await;
    });
    entered_receiver.await.expect("the held command entered");
    let (second_started_sender, second_started_receiver) = oneshot::channel();
    let second_queue = Arc::clone(&queue);
    let second_order = Arc::clone(&order);
    let second = tokio::spawn(async move {
        let _ = second_started_sender.send(());
        run_in_staging_order(&second_queue, async move {
            second_order
                .lock()
                .expect("the test order lock is healthy")
                .push(String::from("b"));
        })
        .await;
    });
    second_started_receiver
        .await
        .expect("the second command queued");
    tokio::task::yield_now().await;
    let (third_started_sender, third_started_receiver) = oneshot::channel();
    let third_queue = Arc::clone(&queue);
    let third_order = Arc::clone(&order);
    let third = tokio::spawn(async move {
        let _ = third_started_sender.send(());
        run_in_staging_order(&third_queue, async move {
            third_order
                .lock()
                .expect("the test order lock is healthy")
                .push(String::from("c"));
        })
        .await;
    });
    third_started_receiver
        .await
        .expect("the third command queued");
    tokio::task::yield_now().await;
    let before: Vec<String> = string_list(&expected["beforeRelease"]);
    assert_eq!(order_of(&order), before);
    release_sender
        .send(())
        .expect("the release receiver is present");
    first.await.expect("the first task joins");
    second.await.expect("the second task joins");
    third.await.expect("the third task joins");
    assert_eq!(order_of(&order), string_list(&expected["finalOrder"]));
}

/// What:
///  Replay the captured case where a middle command throws and releases the third.
/// Why:
///  Covers queue liveness after a failure and each command's own result.
#[tokio::test]
async fn middle_throws_releases_third() {
    let root: Value = fixture();
    let expected: &Value = case_named(&root, "middle-throws-releases-third");
    let queue = Arc::new(StagingQueue::new());
    let order: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (entered_sender, entered_receiver) = oneshot::channel();
    let (release_sender, release_receiver) = oneshot::channel();
    let first_queue = Arc::clone(&queue);
    let first_order = Arc::clone(&order);
    let first = tokio::spawn(async move {
        return run_in_staging_order(&first_queue, async move {
            first_order
                .lock()
                .expect("the test order lock is healthy")
                .push(String::from("one"));
            let _ = entered_sender.send(());
            let _ = release_receiver.await;
            return Ok::<(), &'static str>(());
        })
        .await;
    });
    entered_receiver.await.expect("the first command entered");
    let (second_started_sender, second_started_receiver) = oneshot::channel();
    let second_queue = Arc::clone(&queue);
    let second_order = Arc::clone(&order);
    let second = tokio::spawn(async move {
        let _ = second_started_sender.send(());
        return run_in_staging_order(&second_queue, async move {
            second_order
                .lock()
                .expect("the test order lock is healthy")
                .push(String::from("two"));
            return Err::<(), &'static str>("second staging failure");
        })
        .await;
    });
    second_started_receiver
        .await
        .expect("the second command queued");
    tokio::task::yield_now().await;
    let (third_started_sender, third_started_receiver) = oneshot::channel();
    let third_queue = Arc::clone(&queue);
    let third_order = Arc::clone(&order);
    let third = tokio::spawn(async move {
        let _ = third_started_sender.send(());
        return run_in_staging_order(&third_queue, async move {
            third_order
                .lock()
                .expect("the test order lock is healthy")
                .push(String::from("three"));
            return Ok::<(), &'static str>(());
        })
        .await;
    });
    third_started_receiver
        .await
        .expect("the third command queued");
    tokio::task::yield_now().await;
    release_sender
        .send(())
        .expect("the release receiver is present");
    let results = [
        first.await.expect("the first task joins"),
        second.await.expect("the second task joins"),
        third.await.expect("the third task joins"),
    ];
    let mut statuses: Vec<String> = Vec::new();
    let mut errors: Vec<Option<String>> = Vec::new();
    for result in results {
        match result {
            Ok(()) => {
                statuses.push(String::from("fulfilled"));
                errors.push(None);
            }
            Err(message) => {
                statuses.push(String::from("rejected"));
                errors.push(Some(message.to_owned()));
            }
        }
    }
    assert_eq!(statuses, string_list(&expected["statuses"]));
    let expected_errors: Vec<Option<String>> =
        serde_json::from_value(expected["errors"].clone()).expect("the expected error list parses");
    assert_eq!(errors, expected_errors);
    assert_eq!(order_of(&order), string_list(&expected["order"]));
}
