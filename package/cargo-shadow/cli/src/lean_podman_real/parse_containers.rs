//! What:
//! Reads `podman ps --all --external --no-trunc --format json` into the cleanup's container rows.
//! Why:
//! Each row keeps the image id,
//! creation time,
//! state and command the judgement needs,
//! and a row with no id is dropped.
//! It lives beside `lean_podman_real.rs` because that file has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function parseContainers(text: string): Container[]
//! ```

/// The cleanup's container row.
use crate::lean_podman_cleanup::Container;

/// The first item of a list,
/// none when it is empty or no list.
fn first_of(list: &serde_json::Value) -> Option<&serde_json::Value> {
    return list.get(0);
}

/// The text of one field of a row,
/// empty when it is not there.
fn text_of(
    entry: &serde_json::Value,
    field: &str,
) -> String {
    return entry
        .get(field)
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .to_string();
}

/// The whole number of one field of a row,
/// zero when it is not there.
fn seconds_of(
    entry: &serde_json::Value,
    field: &str,
) -> i64 {
    return entry
        .get(field)
        .and_then(serde_json::Value::as_i64)
        .unwrap_or_default();
}

/// Whether one field of a row is `true`.
fn yes_of(
    entry: &serde_json::Value,
    field: &str,
) -> bool {
    return entry
        .get(field)
        .and_then(serde_json::Value::as_bool)
        .unwrap_or_default();
}

/// What:
/// `pub fn parse_containers(text: &str) -> Result<Vec<Container>, String>` reads Podman's container JSON rows.
/// Why:
/// The judgement needs the image id,
/// creation time,
/// state and command of every container,
/// and a malformed answer keeps every working container by failing the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function parseContainers(text: string): Container[]
/// ```
pub fn parse_containers(text: &str) -> Result<Vec<Container>, String> {
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(parsed) => parsed,
        Err(error) => return Err(error.to_string()),
    };
    let Some(rows) = value.as_array() else {
        return Err(String::from("the container list is not an array"));
    };
    let mut containers: Vec<Container> = Vec::new();
    for entry in rows {
        let id: String = entry
            .get("Id")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .trim()
            .to_string();
        if id.is_empty() {
            continue;
        }
        let image_id: String = entry
            .get("ImageID")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .trim()
            .chars()
            .take(12)
            .collect();
        let created: i64 = entry
            .get("Created")
            .and_then(serde_json::Value::as_i64)
            .unwrap_or(i64::MAX);
        let state: String = entry
            .get("State")
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        let mut command: Vec<String> = Vec::new();
        if let Some(parts) = entry.get("Command").and_then(serde_json::Value::as_array) {
            for part in parts.iter().filter_map(serde_json::Value::as_str) {
                command.push(part.to_string());
            }
        } else if let Some(command_text) = entry.get("Command").and_then(serde_json::Value::as_str)
            && !command_text.is_empty()
        {
            command.push(command_text.to_string());
        }
        // What: `text_of`, `seconds_of` and `yes_of` read one field each, and `.get(0)` is the first of the names.
        // Why: a field Podman leaves out reads as empty, zero or false, which keeps the container.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = entry.Names?.[0] ?? '';
        // ```
        let name: String = entry
            .get("Names")
            .and_then(first_of)
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default()
            .to_string();
        containers.push(Container {
            id,
            image_id,
            created,
            state,
            command,
            name,
            image_name: text_of(entry, "Image"),
            started: seconds_of(entry, "StartedAt"),
            finished: seconds_of(entry, "ExitedAt"),
            end_recorded: yes_of(entry, "Exited"),
            infra: yes_of(entry, "IsInfra"),
        });
    }
    return Ok(containers);
}
