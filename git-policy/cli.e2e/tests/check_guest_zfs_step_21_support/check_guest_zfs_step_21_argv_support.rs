//! Command line array helpers for the step 21 fixtures.
use serde_json::Value;
/// value.map((item) => item);
/// ```rust
pub fn string_array(value: &Value) -> Vec<String> {
    // Convert each array item into owned text.
    // Why: Command request records own their words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value.map((item) => String(item));
    // ```
    let mut words: Vec<String> = Vec::new();
    if let Some(items) = value.as_array() {
        for item in items {
            words.push(item.as_str().unwrap_or_default().to_owned());
        }
    }
    return words;
}
