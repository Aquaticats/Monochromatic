//! Controls for the takeover plan report JSON shape.

/// What:
///     `super::*` brings `TakeoverPlan` and `no_older_plan` from `takeover_report.rs`
///     into this test file,
///     private names included.
/// Why:
///     The control encodes and decodes `TakeoverPlan` values through JSON
///     to check the `unfinished` field default and round trip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as takeoverReport from './takeover_report.ts';
/// ```
use super::*;

/// A plan read from JSON without the unfinished field means finished reporting.
#[test]
fn plan_report_defaults_unfinished_to_false() {
    let base = serde_json::to_value(no_older_plan()).expect("base plan JSON");
    let mut object = base.as_object().expect("object").clone();
    object.remove("unfinished");
    let parsed: TakeoverPlan =
        serde_json::from_value(serde_json::Value::Object(object)).expect("plan JSON");
    assert!(!parsed.unfinished);
    let running: TakeoverPlan = TakeoverPlan {
        older: true,
        trusted: true,
        unfinished: true,
        ..TakeoverPlan::default()
    };
    let text: String = serde_json::to_string(&running).expect("encoded plan");
    assert!(text.contains(r#""unfinished":true"#), "text: {text}");
    let again: TakeoverPlan = serde_json::from_str(text.as_str()).expect("decoded plan");
    assert!(again.unfinished);
}
