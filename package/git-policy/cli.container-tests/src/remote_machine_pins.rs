//! Pinned tool releases read from the repository lockfile.

/// Import the rented machine refusal type that a missing or malformed pin answers with.
use crate::remote_machine_error::RentedMachineError;
/// Import the JSON value type the lockfile is parsed into.
use serde_json::Value;
/// Import the borrowed path type the default lockfile path is built from.
use std::path::Path;

/// The lockfile row that pins the nextest release a rented machine installs.
const NEXTEST_ROW: &str = "cargo:cargo-nextest";
/// The lockfile row that pins the pnpm release.
const PNPM_ROW: &str = "pnpm";
/// The lockfile row that pins the Node.js release.
const NODE_ROW: &str = "node";
/// The lockfile row that pins the monochromatic lint release.
const LINT_ROW: &str = "cargo:monochromatic-lint";
/// The lockfile row that pins the pants release.
const PANTS_ROW: &str = "pants";
/// The lockfile row that pins the PowerShell 7 release.
const PWSH_ROW: &str = "pwsh";
/// The platform key under each row's `artifacts` map whose tarball a rented Linux machine downloads.
const ARTIFACT_PLATFORM: &str = "linux-x64";

/// What:
///  `struct RentedMachinePinArtifact` holds one downloadable tool's pinned release:
///  its version,
///  tarball URL and tarball SHA-256.
/// Why:
///  the prepare script downloads exactly these bytes and checks them against this checksum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentedMachinePinArtifact = { release: string; tarballUrl: string; tarballSha256: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RentedMachinePinArtifact {
    /// The pinned version string the lockfile names for this tool.
    pub release: String,
    /// The URL the pinned tarball is downloaded from.
    pub tarball_url: String,
    /// The SHA-256 the downloaded tarball must match before it is unpacked.
    pub tarball_sha256: String,
}

/// What:
///  `struct RentedMachinePins` holds every tool release one rented machine installs:
///  the Rust version and the nextest,
///  pnpm,
///  Node.js,
///  lint and pants versions and tarballs.
/// Why:
///  the prepare script takes all pins at once so it installs only what this repository locks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RentedMachinePins = { rust: string; nextest: string; pnpm: Artifact; node: Artifact; lint: Artifact; pants: Artifact };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RentedMachinePins {
    /// The pinned Rust toolchain name the machine's toolchain steps run under.
    pub rust: String,
    /// The pinned nextest version the machine installs.
    pub nextest: String,
    /// The pinned pnpm release and its tarball.
    pub pnpm: RentedMachinePinArtifact,
    /// The pinned Node.js release and its tarball.
    pub node: RentedMachinePinArtifact,
    /// The pinned monochromatic lint release and its tarball.
    pub lint: RentedMachinePinArtifact,
    /// The pinned pants release and its tarball.
    pub pants: RentedMachinePinArtifact,
    /// The pinned PowerShell 7 release and its tarball.
    pub pwsh: RentedMachinePinArtifact,
}

/// Why the pinned releases could not be read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PinsFailure {
    /// The lockfile could not be read as text or parsed as JSON.
    Io(
        /// The filesystem or JSON parser message saying why the lockfile could not be read.
        String,
    ),
    /// The lockfile was read and names no release for a tool,
    /// so the machine may not install one.
    Refusal(
        /// The refusal naming the lockfile and the row whose pin is missing.
        RentedMachineError,
    ),
}

/// Answers the stable class name and the refusal sentence for whichever pins failure this is.
impl PinsFailure {
    /// What:
    ///  `fn name` answers `Error` for a read failure and the rented machine refusal's own class name for a missing pin.
    /// Why:
    ///  callers compare the TypeScript error class name beside the sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            PinsFailure::Io(_) => "Error",
            PinsFailure::Refusal(_) => RentedMachineError::NAME,
        };
    }

    /// What:
    ///  `fn message` gives the refusal sentence,
    ///  or the read failure's own message.
    /// Why:
    ///  callers print and compare one sentence whichever branch failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        return match self {
            PinsFailure::Io(message) => message.as_str(),
            PinsFailure::Refusal(error) => error.message(),
        };
    }
}

/// Prints the pins failure's sentence.
impl std::fmt::Display for PinsFailure {
    /// What:
    ///  `fn fmt` writes the failure's sentence into the formatter.
    /// Why:
    ///  callers format the failure like an ordinary error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.writeStr(error.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.write_str(self.message());
    }
}

/// Marks the pins failure as a standard error so error bounds and `?` accept it;
/// every method has its default.
impl std::error::Error for PinsFailure {}

/// The repository lockfile that names the tools a rented machine installs.
pub fn toolchain_lock_path() -> String {
    let manifest: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root: &Path = manifest
        .ancestors()
        .nth(3)
        .expect("repository root is three parents above the sidecar");
    return root
        .join("chromapm.lock.json")
        .to_string_lossy()
        .into_owned();
}

/// What:
///  `fn walk` follows the named keys into nested JSON objects and answers the value found there,
///  or nothing when a key is absent.
/// Why:
///  one helper reads every dotted lockfile row without repeating the object descent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walk(lock: JsonValue, names: string[]): JsonValue | undefined { ... }
/// ```
fn walk<'a>(
    lock: &'a Value,
    names: &[&str],
) -> Option<&'a Value> {
    let mut current: &Value = lock;
    for name in names {
        current = current.as_object()?.get(*name)?;
    }
    return Some(current);
}

/// What:
///  `fn release_of` reads the `version` field of one dotted lockfile row.
/// Why:
///  the lockfile names the only release a rented machine may install,
///  so an empty or missing value refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function releaseOf(lock: JsonValue, lockPath: string, row: string): string { ... }
/// ```
fn release_of(
    lock: &Value,
    lock_path: &str,
    row: &str,
) -> Result<String, PinsFailure> {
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

/// What:
///  `fn text_of` reads one named string field of a dotted lockfile row.
/// Why:
///  an artifact's URL and SHA-256 are required values,
///  and a missing one refuses instead of downloading an unchecked file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf(lock: JsonValue, lockPath: string, row: string, field: string): string { ... }
/// ```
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

/// What:
///  `fn node_parse_error` spells Node's JSON parse error for a lockfile that is an opening brace or empty,
///  falling back to serde's own message otherwise.
/// Why:
///  the captured refusal sentences for those two common cases are Node's words and a test compares them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeParseError(text: string, fallback: Error): string { ... }
/// ```
fn node_parse_error(
    text: &str,
    fallback: &serde_json::Error,
) -> String {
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

/// What:
///  `fn artifact_of` builds one downloadable tool's artifact record from its lockfile row and the platform artifact entry under it.
/// Why:
///  every downloadable tool reads the same three fields,
///  so one helper serves all four of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function artifactOf(lock: JsonValue, lockPath: string, row: string): RentedMachinePinArtifact { ... }
/// ```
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

/// What:
///  `fn tool_artifact_in_lock_text` reads one tool's release and platform archive from lockfile text.
/// Why:
///  the container images read the same lock row shape the rented machine reads,
///  and a lock missing a field refuses with the sentence its caller names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toolArtifactInLockText({ text, lockPath, row, platform, absent }): RentedMachinePinArtifact { ... }
/// ```
pub fn tool_artifact_in_lock_text(
    text: &str,
    lock_path_text: &str,
    row: &str,
    platform: &str,
    absent_sentence: &str,
) -> Result<RentedMachinePinArtifact, PinsFailure> {
    let lock: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(error) => {
            return Err(PinsFailure::Refusal(RentedMachineError::new(format!(
                "{lock_path_text} is not JSON ({}), so the locked releases cannot be read",
                node_parse_error(text, &error)
            ))));
        }
    };
    let release_row: String = format!("tools.{row}");
    let artifact_row: String = format!("tools.{row}.artifacts.{platform}");
    let mut release_names: Vec<&str> = release_row.split('.').collect();
    release_names.push("version");
    let mut url_names: Vec<&str> = artifact_row.split('.').collect();
    url_names.push("url");
    let mut sha256_names: Vec<&str> = artifact_row.split('.').collect();
    sha256_names.push("sha256");
    let release: Option<String> = non_empty_text_at(&lock, release_names.as_slice());
    let tarball_url: Option<String> = non_empty_text_at(&lock, url_names.as_slice());
    let tarball_sha256: Option<String> = non_empty_text_at(&lock, sha256_names.as_slice());
    let (Some(release), Some(tarball_url), Some(tarball_sha256)) =
        (release, tarball_url, tarball_sha256)
    else {
        return Err(PinsFailure::Refusal(RentedMachineError::new(
            String::from(absent_sentence),
        )));
    };
    return Ok(RentedMachinePinArtifact {
        release,
        tarball_url,
        tarball_sha256,
    });
}

/// What:
///  `fn non_empty_text_at` reads one non-empty string field from a parsed lock value.
/// Why:
///  a missing or empty field means the lock has no value the image can use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nonEmptyTextAt(lock, names): string | undefined { ... }
/// ```
fn non_empty_text_at(
    lock: &Value,
    names: &[&str],
) -> Option<String> {
    match walk(lock, names) {
        Some(Value::String(text)) if !text.is_empty() => return Some(text.clone()),
        _other => return None,
    }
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
    let pwsh_row: String = format!("tools.{PWSH_ROW}");
    return Ok(RentedMachinePins {
        rust: release_of(&lock, lock_path_text, "tools.rust")?,
        nextest: release_of(&lock, lock_path_text, nextest_row.as_str())?,
        pnpm: artifact_of(&lock, lock_path_text, pnpm_row.as_str())?,
        node: artifact_of(&lock, lock_path_text, node_row.as_str())?,
        lint: artifact_of(&lock, lock_path_text, lint_row.as_str())?,
        pants: artifact_of(&lock, lock_path_text, pants_row.as_str())?,
        pwsh: artifact_of(&lock, lock_path_text, pwsh_row.as_str())?,
    });
}
