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
///     const [spec, features = ''] = line.split('\t');
///     const [name, versionToken] = spec.trim().split(/\s+/);
///     return { name, version: versionToken.slice(1), features: features.split(',').filter(Boolean), localManifest: localManifestFromSpec(spec) };
///   });
/// }
/// ```
pub(crate) fn parse_tree_packages(stdout: &str) -> Option<Vec<TreePackage>> {
    // `packages` collects each parsed tree line in output order.
    let mut packages: Vec<TreePackage> = Vec::new();
    for line in stdout.lines() {
        // `trim_end` drops the line ending and a trailing empty-feature tab.
        let trimmed: &str = line.trim_end();
        if trimmed.is_empty() {
            continue;
        }
        // `splitn` splits the package field from the feature field at the first tab.
        let mut fields = trimmed.splitn(2, '\t');
        // `package_spec` is the package name, version and optional source text.
        let package_spec: &str = match fields.next() {
            Some(spec) => spec.trim(),
            None => continue,
        };
        // `feature_text` is the comma-separated enabled feature list.
        let feature_text: &str = fields.next().unwrap_or("").trim();
        // `words` reads package name and `v` version from the package field.
        let mut words = package_spec.split_whitespace();
        // `name` is the package name.
        let name: &str = match words.next() {
            Some(name) => name,
            None => continue,
        };
        // `version_token` is the `v`-prefixed version token.
        let version_token: &str = words.next()?;
        // `version` is the version without its leading `v`.
        let version: &str = version_token.strip_prefix('v')?;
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
            name: String::from(name),
            version: String::from(version),
            features,
            local_manifest: local_manifest_from_spec(package_spec),
        });
    }
    if packages.is_empty() {
        return None;
    }
    return Some(packages);
}

/// What:
///     `local_manifest_from_spec` returns a local path package's Cargo.toml from a cargo tree package field.
/// Why:
///     Local package manifests and their workspace roots belong in the cache key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function localManifestFromSpec(spec: string): string | undefined {
///   const open = spec.indexOf(' (');
///   if (open < 0) return undefined;
///   const source = spec.slice(open + 2, spec.endsWith(')') ? -1 : undefined);
///   return path.isAbsolute(source) && existsSync(join(source, 'Cargo.toml')) ? join(source, 'Cargo.toml') : undefined;
/// }
/// ```
fn local_manifest_from_spec(package_spec: &str) -> Option<PathBuf> {
    // `open` finds the source parentheses after the package name and version.
    let open: usize = package_spec.find(" (")?;
    // `rest` is the source text plus its closing parenthesis.
    let rest: &str = &package_spec[open + 2..];
    // `source` is the source text without its closing parenthesis.
    let source: &str = rest.strip_suffix(')')?;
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
///   // Follow package.workspace or walk ancestors until a Cargo.toml with [workspace].
/// }
/// ```
fn workspace_root_manifest_for(manifest_path: &Path) -> Option<PathBuf> {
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
