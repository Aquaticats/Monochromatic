//! What:
//!  The `publish-exports` rule kind:
//! keep each published package's `publishConfig.exports` equal to its `exports` map without the
//! `./ts` source subpaths.
//! Why:
//!  `doc/decision/npm-publishing.md` says the published surface is the built artifact and that
//!  `publishConfig.exports` strips `./ts` at publish time;
//!  a package that carries no such override would publish its untested TypeScript source subpath.
//!  A private package is skipped because it is never published.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function publishExportsRule(manifests: string[]): Rule
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `Comparable` from `crate::json_compare`.
use crate::json_compare::Comparable;
/// Imports `JsonText`,
/// `parse_json_text` from `crate::json_ops`.
use crate::json_ops::{
    JsonText,
    parse_json_text,
};
/// Imports `BYTE_ORDER_MARK`,
/// `MANIFEST_BYTES_MAX`,
/// `not_jsonc` from `crate::kind_json_keys`.
use crate::kind_json_keys::{
    BYTE_ORDER_MARK,
    MANIFEST_BYTES_MAX,
    not_jsonc,
};
/// Imports `EntryKind` from `crate::real_fs`.
use crate::real_fs::EntryKind;
/// Imports `Change`,
/// `Rule`,
/// `RulePlan` from `crate::rule`.
use crate::rule::{
    Change,
    Rule,
    RulePlan,
};
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `expand_glob` from `crate::view_glob`.
use crate::view_glob::expand_glob;

/// What:
///  The export subpath key that exposes TypeScript source.
/// Why:
///  A published package must offer only its built artifact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TYPESCRIPT_SOURCE_SUBPATH = './ts';
/// ```
const TYPESCRIPT_SOURCE_SUBPATH: &str = "./ts";

/// What:
///  A planned `publish-exports` rule.
/// Why:
///  Holds the manifest globs the rule reads and rewrites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PublishExportsRule implements Rule { id: string; manifests: string[] }
/// ```
pub struct PublishExportsRule {
    /// Rule id.
    pub id: String,
    /// Manifest globs.
    pub manifests: Vec<String>,
}

/// What:
///  Whether one `exports` key exposes TypeScript source.
/// Why:
///  `./ts` and every subpath below `./ts/` are the source surface the decision record strips at publish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSourceSubpath(key: string): boolean {
///   return key === './ts' || key.startsWith('./ts/');
/// }
/// ```
fn is_source_subpath(key: &str) -> bool {
    if key == TYPESCRIPT_SOURCE_SUBPATH {
        return true;
    }
    return key
        .strip_prefix(TYPESCRIPT_SOURCE_SUBPATH)
        .is_some_and(|rest| return rest.starts_with('/'));
}

/// What:
///  A manifest that already carries the wanted publish exports.
/// Why:
///  The rule leaves a conforming manifest byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unchanged = (text: string): Transformed => ({ text, findings: [] });
/// ```
fn unchanged(text: &str) -> Result<String, Diagnostic> {
    return Ok(text.to_string());
}

/// What:
///  The finding for a `publishConfig` member that is not an object.
/// Why:
///  The rule owns `publishConfig.exports`,
///  so it must name the value it cannot set a member inside instead of rewriting the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishConfigNotAnObject(manifest: string, token: string, shape: string): Diagnostic
/// ```
fn publish_config_not_an_object(
    manifest: &str,
    token: &str,
    shape: &str,
) -> Diagnostic {
    let message = format!(
        "{manifest}: publishConfig holds {token}, which is {shape}; publish-exports sets a member inside publishConfig, so it must be an object"
    );
    return Diagnostic::new("manifest-shape", &message)
        .with_path(manifest)
        .with_hint(
            "write publishConfig as an object, or remove it if this manifest should not be managed",
        );
}

/// What:
///  The finding for a manifest whose root is not an object.
/// Why:
///  A package manifest is an object;
///  the rule cannot read `exports` or `publishConfig` from anything else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rootNotAnObject(manifest: string, token: string, shape: string): Diagnostic
/// ```
fn root_not_an_object(
    manifest: &str,
    token: &str,
    shape: &str,
) -> Diagnostic {
    let message = format!(
        "{manifest}: the document root holds {token}, which is {shape}; publish-exports sets members in the root, so it must be an object"
    );
    return Diagnostic::new("manifest-shape", &message).with_path(manifest);
}

/// What:
///  The `exports` value without its TypeScript source subpaths.
/// Why:
///  That is exactly the publish-time surface `publishConfig.exports` must carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exportsWithoutSource(exports: Record<string, unknown>): Record<string, unknown>
/// ```
fn exports_without_source(
    exports: &serde_json::Map<String, serde_json::Value>
) -> serde_json::Map<String, serde_json::Value> {
    let mut filtered = serde_json::Map::new();
    for (key, value) in exports {
        if is_source_subpath(key) {
            continue;
        }
        // `insert` keeps the original member order because serde_json enables `preserve_order`.
        filtered.insert(key.clone(), value.clone());
    }
    return filtered;
}

/// What:
///  Adds `publishConfig.exports` to a manifest whose `publishConfig` object already exists.
/// Why:
///  Splitting the two shapes keeps the splice for an existing object and for a new object apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withPublishConfig(
///   document: JsonText,
///   wanted: unknown,
/// ): string | undefined
/// ```
fn with_publish_config(
    document: &JsonText,
    wanted: &serde_json::Value,
) -> Result<String, Diagnostic> {
    let Some(publish_node) = document.node(&["publishConfig".to_string()]) else {
        return Err(Diagnostic::new(
            "manifest-invalid",
            "publishConfig disappeared during planning",
        ));
    };
    if let Some(existing) = document.node(&["publishConfig".to_string(), "exports".to_string()]) {
        if existing.json_value().as_ref() == Some(wanted) {
            return Ok(String::new());
        }
        return Ok(document.replaced_with_json(&existing, wanted));
    }
    return match document.with_member_json(&publish_node, "exports", wanted) {
        Some(edited) => Ok(edited),
        None => Err(Diagnostic::new(
            "manifest-invalid",
            "publishConfig is not an object",
        )),
    };
}

/// What:
///  The edited manifest text,
///  or the original text when the manifest is private,
///  has no `./ts` export,
///  or already carries the wanted `publishConfig.exports`.
/// Why:
///  The rule keeps every byte outside the one member it owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function transform(manifest: string, text: string): string
/// ```
fn transform(
    manifest: &str,
    text: &str,
) -> Result<String, Diagnostic> {
    let (mark, body) = match text.strip_prefix(BYTE_ORDER_MARK) {
        Some(rest) => (BYTE_ORDER_MARK, rest),
        None => ("", text),
    };
    let document = match parse_json_text(body) {
        Ok(document) => document,
        Err(error) => return Err(not_jsonc(manifest, &error.to_string())),
    };
    let Some(root) = document.node(&[]) else {
        return unchanged(text);
    };
    if !root.is_object() {
        return Err(root_not_an_object(
            manifest,
            document.token(&root),
            root.shape(),
        ));
    }
    if document
        .node(&["private".to_string()])
        .is_some_and(|node| return node.comparable() == Comparable::Bool(true))
    {
        return unchanged(text);
    }
    let Some(exports_node) = document.node(&["exports".to_string()]) else {
        return unchanged(text);
    };
    let Some(exports_value) = exports_node.json_value() else {
        return Err(Diagnostic::new(
            "manifest-invalid",
            &format!("{manifest}: exports holds text a JSON value cannot hold"),
        )
        .with_path(manifest));
    };
    let Some(exports_object) = exports_value.as_object() else {
        return unchanged(text);
    };
    if !exports_object
        .keys()
        .any(|key| return is_source_subpath(key))
    {
        return unchanged(text);
    }
    let wanted = serde_json::Value::Object(exports_without_source(exports_object));
    let Some(publish_node) = document.node(&["publishConfig".to_string()]) else {
        // A manifest without publishConfig gains one object member before the exports override.
        let Some(with_config) = document.with_member(&root, "publishConfig", "{}") else {
            return unchanged(text);
        };
        let config_document = match parse_json_text(&with_config) {
            Ok(parsed) => parsed,
            Err(error) => return Err(not_jsonc(manifest, &error.to_string())),
        };
        let edited = with_publish_config(&config_document, &wanted)?;
        if edited.is_empty() {
            return unchanged(text);
        }
        return Ok(format!("{mark}{edited}"));
    };
    if !publish_node.is_object() {
        return Err(publish_config_not_an_object(
            manifest,
            document.token(&publish_node),
            publish_node.shape(),
        ));
    }
    let edited = if let Some(existing) =
        document.node(&["publishConfig".to_string(), "exports".to_string()])
    {
        if existing.json_value().as_ref() == Some(&wanted) {
            return unchanged(text);
        }
        document.replaced_with_json(&existing, &wanted)
    } else {
        match document.with_member_json(&publish_node, "exports", &wanted) {
            Some(edited) => edited,
            None => return unchanged(text),
        }
    };
    return Ok(format!("{mark}{edited}"));
}

/// What:
///   How the `publish-exports` kind plugs into the engine:
/// its id,
/// its kind name,
/// `composes` and its plan.
/// Why:
///   It transforms each matching manifest in place,
///   so it composes with the `json-keys` rule that also edits manifests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PublishExportsRule implements Rule { id(); kind(); composes(): true; plan(view) }
/// ```
impl Rule for PublishExportsRule {
    /// The rule id.
    fn id(&self) -> &str {
        return &self.id;
    }

    /// The kind tag.
    fn kind(&self) -> &str {
        return "publish-exports";
    }

    /// Owns only the `exports` member of a hand-written manifest.
    fn whole_file(&self) -> bool {
        return false;
    }

    /// Transforms a file in place,
    /// so it composes with other transforming rules.
    fn composes(&self) -> bool {
        return true;
    }

    /// What:
    ///  Transform each matching manifest and plan a write for the ones that changed.
    /// Why:
    ///  Conforming and private manifests plan no change,
    ///  and one unreadable or malformed manifest becomes a finding of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan(view: View): RulePlan
    /// ```
    fn plan(
        &self,
        view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        let mut plan = RulePlan::default();
        let mut manifests: Vec<String> = Vec::new();
        for pattern in &self.manifests {
            manifests.extend(expand_glob(view, pattern, EntryKind::File)?);
        }
        manifests.sort();
        manifests.dedup();
        for manifest in manifests {
            // What:
            //  `plan.outputs.push(manifest.clone())` appends an OWNED copy of this manifest's path to the
            //  plan's declared outputs. `manifest` was moved out of the `manifests` vector by the `for`
            //  loop; `.clone()` allocates a fresh `String` (sibling: borrowed `&str`) so the read and write
            //  below can still use `manifest`.
            // Why:
            //  The rule owns its keys in this manifest even when the manifest already conforms and plans no write.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // plan.outputs.push(manifest);
            // ```
            plan.outputs.push(manifest.clone());
            let text = match view.read_text_at_most(&manifest, MANIFEST_BYTES_MAX) {
                Ok(Some(text)) => text,
                Ok(None) => continue,
                Err(error) => {
                    plan.errors.push(error);
                    continue;
                }
            };
            match transform(&manifest, &text) {
                Ok(edited) => {
                    if edited != text {
                        plan.changes.push(Change::Write {
                            path: manifest,
                            content: edited.into_bytes(),
                            mode: None,
                        });
                    }
                }
                Err(finding) => plan.errors.push(finding),
            }
        }
        return Ok(plan);
    }
}
