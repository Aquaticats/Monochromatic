//! What:
//!     Parses `cargo tree` normal-dependency lines and lists the manifests that decision depends on.
//! Why:
//!     The literal parser needs the called build's own features and every local manifest and workspace root.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseTreePackages(stdout: string): TreePackage[] | undefined;
//! function collectManifestPaths(target: CrateTarget, packages: TreePackage[]): string[] | undefined;
//! ```

/// What:
///     `CrateTarget` supplies the called manifest and workspace lock paths for the cache inputs.
/// Why:
///     The cache key includes the called manifest and its workspace root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CrateTarget } from './crate_target.ts';
/// ```
use crate::crate_target::CrateTarget;
/// What:
///     `workspace_manifest_path` derives the called workspace manifest beside its lockfile.
/// Why:
///     The called workspace root is a cache key input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { workspaceManifestPath } from './tokio_decision_cache.ts';
/// ```
use crate::tokio_decision_cache::workspace_manifest_path;
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` owns one.
/// Why:
///     Local package source paths from cargo tree become owned manifest paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `TreePackage` is one package line from `cargo tree` with its version,
///     enabled features and local manifest.
/// Why:
///     The normal tree gives the called crate's own build features,
///     leaving out dev,
///     build and proc-macro leakage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreePackage = { name: string; version: string; features: string[]; localManifest: string | undefined };
/// ```
pub(crate) struct TreePackage {
    /// Package name from the tree line.
    pub(crate) name: String,
    /// Package version without its leading `v`.
    pub(crate) version: String,
    /// Enabled features listed by the tree line.
    pub(crate) features: Vec<String>,
    /// Local path package manifest,
    /// or absent for registry and git packages.
    pub(crate) local_manifest: Option<PathBuf>,
}

/// What:
///     `parse_tree_packages` turns cargo tree lines into package names,
///     versions,
///     features and local manifests.
/// Why:
///     The parser needs only the tree format fields and must refuse malformed lines instead of guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTreePackages(stdout: string): TreePackage[] | undefined {
///   return stdout.split('\n').filter(Boolean).map(line => {
///     const tab = line.lastIndexOf('\t');
///     const spec = tab < 0 ? line : line.slice(0, tab);
///     const features = tab < 0 ? '' : line.slice(tab + 1).trim();
///     const parts = parseTreePackageSpec(spec.trim());
///     return { name: parts.name, version: parts.version, features: features.split(',').filter(Boolean), localManifest: localManifestFromSpec(spec.trim()) };
///   });
/// }
/// ```
pub(crate) fn parse_tree_packages(stdout: &str) -> Option<Vec<TreePackage>> {
    // `packages` collects each parsed tree line in output order.
    let mut packages: Vec<TreePackage> = Vec::new();
    for line in stdout.lines() {
        if line.is_empty() {
            continue;
        }
        // `rsplit_once` splits at the last tab so a tab inside a package path stays in the spec.
        let (package_spec_raw, feature_text): (&str, &str) = match line.rsplit_once('\t') {
            Some((spec, features)) => (spec, features.trim()),
            None => (line, ""),
        };
        // `package_spec` is the package name, version and optional source text.
        let package_spec: &str = package_spec_raw.trim();
        // `parts` reads the package name, version token and optional source from the spec.
        let parts: TreePackageSpec<'_> = parse_tree_package_spec(package_spec)?;
        // `local_manifest_from_source` finds a local path package's Cargo.toml from the parsed source.
        let local_manifest: Option<PathBuf> = local_manifest_from_source(parts.source);
        // `features` collects each enabled feature name.
        let mut features: Vec<String> = Vec::new();
        if !feature_text.is_empty() {
            for feature in feature_text.split(',') {
                // `trim` removes spaces in a comma-separated feature list.
                let trimmed_feature: &str = feature.trim();
                if !trimmed_feature.is_empty() {
                    features.push(String::from(trimmed_feature));
                }
            }
        }
        packages.push(TreePackage {
            name: String::from(parts.name),
            version: String::from(parts.version),
            features,
            local_manifest,
        });
    }
    if packages.is_empty() {
        return None;
    }
    return Some(packages);
}

/// What:
///     `TreePackageSpec` holds the package name,
///     `v`-stripped version and optional source read from a cargo tree package field.
/// Why:
///     A proc-macro marker can sit before the source,
///     and paths may contain spaces,
///     parentheses,
///     braces and tabs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TreePackageSpec = { name: string; version: string; source: string | undefined };
/// ```
struct TreePackageSpec<'a> {
    /// Package name before the version token.
    name: &'a str,
    /// Version text after its leading `v`.
    version: &'a str,
    /// Optional source text inside the trailing parentheses.
    source: Option<&'a str>,
}

/// What:
///     `parse_tree_package_spec` reads the package name,
///     version and optional source from a cargo tree package field.
/// Why:
///     Reading tokens from the left keeps path spaces and tabs intact,
///     and skipping the `(proc-macro)` marker finds a proc-macro package's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTreePackageSpec(spec: string): TreePackageSpec | undefined {
///   const nameEnd = spec.search(/\s/);
///   const name = spec.slice(0, nameEnd);
///   const rest = spec.slice(nameEnd).trimStart();
///   const versionEnd = rest.search(/\s/) < 0 ? rest.length : rest.search(/\s/);
///   const version = rest.slice(0, versionEnd).replace(/^v/, '');
///   let sourceText = rest.slice(versionEnd).trimStart();
///   if (sourceText.startsWith('(proc-macro)')) sourceText = sourceText.slice(13).trimStart();
///   const source = sourceText.length === 0 ? undefined : sourceText.slice(1, -1);
///   return { name, version, source };
/// }
/// ```
fn parse_tree_package_spec(package_spec: &str) -> Option<TreePackageSpec<'_>> {
    // `name_end` is the first whitespace after the package name.
    let name_end: usize = package_spec.find(char::is_whitespace)?;
    // `name` is the package name.
    let name: &str = &package_spec[..name_end];
    // `after_name` is the remaining text after leading spaces.
    let after_name: &str = package_spec[name_end..].trim_start();
    // `version_end` finds the end of the `v`-prefixed version token.
    let version_end: usize = after_name
        .find(char::is_whitespace)
        .unwrap_or(after_name.len());
    // `version_token` is the version token with its leading `v`.
    let version_token: &str = &after_name[..version_end];
    // `version` is the version without its leading `v`.
    let version: &str = version_token.strip_prefix('v')?;
    // `remainder` is the optional proc-macro marker and source text.
    let mut remainder: &str = after_name[version_end..].trim_start();
    // `strip_prefix` removes the proc-macro marker cargo tree prints before a local path.
    if let Some(after_marker) = remainder.strip_prefix("(proc-macro)") {
        remainder = after_marker.trim_start();
    }
    // `source` is the text inside the trailing parentheses, when present.
    let source: Option<&str> = if remainder.is_empty() {
        None
    } else {
        let inner: &str = remainder.strip_prefix('(')?.strip_suffix(')')?;
        Some(inner)
    };
    // `Some(...)` wraps the parsed package fields.
    return Some(TreePackageSpec {
        name,
        version,
        source,
    });
}

/// What:
///     `local_manifest_from_source` returns a local path source's Cargo.toml file.
/// Why:
///     A path package source names its folder,
///     while registry and git sources are not local manifests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function localManifestFromSource(source: string | undefined): string | undefined {
///   return source && path.isAbsolute(source) && existsSync(join(source, 'Cargo.toml')) ? join(source, 'Cargo.toml') : undefined;
/// }
/// ```
fn local_manifest_from_source(source_text: Option<&str>) -> Option<PathBuf> {
    // `source` names the local folder only for an absolute path.
    let source: &str = source_text?;
    // `path` treats the source as a local filesystem path only when it is absolute.
    let path: &Path = Path::new(source);
    if !path.is_absolute() {
        return None;
    }
    // `manifest` is the candidate Cargo.toml inside that local package folder.
    let manifest: PathBuf = path.join("Cargo.toml");
    if !manifest.is_file() {
        return None;
    }
    // `Some(...)` wraps the existing local manifest path.
    return Some(manifest);
}

/// What:
///     `collect_manifest_paths` lists the called manifest,
///     its workspace manifest,
///     every local package manifest in the graph and each one's workspace root.
/// Why:
///     The cached decision is invalidated when any manifest that selected the graph or features changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectManifestPaths(target: CrateTarget, packages: TreePackage[]): string[] | undefined {
///   const paths = [target.manifestPath, workspaceManifestPath(target), ...packages.flatMap(p => p.localManifest ? [p.localManifest, workspaceRootManifestFor(p.localManifest)] : [])];
///   return [...new Set(paths)].sort();
/// }
/// ```
pub(crate) fn collect_manifest_paths(
    target: &CrateTarget,
    packages: &[TreePackage],
) -> Option<Vec<String>> {
    // `paths` collects every manifest path the cache key must hash.
    let mut paths: Vec<String> = Vec::new();
    // `to_str` refuses a non-UTF-8 called manifest path.
    paths.push(String::from(target.manifest_path.to_str()?));
    // `workspace_manifest_path` names the called workspace root manifest beside its lockfile.
    paths.push(workspace_manifest_path(target)?);
    for package in packages {
        // Only local packages have a manifest path from cargo tree.
        let local_manifest: &PathBuf = match &package.local_manifest {
            Some(manifest) => manifest,
            None => continue,
        };
        // `to_str` refuses a non-UTF-8 local manifest path so caching is skipped.
        paths.push(String::from(local_manifest.to_str()?));
        // `workspace_root_manifest_for` finds the workspace manifest that package inherits from.
        let root_manifest: PathBuf = match workspace_root_manifest_for(local_manifest) {
            Some(manifest) => manifest,
            None => local_manifest.clone(),
        };
        // `to_str` refuses a non-UTF-8 workspace manifest path so caching is skipped.
        paths.push(String::from(root_manifest.to_str()?));
    }
    paths.sort();
    paths.dedup();
    return Some(paths);
}

/// What:
///     `workspace_root_manifest_for` finds the workspace root Cargo.toml that governs a local package manifest.
/// Why:
///     A path dependency in another workspace can inherit dependencies or features from that workspace's root manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workspaceRootManifestFor(manifestPath: string): string {
///   return workspaceRootManifestWithin(manifestPath, undefined);
/// }
/// ```
fn workspace_root_manifest_for(manifest_path: &Path) -> Option<PathBuf> {
    return workspace_root_manifest_within(manifest_path, None);
}

/// What:
///     `workspace_root_manifest_within` finds the governing workspace root and stops at a chosen boundary.
/// Why:
///     Production walks to the filesystem root,
///     while controls under the build directory stop before the package workspace above them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workspaceRootManifestWithin(manifestPath: string, stopDirectory: string | undefined): string {
///   // Follow package.workspace, then walk ancestors until stopDirectory or a Cargo.toml with [workspace].
/// }
/// ```
fn workspace_root_manifest_within(
    manifest_path: &Path,
    stop_directory: Option<&Path>,
) -> Option<PathBuf> {
    // `manifest_text` lets Cargo's explicit package.workspace override take precedence.
    if let Ok(manifest_text) = std::fs::read_to_string(manifest_path)
        && let Ok(document) = toml::from_str::<toml::Value>(&manifest_text)
        && let Some(package) = document.get("package")
        && let Some(workspace_value) = package.get("workspace")
        && let Some(workspace) = workspace_value.as_str()
    {
        // `parent` resolves a relative package.workspace value.
        let parent: &Path = match manifest_path.parent() {
            Some(parent) => parent,
            None => return Some(manifest_path.to_path_buf()),
        };
        // `candidate` names either the workspace folder or its manifest path.
        let candidate: PathBuf = parent.join(workspace);
        // `root_manifest` appends Cargo.toml when the workspace value names a folder.
        let root_manifest: PathBuf = if candidate.is_dir() {
            candidate.join("Cargo.toml")
        } else {
            candidate
        };
        if root_manifest.is_file() {
            return Some(root_manifest);
        }
    }
    // `current` walks up from the package folder looking for the nearest Cargo.toml with a [workspace] table.
    let mut current: Option<&Path> = manifest_path.parent();
    while let Some(directory) = current {
        if Some(directory) == stop_directory {
            break;
        }
        // `candidate` is the ancestor Cargo.toml to inspect.
        let candidate: PathBuf = directory.join("Cargo.toml");
        if candidate.is_file()
            && let Ok(text) = std::fs::read_to_string(&candidate)
            && let Ok(document) = toml::from_str::<toml::Value>(&text)
            && document.get("workspace").is_some()
        {
            return Some(candidate);
        }
        current = directory.parent();
    }
    // A standalone package without a workspace table is its own workspace root.
    return Some(manifest_path.to_path_buf());
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "normal_dependency_tree_tests.rs"]
mod tests;
