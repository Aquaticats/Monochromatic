//! Reads a recording the way the observed text is read,
//! when the checkout stands at a path the recording names.

use serde_json::Value;

/// Write the path of this checkout as its placeholder in one recorded value.
///
/// The recorded scripts name the folder a rented machine keeps the repository in.
/// When the tests run on such a machine,
/// that folder is the checkout itself,
/// so the replay writes the placeholder for it in everything it observed.
/// The recording needs the same treatment there,
/// or the two can never be equal.
/// Everywhere else the recording does not hold the checkout's path and stays as it is.
pub fn recording_as_read_in_this_checkout(
    recorded: &Value,
    repository_root: &str,
    placeholder: &str,
) -> Value {
    // JSON text escapes some characters of a path, so the path is looked for in its escaped form without the quotes.
    let quoted: String = Value::String(repository_root.to_owned()).to_string();
    let escaped: &str = &quoted[1..quoted.len() - 1];
    let text: String = recorded.to_string().replace(escaped, placeholder);
    return serde_json::from_str(text.as_str()).expect("the recording stays JSON");
}
