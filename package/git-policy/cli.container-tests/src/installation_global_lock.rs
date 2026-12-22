//! What:
//!  Reading the machine-global toolchain lock and planning its one-row repair.
//! Why:
//!  An install reads the wrapper's row from the machine-global lock
//!  and plans `chromapm update --global` only when that row is older than the release installed.
//!  Captured from `package/git-policy/cli/bin/native-install-global-lock.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { globalLockPath, globalLockVersion, machineGlobalLockRepair } from './native-install-global-lock.ts';
//! ```

/// Import the shared refusal type for a missing environment folder or malformed JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::installation_gate_error::InstallationGateError;
/// Import the captured release ordering and wrapper tool id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareReleases, wrapperToolName } from './native-install-steps-the-release-version.ts';
/// ```
use crate::installation_release_version::{
    WRAPPER_TOOL_NAME,
    compare_releases,
};
/// Import the planned step record and the file reader the repair uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type InstallStep, readOrEmpty } from './native-install-steps.ts';
/// ```
use crate::installation_steps::{
    InstallStep,
    read_or_empty,
};
/// Import the `Deserialize` and `Serialize` derives for the typed repair result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type MachineGlobalLockRepair = { step: InstallStep; lockedVersion: string };
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the comparison result type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const comparison = compareReleases(...) >= 0;
/// ```
use std::cmp::Ordering;

/// What:
///  `MachineGlobalEnvironment` names the account folders the lock path reads.
///       `XDG_CONFIG_HOME` and `HOME` are optional owned `String` fields
///  (siblings `&str`) because the captured caller reads process variables it owns;
///  an absent variable and an empty one are told apart by `Option::Some("")`.
/// Why:
///  The lock path chooses config home first and home second,
///  treating an unset or empty value as unnamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineGlobalEnvironment = { readonly XDG_CONFIG_HOME?: string; readonly HOME?: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineGlobalEnvironment {
    /// What:
    /// `XDG_CONFIG_HOME` is the config folder when the environment names one.
    /// Why:
    ///  It takes precedence over the home folder in the captured path rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly XDG_CONFIG_HOME?: string;
    /// ```
    #[serde(rename = "XDG_CONFIG_HOME")]
    pub xdg_config_home: Option<String>,
    /// What:
    /// `HOME` is the home folder when the environment names one.
    /// Why:
    ///  Its `.config` folder is the fallback lock location.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly HOME?: string;
    /// ```
    #[serde(rename = "HOME")]
    pub home: Option<String>,
}

/// What:
///  `MachineGlobalLockRepair` is the one-row command planned for an older lock row and the version it named.
/// Why:
///  An install prints the previous locked version and runs the planned chromapm step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MachineGlobalLockRepair = { readonly step: InstallStep; readonly lockedVersion: string };
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineGlobalLockRepair {
    /// What:
    /// `step` is the captured one-row `chromapm update --global` command.
    /// Why:
    ///  The install runs and prints this planned step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly step: InstallStep;
    /// ```
    pub step: InstallStep,
    /// What:
    /// `locked_version` is the release the lock row named before the repair.
    /// Why:
    ///  The install's report names both the old and new release.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly lockedVersion: string;
    /// ```
    #[serde(rename = "lockedVersion")]
    pub locked_version: String,
}

/// What:
///  `global_lock_path` builds the machine-global lock path from the config home or home folder.
/// Why:
///  The install reads this path to inspect its wrapper row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function globalLockPath({ environment }: { environment: MachineGlobalEnvironment }): string { ... }
/// ```
pub fn global_lock_path(
    environment: &MachineGlobalEnvironment,
) -> Result<String, InstallationGateError> {
    // What:
    //  `config_home` borrows the named config home text as `Option<&str>`
    //  (sibling `Option<String>` would clone the input for a read-only check).
    // Why:
    //  An empty or absent config home must fall through to the home folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const configHome = environment.XDG_CONFIG_HOME;
    // ```
    let config_home: Option<&str> = environment.xdg_config_home.as_deref();
    // What:
    //  `if let Some(value)` handles both a named and an absent config home.
    // Why:
    //  The captured path chooses the config home first when it is non-empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (configHome !== undefined && configHome !== '') { return join(configHome, ...); }
    // ```
    if let Some(value) = config_home
        && !value.is_empty()
    {
        // What:
        //  `join` builds the path with Node's `path.join` normalization of repeated separators.
        // Why:
        //  The captured cases keep relative roots and normalize a trailing slash.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return join(value, 'monochromatic-dev', 'toolchain', 'chromapm.lock.json');
        // ```
        return Ok(join_path_parts(&[
            value,
            "monochromatic-dev",
            "toolchain",
            "chromapm.lock.json",
        ]));
    }
    // What:
    //  `home` borrows the named home folder text as `Option<&str>`.
    // Why:
    //  It becomes the fallback root for `.config`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const home = environment.HOME;
    // ```
    let home: Option<&str> = environment.home.as_deref();
    // What:
    //  A missing or empty home means neither folder names the machine-global toolchain folder.
    // Why:
    //  The captured refusal names both variables and cannot read a lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (home === undefined || home === '') throw new NativeGateError('neither XDG_CONFIG_HOME nor HOME ...');
    // ```
    let home_value: &str = match home {
        Some(value) if !value.is_empty() => value,
        _ => {
            // What:
            //  `Err` wraps the captured refusal sentence in the error variant.
            // Why:
            //  The missing folder is a refusal a person can act on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError('neither XDG_CONFIG_HOME nor HOME names the machine-global toolchain folder, so this install cannot read its lock.');
            // ```
            return Err(InstallationGateError::new(String::from(
                "neither XDG_CONFIG_HOME nor HOME names the machine-global toolchain folder, so this install cannot read its lock.",
            )));
        }
    };
    // What:
    //  `join_path_parts` builds the fallback path under the home's `.config` folder.
    // Why:
    //  The captured path is `<HOME>/.config/monochromatic-dev/toolchain/chromapm.lock.json`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(home, '.config', 'monochromatic-dev', 'toolchain', 'chromapm.lock.json');
    // ```
    return Ok(join_path_parts(&[
        home_value,
        ".config",
        "monochromatic-dev",
        "toolchain",
        "chromapm.lock.json",
    ]));
}

/// What:
///  `join_path_parts` joins path segments with `/` and normalizes `.` and empty segments
///  the way Node's `path.join` does for POSIX paths.
/// Why:
///  The captured `globalLockPath` vectors expect repeated slashes and trailing slashes normalized
///  without resolving relative segments against a working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
fn join_path_parts(parts: &[&str]) -> String {
    // What:
    //  `segments` borrows the kept path segments into a `Vec<&str>`
    //  (sibling `Vec<String>` would allocate a copy of every segment).
    // Why:
    //  Node's POSIX join resolves dot segments while keeping the remaining text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments: string[] = [];
    // ```
    let mut segments: Vec<&str> = Vec::new();
    // What:
    //  `absolute` records whether the joined path starts at the filesystem root.
    // Why:
    //  A leading slash must appear once even when the first part has repeated slashes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absolute = parts[0].startsWith('/');
    // ```
    let absolute: bool = match parts.first() {
        Some(part) => part.starts_with('/'),
        None => false,
    };
    // What:
    //  `for` visits each original part in order.
    // Why:
    //  Every segment appears once in the captured path output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const part of parts) { ... }
    // ```
    for part in parts {
        // What:
        //  `.split('/')` breaks each part into its own segments.
        // Why:
        //  Node's POSIX join removes repeated slashes between segments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const segment of part.split('/')) { ... }
        // ```
        for segment in part.split('/') {
            // What: Empty and `.` segments are dropped by Node's POSIX normalization.
            // Why:  The captured cases normalize empty and dot path pieces.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (segment === '' || segment === '.') continue;
            // ```
            if segment.is_empty() || segment == "." {
                continue;
            }
            // What: A `..` segment removes the previous kept segment when one exists.
            // Why:
            //  Node's `path.join` resolves parent segments lexically.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (segment === '..') { ... continue; }
            // ```
            if segment == ".." {
                // What: `segments.last()` peeks at the previous kept segment.
                // Why:
                //  A non-parent segment can be removed by this parent segment.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const previous = segments.at(-1);
                // ```
                let previous: Option<&&str> = segments.last();
                // What: Match whether a removable previous segment exists.
                // Why:
                //  At root or with no previous segment a parent segment is ignored,
                //  while a relative path keeps leading parents.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (previous !== undefined && previous !== '..') segments.pop(); else if (!absolute) segments.push('..');
                // ```
                match previous {
                    Some(value) if *value != ".." => {
                        segments.pop();
                    }
                    _ if !absolute => {
                        segments.push("..");
                    }
                    _ => {}
                }
                continue;
            }
            // What: Keep a normal segment after normalizing earlier ones.
            // Why:
            //  The normalized output contains the segment once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // segments.push(segment);
            // ```
            segments.push(segment);
        }
    }
    // What:
    //  `.join("/")` places one slash between the kept segments in an owned `String`.
    // Why:
    //  The separators are exactly one per boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = segments.join('/');
    // ```
    let joined: String = segments.join("/");
    // What:
    //  A path that started at root gets its leading slash back.
    // Why:
    //  Splitting the first part removed the empty leading segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return absolute ? `/${joined}` : joined;
    // ```
    if absolute {
        // What: `format!` puts one leading slash before the normalized segments.
        // Why:
        //  The captured path from `/x/config` is absolute.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `/${joined}`;
        // ```
        return format!("/{joined}");
    }
    // What: `joined` is returned for paths that began with a relative segment.
    // Why:
    //  The captured relative config home stays relative.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return joined;
    // ```
    return joined;
}

/// What:
///  `global_lock_version` reads one tool's version from machine-global lock text.
/// Why:
///  The repair planner compares this version with the installed release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function globalLockVersion({ lockPath, lockText, toolName }): string | typeof NO_GLOBAL_LOCK_ROW { ... }
/// ```
pub fn global_lock_version(
    lock_path: &str,
    lock_text: &str,
    tool_name: &str,
) -> Result<Option<String>, InstallationGateError> {
    // What:
    //  `trimmed` borrows the lock text with ECMAScript whitespace removed.
    // Why:
    //  Empty or whitespace-only text names no global lock row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lockText.trim() === '') return NO_GLOBAL_LOCK_ROW;
    // ```
    let trimmed: &str = crate::installation_javascript_text::javascript_trimmed(lock_text);
    // What:
    //  An empty trimmed lock text returns the absent-row value `None`.
    // Why:
    //  This is the captured `NO_GLOBAL_LOCK_ROW` case for an empty file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (trimmed === '') return NO_GLOBAL_LOCK_ROW;
    // ```
    if trimmed.is_empty() {
        // What: `Ok(None)` returns the success variant with no row.
        // Why:  Missing lock text is not an error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_GLOBAL_LOCK_ROW;
        // ```
        return Ok(None);
    }
    // What:
    //  `parsed` is the JSON value tree decoded from the lock text.
    // Why:
    //  The row lookup needs typed JSON objects and string fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed: unknown = JSON.parse(lockText);
    // ```
    let parsed: serde_json::Value = match serde_json::from_str(lock_text) {
        Ok(value) => value,
        Err(error) => {
            // What:
            //  `Err` wraps the refusal naming the lock path and the normalized sentence.
            // Why:
            //  Malformed JSON is a refusal with the captured message prefix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new NativeGateError(`the machine-global lock ${lockPath} is not JSON this install can read: ${String(error)}`);
            // ```
            return Err(InstallationGateError::new(format!(
                "the machine-global lock {lock_path} is not JSON this install can read: {error}"
            )));
        }
    };
    // What:
    //  `tools` borrows the top-level `tools` member.
    // Why:
    //  The wrapper row lives under the lock's tools map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tools = parsed?.tools;
    // ```
    let tools: Option<&serde_json::Map<String, serde_json::Value>> = match parsed.as_object() {
        Some(object) => object.get("tools").and_then(serde_json::Value::as_object),
        None => None,
    };
    // What:
    //  An absent or non-object tools map has no row.
    // Why:
    //  The captured reader treats null, missing and non-object tools as no row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof tools !== 'object' || tools === null) return NO_GLOBAL_LOCK_ROW;
    // ```
    let Some(tools_map) = tools else {
        // What: `Ok(None)` reports no row without an error.
        // Why:  A lock lacking a tools object is allowed to name no wrapper row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_GLOBAL_LOCK_ROW;
        // ```
        return Ok(None);
    };
    // What:
    //  `row` borrows the tool's JSON object, when present and an object.
    // Why:
    //  The version field is read only from an object row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = tools[toolName];
    // ```
    let row: Option<&serde_json::Map<String, serde_json::Value>> = tools_map
        .get(tool_name)
        .and_then(serde_json::Value::as_object);
    // What:
    //  An absent or non-object row has no version.
    // Why:
    //  Null rows and other tool ids leave the wrapper row absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (typeof row !== 'object' || row === null) return NO_GLOBAL_LOCK_ROW;
    // ```
    let Some(row_map) = row else {
        // What: `Ok(None)` reports no row so the planner leaves the lock alone.
        // Why:  The captured reader treats an absent row as `NO_GLOBAL_LOCK_ROW`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_GLOBAL_LOCK_ROW;
        // ```
        return Ok(None);
    };
    // What:
    //  `version` borrows the row's version string when it is a JSON string.
    // Why:
    //  Numeric and other non-string versions count as absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const version = row.version;
    // ```
    let version: Option<&str> = row_map
        .get("version")
        .and_then(serde_json::Value::as_str);
    // What:
    //  `version.map(String::from)` copies a present string into an owned `Option<String>`.
    // Why:
    //  The caller owns the version text after the lock text is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return typeof version === 'string' ? version : NO_GLOBAL_LOCK_ROW;
    // ```
    return Ok(version.map(String::from));
}

/// What:
///  `machine_global_lock_repair` plans one-row chromapm repair when the lock row is older than the release.
/// Why:
///  A lock row equal to or newer than the installed release is left alone,
///  while a missing lock or missing wrapper row needs no repair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export async function machineGlobalLockRepair({ repository, version }): Promise<MachineGlobalLockRepair | typeof NO_MACHINE_GLOBAL_LOCK_REPAIR> { ... }
/// ```
pub fn machine_global_lock_repair(
    environment: &MachineGlobalEnvironment,
    repository: &str,
    version: &str,
) -> Result<Option<MachineGlobalLockRepair>, InstallationGateError> {
    // What:
    //  `lock_path` is the resolved machine-global lock path.
    // Why:
    //  The reader and its refusal messages name this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockPath = globalLockPath({ environment });
    // ```
    let lock_path: String = global_lock_path(environment)?;
    // What:
    //  `path` is the lock path borrowed as `&Path` for the file reader.
    // Why:
    //  The file reader takes a path reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = lockPath;
    // ```
    let path: &std::path::Path = std::path::Path::new(lock_path.as_str());
    // What:
    //  `lock_text` is the lock's text, empty when the file is absent.
    // Why:
    //  An absent machine-global lock needs no repair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockText = await readOrEmpty({ path: lockPath });
    // ```
    let lock_text: String = read_or_empty(path)?;
    // What:
    //  `locked_version` reads the wrapper row's version from the lock text.
    // Why:
    //  Comparing it with the installed release decides whether a repair is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lockedVersion = globalLockVersion({ lockPath, lockText, toolName: wrapperToolName });
    // ```
    let locked_version: Option<String> = global_lock_version(lock_path.as_str(), lock_text.as_str(), WRAPPER_TOOL_NAME)?;
    // What:
    //  `Some(value)` carries a present row version; `None` means the row is absent.
    // Why:
    //  Only a present row can trigger a repair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lockedVersion === NO_GLOBAL_LOCK_ROW) return NO_MACHINE_GLOBAL_LOCK_REPAIR;
    // ```
    let Some(previous_version) = locked_version else {
        // What: `Ok(None)` returns the success variant with no repair.
        // Why:  A missing row leaves the lock untouched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_MACHINE_GLOBAL_LOCK_REPAIR;
        // ```
        return Ok(None);
    };
    // What:
    //  `order` compares the locked release with the installed release.
    // Why:
    //  A row at or above the installed release needs no repair, and a malformed release refuses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (compareReleases({ left: lockedVersion, right: version }) >= 0) return NO_MACHINE_GLOBAL_LOCK_REPAIR;
    // ```
    let order: Ordering = compare_releases(previous_version.as_str(), version)?;
    // What:
    //  An ordering that is equal or greater means no repair is needed.
    // Why:
    //  The captured rule leaves a row not older than the release alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (order !== Ordering::Less) return Ok(None);
    // ```
    if order != Ordering::Less {
        // What: `Ok(None)` returns no planned repair.
        // Why:  The installed release does not make this row old.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NO_MACHINE_GLOBAL_LOCK_REPAIR;
        // ```
        return Ok(None);
    }
    // What:
    //  `step` is the captured one-row machine-global update step, owning its strings.
    // Why:
    //  Older-lock warnings name this command, so it must plan exactly this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const step: InstallStep = { program: 'chromapm', args: ['update', '--global', wrapperToolName], repository, markers: ['moved', 'wrote'] };
    // ```
    let step: InstallStep = InstallStep {
        program: String::from("chromapm"),
        args: vec![
            String::from("update"),
            String::from("--global"),
            String::from(WRAPPER_TOOL_NAME),
        ],
        repository: repository.to_owned(),
        markers: vec![String::from("moved"), String::from("wrote")],
    };
    // What:
    //  `Some(MachineGlobalLockRepair { step, locked_version: previous_version })`
    //  returns the planned repair and the version it replaces.
    // Why:
    //  The install prints the old and new release around the step it runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { step, lockedVersion };
    // ```
    return Ok(Some(MachineGlobalLockRepair {
        step,
        locked_version: previous_version,
    }));
}
