//! What:
//!  Reading `cargo metadata`'s answer and finding this crate among the workspace members.
//! Why:
//!  the fresh-build step asks Cargo where its target and build directories are instead of
//!  guessing from a configuration file,
//!  and the package name it finds is what `cargo clean --package` removes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { memberOf, workspaceOf, type CargoWorkspace } from './native-build-fresh-workspace.ts';
//! ```

/// Import the refusal type every reader branch returns.
///
/// What:
///     `FreshBuildError` is this crate's typed fresh-build refusal.
/// Why:
///     workspace refusals carry the TypeScript class name and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error('cargo metadata ...');
/// ```
use crate::fresh_build_error::FreshBuildError;

/// Import `Value` for the parsed metadata JSON tree.
///
/// What:
///     `Value` is serde_json's owned JSON value;
///     its siblings `Map` and `Number` are parts of it rather than a whole document.
/// Why:
///     Cargo's answer is read field by field without trusting its shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const parsed: unknown = JSON.parse(printed);
/// ```
use serde_json::Value;

/// What:
///  `CargoMember` is one workspace member as Cargo describes it:
///  its package name and the manifest that names it.
///  `String` owns both fields instead of borrowing the JSON text.
/// Why:
///  `memberOf` compares the manifest path and returns the name after the parse ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CargoMember = { readonly name: string; readonly manifestPath: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CargoMember {
    /// The package name,
    /// as `cargo clean --package` takes it.
    pub name: String,
    /// The manifest path Cargo reported.
    pub manifest_path: String,
}

/// What:
///  `CargoWorkspace` is the part of `cargo metadata` the step reads:
///  the workspace root,
///  the target directory,
///  the optional build directory and the members.
///  Its sibling shape would keep the whole JSON tree,
///  which would leak fields the step never reads.
/// Why:
///  the step names the workspace root in refusals and checks the target directory against the package's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CargoWorkspace = {
///   readonly workspaceRoot: string;
///   readonly targetDirectory: string;
///   readonly buildDirectory?: string;
///   readonly members: readonly CargoMember[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CargoWorkspace {
    /// The workspace root Cargo named.
    pub workspace_root: String,
    /// Where Cargo puts final artifacts.
    pub target_directory: String,
    /// Where Cargo puts intermediate build state,
    /// when it names one.
    pub build_directory: Option<String>,
    /// Every member with both a text name and a text manifest path.
    pub members: Vec<CargoMember>,
}

/// What:
///  `text_field_of` reads one required text field from the parsed answer.
/// Why:
///  a missing or non-string field gets the refusal that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textFieldOf({ value, field }) {
///   if (typeof value !== 'string') throw new Error(`cargo metadata named no ${field}, ...`);
///   return value;
/// }
/// ```
fn text_field_of(
    value: Option<&Value>,
    field: &'static str,
) -> Result<String, FreshBuildError> {
    // `and_then(Value::as_str)` borrows text only for a JSON string.
    let text: Option<&str> = value.and_then(Value::as_str);
    // `Some(found)` is a required text field.
    if let Some(found) = text {
        return Ok(found.to_owned());
    }
    return Err(FreshBuildError::WorkspaceMissingTextField {
        field,
    });
}

/// What:
///  `member_or_nothing` reads one entry of Cargo's `packages` list,
///  returning its member fields only when both are text.
/// Why:
///  the TypeScript flattens malformed entries away instead of refusing the whole answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function memberOrNothing(value: unknown): readonly CargoMember[] {
///   if (typeof value !== 'object' || value === null) return [];
///   if (typeof name !== 'string' || typeof manifest !== 'string') return [];
///   return [{ name, manifestPath: manifest }];
/// }
/// ```
fn member_or_nothing(value: &Value) -> Option<CargoMember> {
    // `as_object` borrows the JSON object; arrays and primitives yield no member.
    let entry = value.as_object()?;
    // `get` finds the name field, then `as_str` requires text.
    let name: &str = entry.get("name").and_then(Value::as_str)?;
    // `get` finds the manifest path field, then `as_str` requires text.
    let manifest_path: &str = entry.get("manifest_path").and_then(Value::as_str)?;
    // `Some(CargoMember { .. })` is the valid member arm.
    return Some(CargoMember {
        name: name.to_owned(),
        manifest_path: manifest_path.to_owned(),
    });
}

/// What:
///  `workspace_of` reads `cargo metadata`'s printed answer into the facts this step uses.
/// Why:
///  the answer proves where Cargo will put the program before any clean or build runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function workspaceOf(printed: string): CargoWorkspace { ... }
/// ```
pub fn workspace_of(printed: &str) -> Result<CargoWorkspace, FreshBuildError> {
    // `serde_json::from_str` parses Cargo's JSON into one value.
    let parsed: Value = match serde_json::from_str(printed) {
        Ok(value) => value,
        Err(error) => {
            return Err(FreshBuildError::JsonSyntax {
                detail: error.to_string(),
            });
        }
    };
    // JavaScript `typeof []` is `object`, so an array passes the object check
    // and fails the packages lookup below.
    let is_object_or_array: bool = parsed.is_object() || parsed.is_array();
    if !is_object_or_array {
        return Err(FreshBuildError::WorkspaceAnswerNotJsonObject);
    }
    // `get("packages").and_then(Value::as_array)` requires a JSON array.
    let Some(listed) = parsed.get("packages").and_then(Value::as_array) else {
        return Err(FreshBuildError::WorkspaceAnswerNoPackages);
    };
    // `workspace_root` is the required root text field.
    let workspace_root: String = text_field_of(parsed.get("workspace_root"), "workspace_root")?;
    // `target_directory` is the required artifact directory text field.
    let target_directory: String =
        text_field_of(parsed.get("target_directory"), "target_directory")?;
    // `build_directory` is optional and kept only when the field is a string.
    let build_directory: Option<String> = parsed
        .get("build_directory")
        .and_then(Value::as_str)
        .map(str::to_owned);
    // `members` collects every entry that carries both member fields.
    let mut members: Vec<CargoMember> = Vec::new();
    for entry in listed {
        if let Some(member) = member_or_nothing(entry) {
            members.push(member);
        }
    }
    // `Ok(CargoWorkspace { .. })` carries the four facts the step reads.
    return Ok(CargoWorkspace {
        workspace_root,
        target_directory,
        build_directory,
        members,
    });
}

/// What:
///  `member_of` finds the workspace member whose manifest sits in `package_directory`
///  and returns its package name.
/// Why:
///  the package name is what `cargo clean --package` removes,
///  and a foreign workspace member list is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function memberOf({ workspace, packageDirectory }): string {
///   const wanted = `${packageDirectory}/Cargo.toml`;
///   const found = workspace.members.find((m) => m.manifestPath === wanted);
///   if (found === undefined) throw new Error(`no member of the workspace at ...`);
///   return found.name;
/// }
/// ```
pub fn member_of(
    workspace: &CargoWorkspace,
    package_directory: &str,
) -> Result<String, FreshBuildError> {
    // `wanted` is the manifest path this directory owns, spelled with one slash.
    let wanted: String = format!("{package_directory}/Cargo.toml");
    // `for` visits members in Cargo's order and returns the first exact manifest match.
    for member in &workspace.members {
        if member.manifest_path == wanted {
            return Ok(member.name.clone());
        }
    }
    // `Err` names the workspace root and the manifest path the search sought.
    return Err(FreshBuildError::WorkspaceMissingMember {
        workspace_root: workspace.workspace_root.clone(),
        wanted_manifest: wanted,
    });
}
