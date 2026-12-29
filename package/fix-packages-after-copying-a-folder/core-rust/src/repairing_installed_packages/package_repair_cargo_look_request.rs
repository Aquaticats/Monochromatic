//! What:
//!  The request a prewarm record carries when its work is a Cargo look before any filling:
//!  the source checkout and the manifest directories whose build directories lie outside the worktree.
//! Why:
//!   The add no longer starts `cargo metadata` in those workspaces before it answers;
//!  it writes this request into the record the commit service takes,
//!  and the service reads the workspaces and fills what their plans decide.
//!  An object marks a look and an array marks fill entries,
//!  so a record of either kind is read exactly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type CargoLookRequest = { source: string; manifestDirectories: string[] };
//! const encode = (request) => JSON.stringify({ kind: 'cargo-look', source: request.source, manifestDirectories: request.manifestDirectories });
//! const decode = (payload) => { /* object with kind 'cargo-look', source and non-empty list */ };
//! ```

/// Import the owned filesystem path type.
use std::path::PathBuf;

/// What:
///  The look one Cargo look record asks the service to make:
///  the checkout the build state comes from and the manifest directories to read.
/// Why:
///   The add already listed those directories with Git and classified them;
///  the service needs no second listing and starts only the Cargo reads the add did not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CargoLookRequest = { source: string; manifestDirectories: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CargoLookRequest {
    /// The checkout the build state comes from.
    pub source: PathBuf,
    /// The manifest directories whose workspaces the service looks at.
    pub manifest_directories: Vec<PathBuf>,
}

/// What:
///  Whether a record's payload is a look rather than a list of fill entries.
/// Why:
///   Both travel in one work kind,
///  and a look is the only payload written as a JSON object.
pub fn looks_like_a_look(payload: &str) -> bool {
    return payload.trim_start().starts_with('{');
}

/// What:
///  One look request as the text the queue stores in a record.
/// Why:
///   Every path must be UTF-8 and the list must name at least one directory,
///  because a record of no directory asks for no work.
///
/// # Errors
///
/// A path that is not UTF-8,
/// and an empty manifest list.
pub fn encode(request: &CargoLookRequest) -> Result<String, String> {
    if request.manifest_directories.is_empty() {
        return Err(String::from(
            "a Cargo look that names no manifest directory is no work",
        ));
    }
    let Some(source) = request.source.to_str() else {
        return Err(String::from(
            "the source path of a Cargo look is not valid UTF-8, so no record can name it",
        ));
    };
    let mut directories: Vec<serde_json::Value> =
        Vec::with_capacity(request.manifest_directories.len());
    for directory in &request.manifest_directories {
        let Some(text) = directory.to_str() else {
            return Err(String::from(
                "a manifest directory of a Cargo look is not valid UTF-8, so no record can name it",
            ));
        };
        directories.push(serde_json::Value::from(text));
    }
    let mut fields: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    fields.insert(
        String::from("kind"),
        serde_json::Value::from("cargo-look"),
    );
    fields.insert(String::from("source"), serde_json::Value::from(source));
    fields.insert(
        String::from("manifestDirectories"),
        serde_json::Value::Array(directories),
    );
    return Ok(serde_json::Value::Object(fields).to_string());
}

/// What:
///  The look request a record carries.
/// Why:
///   A payload that is not the object `encode` writes is refused,
///  and a look naming no directory has no work to do.
///
/// # Errors
///
/// Text that is not that object,
/// a missing source or directory list,
/// and a list that is empty
/// or holds something other than text.
pub fn decode(payload: &str) -> Result<CargoLookRequest, String> {
    let parsed: serde_json::Value = match serde_json::from_str(payload) {
        Ok(value) => value,
        Err(error) => return Err(format!("the Cargo look payload is not JSON ({error})")),
    };
    if parsed.get("kind").and_then(serde_json::Value::as_str) != Some("cargo-look") {
        return Err(String::from("the payload is not a Cargo look request"));
    }
    let Some(source) = parsed.get("source").and_then(serde_json::Value::as_str) else {
        return Err(String::from("the Cargo look names no source checkout"));
    };
    let Some(entries) = parsed
        .get("manifestDirectories")
        .and_then(serde_json::Value::as_array)
    else {
        return Err(String::from(
            "the Cargo look names no manifest directory list",
        ));
    };
    let mut manifest_directories: Vec<PathBuf> = Vec::with_capacity(entries.len());
    for entry in entries {
        let Some(text) = entry.as_str() else {
            return Err(String::from(
                "a manifest directory of the Cargo look is not text",
            ));
        };
        manifest_directories.push(PathBuf::from(text));
    }
    if manifest_directories.is_empty() {
        return Err(String::from(
            "the Cargo look names no manifest directory, so it has no work",
        ));
    }
    return Ok(CargoLookRequest {
        source: PathBuf::from(source),
        manifest_directories,
    });
}
