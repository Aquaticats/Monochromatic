//! Reading the libtest executable out of a container build log.
//!
//! What:
//!  Parses `cargo`'s JSON artifact lines and answers the last library test target's executable path.
//! Why:
//!  `cargo zigbuild` cannot take `--no-run`,
//!  so the container build log says
//!  which file holds the library test binary the arms start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! executableOf({ buildLog, logName });
//! ```

/// Import this driver's error type.
/// What:
///     `CheckGuestForcedActError` is the driver's failure value,
///     carrying the original error class name and the refusal sentence;
///     `guest_driver` builds a `GuestDriverError` and `plain` a plain `Error`.
/// Why:
///     `executable_of` refuses a malformed artifact line and a log with no library executable with it,
///     keeping the class and words the captured TypeScript threw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError('cargo wrote an artifact line this reading cannot parse: ...');
/// ```
use crate::check_guest_forced_act_error::CheckGuestForcedActError;
/// Import the general JSON value model.
/// What:
///     `Value` represents any parsed JSON value:
/// an object,
///     array,
///     string,
///     number,
///     boolean or null;
///     `serde_json`'s sibling typed derivation maps a struct onto named fields instead.
/// Why:
///     Each `cargo` artifact line carries many fields the reading does not use,
///     so it parses into the open `Value` and picks the `reason`,
///     `executable` and `target.kind` fields by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed: unknown = JSON.parse(line);
/// ```
use serde_json::Value;

/// What:
///  The prefix that starts every artifact line this reading parses.
/// Why:
///  A progress line that merely opens with a brace is passed over instead of failing as a parse error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_ARTIFACT_LINE_OPENS = '{"reason":"compiler-artifact"';
/// ```
const THE_ARTIFACT_LINE_OPENS: &str = "{\"reason\":\"compiler-artifact\"";

/// Whether one parsed JSON message names the library test artifact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isTheLibraryTestArtifact(value: unknown): value is TheBuiltTarget
/// ```
fn is_the_library_test_artifact(value: &Value) -> bool {
    // The message must be an object with the artifact reason and a string path.
    let Some(object) = value.as_object() else {
        return false;
    };
    if object.get("reason").and_then(Value::as_str) != Some("compiler-artifact") {
        return false;
    }
    if !object.get("executable").is_some_and(Value::is_string) {
        return false;
    }
    // The target must be an object whose kind array contains `lib`.
    let Some(target) = object.get("target").and_then(Value::as_object) else {
        return false;
    };
    let Some(kinds) = target.get("kind").and_then(Value::as_array) else {
        return false;
    };
    for kind in kinds {
        if kind.as_str() == Some("lib") {
            return true;
        }
    }
    return false;
}

/// What:
///  The executable the library test target was written to.
///  `build_log` and `log_name` are borrowed (sibling owned `String` would copy
///  the whole log) and the result owns the path.
/// Why:
///  The pack step copies that executable into the pushed archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function executableOf({ buildLog, logName }): string
/// ```
pub fn executable_of(
    build_log: &str,
    log_name: &str,
) -> Result<String, CheckGuestForcedActError> {
    // Keep the last library artifact in the order cargo wrote them.
    let mut found: Option<String> = None;
    for line in build_log.split('\n') {
        if !line.starts_with(THE_ARTIFACT_LINE_OPENS) {
            continue;
        }
        // Parse the artifact line and refuse a malformed one with the line named.
        let parsed: Value = match serde_json::from_str(line) {
            Ok(value) => value,
            Err(_) => {
                return Err(CheckGuestForcedActError::guest_driver(format!(
                    "cargo wrote an artifact line this reading cannot parse: {line}"
                )));
            }
        };
        if !is_the_library_test_artifact(&parsed) {
            continue;
        }
        let Some(executable) = parsed
            .as_object()
            .and_then(|object| return object.get("executable"))
            .and_then(Value::as_str)
        else {
            continue;
        };
        found = Some(executable.to_owned());
    }
    let Some(executable) = found else {
        return Err(CheckGuestForcedActError::guest_driver(format!(
            "the container's build reported no executable for the library's test target, so there is no binary for the arm to start; the whole of its output is in {log_name}"
        )));
    };
    return Ok(executable);
}
