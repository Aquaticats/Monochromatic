//! What:
//!  Apply the connection rule's allow list to one run and report entries that matched nothing.
//! Why:
//!  The list tolerates today's servers with a reason each and can only shrink as servers move.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // filter allowed files and test modules, then report every allow entry that matched no listener
//! ```

/// Import the rule id from the parent module.
/// What:
///  The parent module holds the rule identifier every filtered finding carries.
/// Why:
///  One spelling of the id keeps the dead-entry finding beside the listener finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RULE } from './rust_only_the_library_takes_connections.ts';
/// ```
use super::RULE;
/// Import owned findings,
/// severity,
/// test detection and the plan model.
/// What:
///  `Diagnostic` and `Severity` shape findings,
/// `is_test_only` recognizes test declarations,
///  `lexical_normal` and `path_matches` normalize paths,
/// `FilePlan` and `FileOutcome` carry one file,
///  `ConnectionAllow` holds one allow entry,
/// and `RustSource` parses parent `mod` lines.
/// Why:
///  The allow list is applied after the per-file rules over the plans they produced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Diagnostic, Severity } from './diagnostic.ts';
/// import { isTestOnly } from './layout_source_facts.ts';
/// import { lexicalNormal } from './markdown_lfs_target.ts';
/// import { fileStart } from './run_failure.ts';
/// import { FileOutcome } from './run_file.ts';
/// import { displayName } from './run_paths.ts';
/// import { FilePlan, RootRules } from './run_plan.ts';
/// import { ConnectionAllow } from './rust_rule_settings.ts';
/// import { RustSource } from './rust_source.ts';
/// ```
use crate::{
    diagnostic::{
        Diagnostic,
        Severity,
    },
    layout_source_facts::is_test_only,
    markdown_lfs_target::lexical_normal,
    run_failure::file_start,
    run_file::FileOutcome,
    run_paths::display_name,
    run_plan::{
        FilePlan,
        RootRules,
    },
    rust_rule_settings::ConnectionAllow,
    rust_source::RustSource,
};
/// Import syntax node casts for parent `mod` lines.
/// What:
///  `AstNode` provides `cast`,
/// `ast::Module` recognizes `mod` items and `HasName` reads their names.
/// Why:
///  The parent declaration holds the `#[cfg(test)]` attribute the file does not carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AstNode, ast, ast.HasName } from 'ra_ap_syntax';
/// ```
use ra_ap_syntax::{
    AstNode,
    ast,
    ast::HasName,
};
/// Import ordered collections and native paths.
/// What:
///  `BTreeMap` and `BTreeSet` key entries and matches in order,
/// while `Path` and `PathBuf` hold file paths.
/// Why:
///  Stable order makes dead-entry findings deterministic and keys avoid rescanning the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const known = new Map<string, Allow>(); const used = new Set<string>();
/// ```
use std::{
    collections::{
        BTreeMap,
        BTreeSet,
    },
    path::{
        Path,
        PathBuf,
    },
};

/// What:
///  The module name a file declares,
///  for matching its parent `mod` line.
/// Why:
///  A test-only file module is test code even though the file itself carries no attribute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleNameOf(file: Path): string | undefined;
/// ```
fn module_name_of(file: &Path) -> Option<String> {
    let stem: &str = file.file_stem()?.to_str()?;
    if stem == "mod" {
        let folder: &str = file.parent()?.file_name()?.to_str()?;
        return Some(String::from(folder));
    }
    let plain: &str = stem.strip_prefix("r#").unwrap_or(stem);
    return Some(String::from(plain));
}

/// What:
///  List the module files that could hold the `mod` line declaring one file.
/// Why:
///  Only those parents can mark a file module for test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parentModuleFiles(file: Path): Path[];
/// ```
fn parent_module_files(file: &Path) -> Vec<PathBuf> {
    let mut candidates: BTreeSet<PathBuf> = BTreeSet::<PathBuf>::new();
    let Some(parent) = file.parent() else {
        return Vec::<PathBuf>::new();
    };
    let stem: String = file
        .file_stem()
        .and_then(|value| value.to_str())
        .map(String::from)
        .unwrap_or_default();
    if stem == "mod" {
        if let Some(grand) = parent.parent() {
            for name in ["mod.rs", "lib.rs", "main.rs"] {
                candidates.insert(grand.join(name));
            }
            if let Some(folder) = parent.file_name().and_then(|value| value.to_str()) {
                candidates.insert(grand.join(format!("{folder}.rs")));
            }
        }
    } else {
        for name in ["mod.rs", "lib.rs", "main.rs"] {
            candidates.insert(parent.join(name));
        }
        candidates.insert(parent.with_extension("rs"));
        if let Some(grand) = parent.parent() {
            for name in ["lib.rs", "main.rs"] {
                candidates.insert(grand.join(name));
            }
        }
    }
    let mut result: Vec<PathBuf> = Vec::<PathBuf>::new();
    for candidate in candidates {
        if candidate != file && candidate.is_file() {
            result.push(candidate);
        }
    }
    return result;
}

/// What:
///  Whether a parent `mod` line declares this file under `#[cfg(test)]`.
/// Why:
///  A helper module loaded only for tests is test code and outside this rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDeclaredInTestModule(file: Path): boolean;
/// ```
fn is_declared_in_test_module(file: &Path) -> bool {
    let Some(name) = module_name_of(file) else {
        return false;
    };
    for parent in parent_module_files(file) {
        let Ok(text) = std::fs::read_to_string(&parent) else {
            continue;
        };
        let source: RustSource = RustSource::new(parent.to_string_lossy().into_owned(), text);
        for node in source.syntax().descendants() {
            let Some(module) = ast::Module::cast(node) else {
                continue;
            };
            if module.item_list().is_some() {
                continue;
            }
            let Some(module_name) = module.name() else {
                continue;
            };
            let raw_name: String = String::from(module_name.text().as_str());
            let plain: &str = raw_name.strip_prefix("r#").unwrap_or(raw_name.as_str());
            if plain == name.as_str() && is_test_only(module.syntax()) {
                return true;
            }
        }
    }
    return false;
}

/// What:
///  Whether a finding file is the entry's file or lies under its folder.
/// Why:
///  An allow entry names either one file or a package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathMatches(entry: Path, file: Path): boolean { return file.startsWith(entry); }
/// ```
fn path_matches(
    entry: &Path,
    file: &Path,
) -> bool {
    return file.starts_with(entry);
}

/// What:
///  Drop findings that the allow list tolerates and report entries that matched no listener.
/// Why:
///  The list tolerates today's servers and must keep shrinking as servers move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyAllowList(plans: FilePlan[], outcomes: FileOutcome[], cwd: Path): Diagnostic[];
/// ```
pub(crate) fn apply_allow_list(
    plans: &[FilePlan],
    outcomes: &mut [FileOutcome],
    cwd: &Path,
) -> Vec<Diagnostic> {
    let mut known: BTreeMap<(PathBuf, String), (Severity, ConnectionAllow)> =
        BTreeMap::<(PathBuf, String), (Severity, ConnectionAllow)>::new();
    let mut used: BTreeSet<(PathBuf, String)> = BTreeSet::<(PathBuf, String)>::new();
    let mut planned: BTreeSet<(PathBuf, String)> = BTreeSet::<(PathBuf, String)>::new();
    for (index, plan) in plans.iter().enumerate() {
        let RootRules::Rust {
            settings,
        } = &plan.root
        else {
            continue;
        };
        let Some(rule) = &settings.only_the_library_takes_connections else {
            continue;
        };
        let Some(outcome) = outcomes.get_mut(index) else {
            continue;
        };
        let mut entries: Vec<(&ConnectionAllow, PathBuf)> =
            Vec::<(&ConnectionAllow, PathBuf)>::new();
        for allow in &rule.allow {
            let resolved: PathBuf = lexical_normal(&plan.config.base.join(allow.path.as_str()));
            let key: (PathBuf, String) = (plan.config.path.clone(), allow.path.clone());
            if path_matches(&resolved, &plan.absolute) {
                planned.insert(key.clone());
            }
            if !known.contains_key(&key) {
                known.insert(key, (rule.severity, allow.clone()));
            }
            entries.push((allow, resolved));
        }
        let mut has_finding: bool = false;
        for finding in &outcome.findings {
            if finding.code == RULE {
                has_finding = true;
                break;
            }
        }
        let test_module: bool = has_finding && is_declared_in_test_module(plan.absolute.as_path());
        let mut kept: Vec<Diagnostic> = Vec::<Diagnostic>::new();
        for finding in outcome.findings.drain(..) {
            if finding.code != RULE {
                kept.push(finding);
                continue;
            }
            if test_module {
                continue;
            }
            let mut allowed: bool = false;
            for (allow, resolved) in &entries {
                if path_matches(resolved, &plan.absolute) {
                    used.insert((plan.config.path.clone(), allow.path.clone()));
                    allowed = true;
                }
            }
            if !allowed {
                kept.push(finding);
            }
        }
        outcome.findings = kept;
    }
    let mut dead: Vec<Diagnostic> = Vec::<Diagnostic>::new();
    for ((config_path, entry_path), (severity, allow)) in known {
        let entry_key: (PathBuf, String) = (config_path.clone(), entry_path);
        if used.contains(&entry_key) || !planned.contains(&entry_key) {
            continue;
        }
        let filename: String = display_name(config_path.as_path(), cwd);
        let message: String = format!(
            "The allow entry `{}` in {} matches no place that listens; remove it so the list keeps shrinking (reason: {}).",
            allow.path, filename, allow.reason
        );
        let mut finding: Diagnostic =
            Diagnostic::new(RULE, severity, message, filename, file_start());
        finding.help = Some(String::from(
            "Delete this entry from the rust/only-the-library-takes-connections allow list.",
        ));
        dead.push(finding);
    }
    return dead;
}
