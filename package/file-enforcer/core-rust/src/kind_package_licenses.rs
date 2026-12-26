//! What:
//!  The `package-licenses` rule kind:
//! copy the license texts a package needs into its `LICENSES` directory.
//! Why:
//!  Each package's manifest license expression decides which texts must ship in its artifact;
//! texts the tool owns
//!  (the keys of `texts` and of `packageTexts`) that are no longer required are removed,
//! and any other file in the directory is left alone.
//!  A manifest with no license expression is not managed at all.
//!  A requirement names a whole SPDX id of the expression,
//! never a substring of it,
//! so an `AGPL-3.0-or-later` manifest never pulls the `GPL-3.0-or-later` text.
//!  A text under `texts` comes from one repository-wide source and serves every package.
//!  A text under `packageTexts` is rendered for each package from one template and that package's own
//! copyright line:
//! the line names the upstream author of the crate the package forked,
//! so no package receives another author's line.
//!  A package that needs such a text and has no copyright line fails the run,
//! and the text is removed once the expression stops naming the id.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function packageLicensesRule(manifests: string[], directory: string, texts: Record<string, string>, packageTexts: Record<string, PackageText>, requires: Requirement[]): Rule
//! ```

/// Imports `LicenseRequirement`,
/// `PackageText` from `crate::config_parts`.
use crate::config_parts::{
    LicenseRequirement,
    PackageText,
};
/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `parent_directory` from `crate::path_text`.
use crate::path_text::parent_directory;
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
/// Imports `BTreeMap`,
/// `BTreeSet` from `std::collections`.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
///  A planned `package-licenses` rule.
/// Why:
///  Holds the manifest globs,
/// the directory name,
/// the owned texts and the requirement table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PackageLicensesRule implements Rule { ... }
/// ```
pub struct PackageLicensesRule {
    /// Rule id.
    pub id: String,
    /// Manifest globs.
    pub manifests: Vec<String>,
    /// Directory name beside each manifest.
    pub directory: String,
    /// License id to the repository-wide source path of its text.
    pub texts: BTreeMap<String, String>,
    /// License id to the text each package renders from one template and its own copyright line.
    pub package_texts: BTreeMap<String, PackageText>,
    /// Which texts an expression needs.
    pub requires: Vec<LicenseRequirement>,
}

/// What:
///  Read the license expression out of one manifest.
///  `Option<String>` is "text or nothing" (TS:
/// `string | undefined`).
/// Why:
///  `package.json` holds it under `license`,
/// `Cargo.toml` under `[package] license`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function licenseOf(manifestPath: string, text: string): string | undefined
/// ```
fn license_of(
    manifest: &str,
    text: &str,
) -> Result<Option<String>, Diagnostic> {
    if manifest.ends_with("package.json") {
        let value: serde_json::Value = match serde_json::from_str(text) {
            Ok(value) => value,
            Err(error) => {
                let message = format!("{manifest} is not valid JSON: {error}");
                return Err(Diagnostic::new("manifest-invalid", &message).with_path(manifest));
            }
        };
        return Ok(value
            .get("license")
            .and_then(serde_json::Value::as_str)
            .map(str::to_string));
    }
    let document: toml_edit::DocumentMut = match text.parse() {
        Ok(document) => document,
        Err(error) => {
            let message = format!("{manifest} is not valid TOML: {error}");
            return Err(Diagnostic::new("manifest-invalid", &message).with_path(manifest));
        }
    };
    let Some(package) = document.get("package") else {
        return Ok(None);
    };
    let Some(item) = package.get("license") else {
        return Ok(None);
    };
    return Ok(item.as_str().map(str::to_string));
}

/// What:
///  Whether a character separates two SPDX ids.
/// Why:
///  `split` takes this instead of a closure,
/// because a closure that captures nothing is a named function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSpdxSeparator(character: string): boolean
/// ```
fn is_spdx_separator(character: char) -> bool {
    return character.is_whitespace() || matches!(character, '(' | ')');
}

/// What:
///  Whether a split token is a license id rather than an operator or an empty piece.
/// Why:
///  The operators `AND`,
/// `OR` and `WITH` join ids and are not ids themselves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSpdxOperand(token: string): boolean
/// ```
fn is_spdx_operand(token: &&str) -> bool {
    return !token.is_empty() && !matches!(*token, "AND" | "OR" | "WITH");
}

/// What:
///  The SPDX license ids a manifest license expression names,
/// each read whole.
/// Why:
///  A requirement names an id,
/// so a substring match would let `AGPL-3.0-or-later` satisfy a `GPL-3.0-or-later` requirement.
///  Operators and parentheses split the ids and are not ids themselves;
/// one linear pass keeps this total for an expression of any length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spdxOperands(expression: string): Set<string>
/// ```
fn spdx_operands(expression: &str) -> BTreeSet<&str> {
    return expression
        .split(is_spdx_separator)
        .filter(is_spdx_operand)
        .collect();
}

/// What:
///  Whether one requirement applies to a manifest's license expression.
/// Why:
///  `operand` matches one whole SPDX id and never a substring,
///  while the legacy `contains` field keeps the substring match the configuration on `main` uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requirementMatches(requirement: LicenseRequirement, expression: string, operands: Set<string>): boolean
/// ```
fn requirement_matches(
    requirement: &LicenseRequirement,
    expression: &str,
    operands: &BTreeSet<&str>,
) -> bool {
    if let Some(contains) = &requirement.contains {
        return expression.contains(contains);
    }
    if let Some(operand) = &requirement.operand {
        return operands.contains(operand.as_str());
    }
    return false;
}

/// What:
///  The text a template carries where a package's own copyright line is written.
/// Why:
///  One template serves packages with different upstream authors,
/// so the line that names the author is substituted per package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COPYRIGHT_PLACEHOLDER = '{{copyright}}';
/// ```
const COPYRIGHT_PLACEHOLDER: &str = "{{copyright}}";

/// What:
///  Read one license template and check it can carry a copyright line.
/// Why:
///  A template without the placeholder would silently drop the upstream author's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTemplate(view: View, path: string): string
/// ```
fn read_template(
    view: &mut View,
    path: &str,
) -> Result<String, Diagnostic> {
    let Some(template) = view.read_text(path)? else {
        let message = format!("the license template {path} does not exist");
        return Err(Diagnostic::new("input-missing", &message).with_path(path));
    };
    if !template.contains(COPYRIGHT_PLACEHOLDER) {
        let message = format!(
            "the license template {path} has no {COPYRIGHT_PLACEHOLDER} placeholder for a package's copyright line"
        );
        return Err(Diagnostic::new("license-template-placeholder", &message).with_path(path));
    }
    return Ok(template);
}

/// What:
///   How the `package-licenses` kind plugs into the engine:
/// its id,
/// its kind name and its plan.
/// Why:
///   The plan reads each manifest's license expression,
/// copies the required texts,
/// and removes only the texts this rule owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PackageLicensesRule implements Rule { id(); kind(); plan(view) }
/// ```
impl Rule for PackageLicensesRule {
    /// The rule id.
    fn id(&self) -> &str {
        return &self.id;
    }

    /// The kind tag.
    fn kind(&self) -> &str {
        return "package-licenses";
    }

    /// Writes each required license text whole.
    fn whole_file(&self) -> bool {
        return true;
    }

    /// What:
    ///  Work out each package directory's required texts,
    /// copy those with a repository-wide source,
    /// render those each package carries from its template and copyright line,
    /// and prune owned texts that are not required.
    /// Why:
    ///  A package with both a `package.json` and a `Cargo.toml` needs the union of what each asks for.
    ///  A rendered text names the upstream author of that package,
    /// so its copyright line is chosen per package and no package receives another's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan(view: View): RulePlan
    /// ```
    fn plan(
        &self,
        view: &mut View,
    ) -> Result<RulePlan, Diagnostic> {
        let mut required: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for pattern in &self.manifests {
            for manifest in expand_glob(view, pattern, EntryKind::File)? {
                let package_dir = parent_directory(&manifest).to_string();
                let text = view.read_text(&manifest)?.unwrap_or_default();
                // A manifest without a license expression is not managed: its texts are neither added nor pruned.
                if let Some(expression) = license_of(&manifest, &text)? {
                    let operands = spdx_operands(&expression);
                    let wanted = required.entry(package_dir).or_default();
                    for requirement in &self.requires {
                        if requirement_matches(requirement, &expression, &operands) {
                            for license in &requirement.texts {
                                wanted.insert(license.clone());
                            }
                        }
                    }
                }
            }
        }
        let mut plan = RulePlan::default();
        let mut templates: BTreeMap<String, String> = BTreeMap::new();
        for (package_dir, wanted) in &required {
            for (license, source) in &self.texts {
                let target = format!("{package_dir}/{}/{license}.txt", self.directory);
                if wanted.contains(license) {
                    let Some(content) = view.read_bytes(source)? else {
                        let message = format!("the license text {source} does not exist");
                        return Err(Diagnostic::new("input-missing", &message).with_path(source));
                    };
                    // A copy of the target path so the plan can list it as an output.
                    plan.outputs.push(target.clone());
                    plan.changes.push(Change::Write {
                        path: target,
                        content,
                        mode: None,
                    });
                } else if view.mode_of(&target)?.is_some() {
                    plan.changes.push(Change::Remove {
                        path: target,
                    });
                }
            }
            for (license, package_text) in &self.package_texts {
                let target = format!("{package_dir}/{}", package_text.path);
                let owns_text = package_text.copyrights.contains_key(package_dir);
                if wanted.contains(license) {
                    let Some(copyright) = package_text.copyrights.get(package_dir) else {
                        if view.mode_of(&target)?.is_some() {
                            // Another author's text stays byte for byte; this config does not own it.
                            continue;
                        }
                        let message = format!(
                            "{target} is required by the license expression of {package_dir}, and packageTexts.{license}.copyrights names no copyright line for {package_dir}: add the upstream author's copyright line there."
                        );
                        return Err(
                            Diagnostic::new("license-text-missing", &message).with_path(&target)
                        );
                    };
                    let template = match templates.get(license) {
                        Some(template) => template.clone(),
                        None => {
                            let template = read_template(view, &package_text.template)?;
                            templates.insert(license.clone(), template.clone());
                            template
                        }
                    };
                    let content = template.replace(COPYRIGHT_PLACEHOLDER, copyright);
                    // A copy of the target path so the plan can list it as an output.
                    plan.outputs.push(target.clone());
                    plan.changes.push(Change::Write {
                        path: target,
                        content: content.into_bytes(),
                        mode: None,
                    });
                } else if owns_text && view.mode_of(&target)?.is_some() {
                    plan.changes.push(Change::Remove {
                        path: target,
                    });
                }
            }
        }
        return Ok(plan);
    }
}
