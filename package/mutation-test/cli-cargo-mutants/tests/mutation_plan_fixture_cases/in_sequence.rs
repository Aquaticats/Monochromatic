//! Replay of the captured in-sequence scheduling cases.

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_in_sequence::map_in_sequence;
use serde_json::Value;
use std::sync::{
    Arc,
    Mutex,
};
use std::time::Duration;

use super::replay_support::{
    assert_error,
    cases_of,
    object,
    text,
};

fn events_value(events: &Arc<Mutex<Vec<String>>>) -> Value {
    let locked = events.lock().expect("events lock");
    let items: Vec<Value> = locked
        .iter()
        .map(|event| return Value::String(event.clone()))
        .collect();
    return Value::Array(items);
}

pub async fn replay() {
    let cases: Vec<Value> = cases_of(include_str!(
        "../../fixtures/mutation-plan/in-sequence.json"
    ));
    for case in &cases {
        let id: &str = text(case, "id");
        let input: &Value = &case["input"];
        let items: Vec<i64> = input["items"]
            .as_array()
            .expect("items array")
            .iter()
            .map(|item| return item.as_i64().expect("item number"))
            .collect();
        let fail_at: Option<i64> = input.get("failAt").and_then(Value::as_i64);
        let events: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let events_for_run = Arc::clone(&events);
        let outcome: Result<Vec<i64>, CargoMutantsToolingError> =
            map_in_sequence(items, |item: i64| {
                let events_for_item = Arc::clone(&events_for_run);
                return async move {
                    events_for_item
                        .lock()
                        .expect("events lock")
                        .push(format!("start {item}"));
                    tokio::time::sleep(Duration::from_millis(item as u64)).await;
                    if fail_at == Some(item) {
                        return Err(CargoMutantsToolingError::new(format!("item {item} failed")));
                    }
                    events_for_item
                        .lock()
                        .expect("events lock")
                        .push(format!("end {item}"));
                    return Ok(item * 10);
                };
            })
            .await;
        match outcome {
            Ok(results) => {
                let result_values: Vec<Value> = results
                    .into_iter()
                    .map(|number| return Value::from(number))
                    .collect();
                let value = object(vec![
                    ("results", Value::Array(result_values)),
                    ("events", events_value(&events)),
                ]);
                assert_eq!(value, case["expected"]["value"], "value differs in {id}");
            }
            Err(error) => {
                assert_error(
                    id,
                    error.name(),
                    None,
                    error.message(),
                    &case["expected"],
                    None,
                );
                assert_eq!(
                    events_value(&events),
                    case["expected"]["events"],
                    "events differ in {id}"
                );
            }
        }
    }
    return;
}
