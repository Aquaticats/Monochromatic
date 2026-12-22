//! Pinned tool releases read from the repository lockfile.

use crate::remote_machine_error::RentedMachineError;
use serde_json::Value;
use std::path::Path;

const NEXTEST_ROW: &str = "cargo:cargo-nextest";
const PNPM_ROW: &str = "pnpm";
const NODE_ROW: &str = "node";
const LINT_ROW: &str = "cargo:monochromatic-lint";
const PANTS_ROW: &str = "pants";
const ARTIFACT_PLATFORM: &str = "linux-x64";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RentedMachinePinArtifact {
    pub release: String,
    pub tarball_url: String,
    pub tarball_sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RentedMachinePins {
    pub rust: String,
    pub nextest: String,
    pub pnpm: RentedMachinePinArtifact,
    pub node: RentedMachinePinArtifact,
    pub lint: RentedMachinePinArtifact,
    pub pants: RentedMachinePinArtifact,
}

/// Why the pinned releases could not be read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PinsFailure {
    Io(String),
    Refusal(RentedMachineError),
}

impl PinsFailure {
    pub fn name(&self) -> &'static str {
        return match self {
            PinsFailure::Io(_) => "Error",
            PinsFailure::Refusal(_) => RentedMachineError::NAME,
        };
    }

    pub fn message(&self) -> &str {
        return match self {
            PinsFailure::Io(message) => message.as_str(),
            PinsFailure::Refusal(error) => error.message(),
        };
    }
}

impl std::fmt::Display for PinsFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        return formatter.write_str(self.message());
    }
}

impl std::error::Error for PinsFailure {}

/// The repository lockfile that names the tools a rented machine installs.
pub fn toolchain_lock_path() -> String {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root: &Path = manifest
        .ancestors()
        .nth(3)
        .expect("repository root is three parents above the sidecar");
    return root.join("chromapm.lock.json").to_string_lossy().into_owned();
}

fn walk<'a>(lock: &'a Value, names: &[&str]) -> Option<&'a Value> {
    let mut current: &Value = lock;
    for name in names {
        current = current.as_object()?.get(*name)?;
    }
    return Some(current);
}

fn release_of(lock: &Value, lock_path: &str, row: &str) -> Result<String, PinsFailure> {
    let mut names: Vec<&str> = row.split('.').collect();
    names.push("version");
    let found: Option<&Value> = walk(lock, names.as_slice());
    if let Some(text) = found.and_then(Value::as_str)
        && !text.is_empty()
    {
        return Ok(text.to_owned());
    }
    return Err(PinsFailure::Refusal(RentedMachineError::new(format!(
        "{lock_path} names no release for {row}, and a rented machine installs only what this repository pins"
    ))));
}

fn text_of(
    lock: &Value,
    lock_path: &str,
    row: &str,
    field: &str,
) -> Result<String, PinsFailure> {
    let mut names: Vec<&str> = row.split('.').collect();
    names.push(field);
    let found: Option<&Value> = walk(lock, names.as_slice());
    if let Some(text) = found.and_then(Value::as_str)
        && !text.is_empty()
    {
        return Ok(text.to_owned());
    }
    return Err(PinsFailure::Refusal(RentedMachineError::new(format!(
        "{lock_path} names no {field} for {row}, and a rented machine installs only what this repository pins"
    ))));
}

fn node_parse_error(text: &str, fallback: &serde_json::Error) -> String {
    let trimmed: &str = text.trim();
    if trimmed == "{" {
        return String::from(
            "Expected property name or '}' in JSON at position 1 (line 1 column 2)",
        );
    }
    if trimmed.is_empty() {
        return String::from("Unexpected end of JSON input");
    }
    return fallback.to_string();
}

fn artifact_of(
    lock: &Value,
    lock_path: &str,
    row: &str,
) -> Result<RentedMachinePinArtifact, PinsFailure> {
    let artifact_row: String = format!("{row}.artifacts.{ARTIFACT_PLATFORM}");
    return Ok(RentedMachinePinArtifact {
        release: release_of(lock, lock_path, row)?,
        tarball_url: text_of(lock, lock_path, artifact_row.as_str(), "url")?,
        tarball_sha256: text_of(lock, lock_path, artifact_row.as_str(), "sha256")?,
    });
}

/// Read the pinned releases from one lockfile path.
pub fn rented_machine_pins(lock_path: Option<&str>) -> Result<RentedMachinePins, PinsFailure> {
    let lock_path_text: String = match lock_path {
        Some(path) => path.to_owned(),
        None => toolchain_lock_path(),
    };
    let text: String = match std::fs::read_to_string(lock_path_text.as_str()) {
        Ok(content) => content,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Err(PinsFailure::Io(format!(
                    "ENOENT: no such file or directory, open '{lock_path_text}'"
                )));
            }
            if error.kind() == std::io::ErrorKind::PermissionDenied {
                return Err(PinsFailure::Io(format!(
                    "EACCES: permission denied, open '{lock_path_text}'"
                )));
            }
            return Err(PinsFailure::Io(error.to_string()));
        }
    };
    return rented_machine_pins_from_text(text.as_str(), lock_path_text.as_str());
}

/// Parse pinned releases from already read lockfile text.
pub fn rented_machine_pins_from_text(
    text: &str,
    lock_path_text: &str,
) -> Result<RentedMachinePins, PinsFailure> {
    let lock: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            return Err(PinsFailure::Refusal(RentedMachineError::new(format!(
                "{lock_path_text} is not JSON ({}), so the releases a rented machine installs cannot be read",
                node_parse_error(text, &error)
            ))));
        }
    };
    let nextest_row: String = format!("tools.{NEXTEST_ROW}");
    let pnpm_row: String = format!("tools.{PNPM_ROW}");
    let node_row: String = format!("tools.{NODE_ROW}");
    let lint_row: String = format!("tools.{LINT_ROW}");
    let pants_row: String = format!("tools.{PANTS_ROW}");
    return Ok(RentedMachinePins {
        rust: release_of(&lock, lock_path_text, "tools.rust")?,
        nextest: release_of(&lock, lock_path_text, nextest_row.as_str())?,
        pnpm: artifact_of(&lock, lock_path_text, pnpm_row.as_str())?,
        node: artifact_of(&lock, lock_path_text, node_row.as_str())?,
        lint: artifact_of(&lock, lock_path_text, lint_row.as_str())?,
        pants: artifact_of(&lock, lock_path_text, pants_row.as_str())?,
    });
}
