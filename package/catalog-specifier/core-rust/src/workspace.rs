//! What:
//! The workspace catalog a manifest's `catalog:` and `catalog:<name>` references point into:
//! the entries of the `catalog` and `catalogs` blocks of `pnpm-workspace.yaml`,
//! the package names its `overrides` block names,
//! and the package directories its `packages` patterns select.
//! Why:
//! A reference whose package has no entry fails at `pnpm pack`,
//! and pnpm only applies the workspace catalog to workspace packages,
//! so the rule must read the same file and the same `packages` patterns pnpm reads.
//! The crate still reads no files:
//! a caller hands in the bytes of `pnpm-workspace.yaml` from the snapshot it judges.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WorkspaceCatalog = { defaultEntries: Set<string>; namedEntries: Map<string, Set<string>>; overrideNames: Set<string>; packagePatterns: string[] };
//! const catalog = WorkspaceCatalog.fromYaml(bytes);
//! catalog.hasEntry('default', 'zod'); catalog.hasOverrideFor('fast-xml-parser'); catalog.isMember('package/a/b/package.json');
//! ```

/// Imports the glob compiler and matcher for the `packages` patterns.
/// `GlobBuilder` builds a pattern;
/// `GlobMatcher` tests a directory path against it.
/// Why:
/// pnpm selects workspace packages with glob patterns such as `package/*/*`,
/// and its grammar is the one `globset` already implements for this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GlobBuilder, type GlobMatcher } from 'globset';
/// ```
use globset::{
    GlobBuilder,
    GlobMatcher,
};

/// Imports the YAML tree and loader.
/// `YamlLoader::load_from_str` parses the workspace file into `Yaml` values.
/// Why:
/// `pnpm-workspace.yaml` is real YAML with comments and quoted keys,
/// so the check reads it with the parser the repository already uses for YAML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Yaml, YamlLoader } from 'yaml-rust2';
/// ```
use yaml_rust2::{
    Yaml,
    YamlLoader,
    yaml::Hash,
};

/// Imports `HashSet` for the entry and override names.
/// `HashSet<String>` answers membership in constant time.
/// Why:
/// Each manifest reference looks up one package name in one catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import needed: `Set` is global in TS.
/// ```
use std::collections::HashSet;

/// The catalog name a bare `catalog:` reference selects and pnpm's error names.
pub const DEFAULT_CATALOG_NAME: &str = "default";

/// What:
/// One compiled `packages` pattern and whether it excludes the directories it matches.
/// Why:
/// pnpm applies patterns in order and a leading `!` removes a directory from the workspace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackagePattern = { exclude: boolean; matcher: GlobMatcher };
/// ```
#[derive(Debug)]
struct PackagePattern {
    /// Whether a leading `!` marks this pattern as an exclusion.
    exclude: bool,
    /// The compiled glob matched against a package directory.
    matcher: GlobMatcher,
    /// The compiled globs of every prefix before a `**`,
    /// or of the whole pattern when it has no `**`.
    prefix_matchers: Vec<GlobMatcher>,
    /// Whether a `**` makes this pattern reach every depth below its fixed prefix.
    opens_below: bool,
}

/// What:
/// What the `packages` patterns say about one directory of a source tree.
/// Why:
/// A walk that lists candidate package folders opens only directories a pattern can reach.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectoryReach = { couldHoldMember: boolean; belowWildcard: boolean };
/// ```
#[derive(Debug)]
pub struct DirectoryReach {
    /// Whether a positive pattern can match this directory or one below it.
    pub could_hold_member: bool,
    /// Whether a positive pattern with `**` reaches below this directory.
    pub below_wildcard: bool,
}

/// What:
/// The workspace facts a manifest check reads from `pnpm-workspace.yaml`:
/// the entry names of the default and named catalogs,
/// the package names `overrides` names,
/// and the compiled `packages` patterns.
/// Why:
/// A catalog reference can be judged against its own catalog's entries,
/// and an override of the same name can be named as what is not an entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkspaceCatalog { #defaultEntries; #namedEntries; #overrideNames; #packagePatterns }
/// ```
#[derive(Debug)]
pub struct WorkspaceCatalog {
    /// Package names in the default `catalog:` block.
    default_entries: HashSet<String>,
    /// Each named catalog and its package names,
    /// in document order.
    named_entries: Vec<(String, HashSet<String>)>,
    /// Package names that keys or targets of `overrides` name.
    override_names: HashSet<String>,
    /// The `packages` patterns in document order.
    package_patterns: Vec<PackagePattern>,
}

/// What:
/// `fn member<'a>(map: &'a Hash, name: &str) -> Option<&'a Yaml>` looks up one top-level key.
/// `Hash` is yaml-rust2's ordered map from `Yaml` keys to `Yaml` values.
/// Why:
/// The top-level keys are plain strings,
/// and looking them up by a `Yaml::String` avoids a map allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const member = (map: Map<Yaml, Yaml>, name: string): Yaml | undefined => map.get(name);
/// ```
fn member<'map>(
    map: &'map Hash,
    name: &str,
) -> Option<&'map Yaml> {
    for (key, value) in map {
        if key.as_str() == Some(name) {
            return Some(value);
        }
    }
    return None;
}

/// What:
/// `fn mapping_names(value: Option<&Yaml>, label: &str) -> Result<HashSet<String>, String>` reads
/// the keys of one catalog block.
/// Why:
/// A missing or null block is an empty catalog,
/// while a block that is not a mapping cannot be judged
/// and is refused by name instead of silently passing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mappingNames(value: unknown, label: string): Set<string> {
///   if (value === undefined || value === null) return new Set();
///   if (typeof value !== 'object' || Array.isArray(value)) throw new Error(`${label} is not a mapping`);
///   return new Set(Object.keys(value));
/// }
/// ```
fn mapping_names(
    value: Option<&Yaml>,
    label: &str,
) -> Result<HashSet<String>, String> {
    let Some(found) = value else {
        return Ok(HashSet::new());
    };
    match found {
        Yaml::Null => return Ok(HashSet::new()),
        Yaml::Hash(map) => {
            let mut names: HashSet<String> = HashSet::new();
            for (key, _) in map {
                let Some(name) = key.as_str() else {
                    return Err(format!("`{label}` holds a key that is not a package name"));
                };
                names.insert(name.to_string());
            }
            return Ok(names);
        }
        _ => {
            return Err(format!("`{label}` is not a mapping"));
        }
    }
}

/// What:
/// `fn strip_dependency_type(target: &str) -> &str` removes one dependency-type selector from an override target.
/// Why:
/// pnpm accepts `:prod`,
/// `:optional` and `:peer` at the end of a target selector,
/// and the package name is what remains before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stripDependencyType = (target: string): string => target.replace(/:(prod|optional|peer)$/, '');
/// ```
fn strip_dependency_type(target: &str) -> &str {
    // What: each `strip_suffix` removes one selector from the end.
    // Why:  a target with no dependency-type selector stays as written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return target.endsWith(':prod') ? target.slice(0, -5) : target;
    // ```
    let without_prod: &str = match target.strip_suffix(":prod") {
        Some(rest) => rest,
        None => target,
    };
    if without_prod != target {
        return without_prod;
    }
    let without_optional: &str = match target.strip_suffix(":optional") {
        Some(rest) => rest,
        None => target,
    };
    if without_optional != target {
        return without_optional;
    }
    let without_peer: &str = match target.strip_suffix(":peer") {
        Some(rest) => rest,
        None => target,
    };
    return without_peer;
}

/// What:
/// `fn override_target_name(key: &str) -> &str` reads the package name an override key targets.
/// Why:
/// pnpm override keys may name a parent (`parent>child`),
/// a version range (`foo@^1`),
/// a dependency type (`foo:peer`) or a convergence selector (`foo@`),
/// and the finding must name the package only when an override of that name exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function overrideTargetName(key: string): string {
///   const target = key.trim().split(/>/).at(-1)!.trim().replace(/:(prod|optional|peer)$/, '');
///   const at = target.startsWith('@') ? target.indexOf('@', 1) : target.indexOf('@');
///   return (at === -1 ? target : target.slice(0, at)).trim();
/// }
/// ```
fn override_target_name(key: &str) -> &str {
    let trimmed: &str = key.trim();
    // What: `char_indices` walks the key by byte position and character; `chars().next_back()` reads the
    //       character before a `>`.
    // Why:  A `>` separates parent and target only when the character before it is not a space, `|` or `@`;
    //       this keeps a range such as `foo@>1` and a scoped name intact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let separator = -1;
    // for (let i = 0; i < trimmed.length; i += 1) if (trimmed[i] === '>' && ![' ', '|', '@'].includes(trimmed[i - 1])) { separator = i; break; }
    // ```
    let mut separator: Option<usize> = None;
    for (index, character) in trimmed.char_indices() {
        if character != '>' {
            continue;
        }
        let before: Option<char> = trimmed[..index].chars().next_back();
        let is_separator: bool = match before {
            Some(previous) => previous != ' ' && previous != '|' && previous != '@',
            None => false,
        };
        if is_separator {
            separator = Some(index);
            break;
        }
    }
    // What: `.trim()` removes the whitespace around the target selector.
    // Why:  pnpm trims the parent and target selectors separately.
    let target: &str = match separator {
        Some(index) => trimmed[index + 1..].trim(),
        None => trimmed,
    };
    // What: `strip_dependency_type` removes one dependency-type selector pnpm accepts at the end of a target.
    // Why:  `foo:peer` overrides `foo`'s peer dependency and targets package `foo`.
    let without_type: &str = strip_dependency_type(target);
    // What: `search_start` skips a leading `@` of a scoped name so the next `@` starts the version range.
    // Why:  `@scope/foo@^1` targets `@scope/foo`, while `foo@^1` targets `foo`.
    let search_start: usize = if without_type.starts_with('@') { 1 } else { 0 };
    let mut specifier_start: Option<usize> = None;
    if let Some(found) = without_type[search_start..].find('@') {
        specifier_start = Some(search_start + found);
    }
    let name: &str = match specifier_start {
        Some(index) => without_type[..index].trim(),
        None => without_type,
    };
    return name;
}

/// What:
/// `fn normalized_pattern(pattern: &str) -> String` removes empty and `.` segments from a `packages` pattern.
/// Why:
/// pnpm treats `./packages/*` and `packages//*` as `packages/*`,
/// and globset needs the same directory spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const normalizedPattern = (pattern: string): string =>
///   pattern.split('/').filter((segment) => segment !== '' && segment !== '.').join('/');
/// ```
fn normalized_pattern(pattern: &str) -> String {
    let mut segments: Vec<&str> = Vec::new();
    for segment in pattern.split('/') {
        if segment.is_empty() || segment == "." {
            continue;
        }
        segments.push(segment);
    }
    return segments.join("/");
}

/// What:
/// `fn compile_packages(patterns: &[String]) -> Result<Vec<PackagePattern>, String>` compiles the
/// `packages` patterns in document order.
/// Why:
/// A pattern that globset refuses is a workspace file this check cannot judge,
/// and compiling once lets every manifest test it cheaply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilePackages(patterns: string[]): PackagePattern[] {
///   return patterns.map((raw) => { const exclude = raw.startsWith('!'); const body = exclude ? raw.slice(1) : raw; return { exclude, matcher: new Glob(normalizedPattern(body), { literalSeparator: true }).compile(); }; });
/// }
/// ```
fn compile_packages(patterns: &[String]) -> Result<Vec<PackagePattern>, String> {
    let mut compiled: Vec<PackagePattern> = Vec::new();
    for raw in patterns {
        // What: `strip_prefix('!')` returns the pattern without one leading exclusion mark, or `None`.
        // Why:  pnpm uses a leading `!` to exclude directories from the workspace.
        let (exclude, body): (bool, &str) = match raw.strip_prefix('!') {
            Some(rest) => (true, rest),
            None => (false, raw.as_str()),
        };
        let normalized: String = normalized_pattern(body);
        // What: `GlobBuilder::new(..).literal_separator(true).build()` turns `*` into a non-separator wildcard
        //       and `**` into a wildcard across directory separators.
        // Why:  pnpm's `*` matches one path segment, which globset only does with `literal_separator`.
        let built = GlobBuilder::new(normalized.as_str())
            .literal_separator(true)
            .backslash_escape(false)
            .build();
        let glob = match built {
            Ok(glob) => glob,
            Err(error) => {
                return Err(format!(
                    "`packages` pattern {raw:?} is not a valid glob: {error}"
                ));
            }
        };
        // What: the pattern's segments up to the first `**`.
        // Why:  a directory whose parts do not match this beginning cannot be opened by the pattern.
        let segments: Vec<&str> = normalized
            .split('/')
            .filter(|segment| return !segment.is_empty())
            .collect();
        let first_wildcard: usize = segments
            .iter()
            .position(|segment| return *segment == "**")
            .unwrap_or(segments.len());
        let opens_below: bool = first_wildcard < segments.len();
        let mut prefix_matchers: Vec<GlobMatcher> = Vec::new();
        for length in 1..=first_wildcard {
            let prefix: String = segments[..length].join("/");
            let prefix_glob = GlobBuilder::new(prefix.as_str())
                .literal_separator(true)
                .backslash_escape(false)
                .build();
            let built_prefix = match prefix_glob {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "`packages` pattern {raw:?} is not a valid glob: {error}"
                    ));
                }
            };
            prefix_matchers.push(built_prefix.compile_matcher());
        }
        compiled.push(PackagePattern {
            exclude,
            matcher: glob.compile_matcher(),
            prefix_matchers,
            opens_below,
        });
    }
    return Ok(compiled);
}

/// What:
/// `impl WorkspaceCatalog { ... }` attaches parsing and the three lookups the manifest check asks.
/// Why:
/// The rule crate owns the reading of pnpm-workspace.yaml so every caller judges the same fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkspaceCatalog { static fromYaml(bytes: Uint8Array): WorkspaceCatalog; hasEntry(catalog, package): boolean; hasOverrideFor(package): boolean; isMember(path): boolean }
/// ```
impl WorkspaceCatalog {
    /// What:
    /// Parse the bytes of one `pnpm-workspace.yaml`.
    /// `Err` is one clause naming what could not be read,
    /// without the file name.
    /// Why:
    /// A workspace file this crate cannot read must fail the check instead of letting references go unjudged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromYaml(bytes: Uint8Array): WorkspaceCatalog { const doc = parseYaml(new TextDecoder().decode(bytes)); /* read catalog, catalogs, overrides, packages */ }
    /// ```
    pub fn from_yaml(bytes: &[u8]) -> Result<WorkspaceCatalog, String> {
        let text: &str = match std::str::from_utf8(bytes) {
            Ok(decoded) => decoded,
            Err(error) => {
                return Err(format!("is not valid UTF-8: {error}"));
            }
        };
        // What: `YamlLoader::load_from_str(text)` returns the documents of one YAML text.
        // Why:  A syntax error refuses the whole workspace file rather than reading a partial catalog.
        let documents: Vec<Yaml> = match YamlLoader::load_from_str(text) {
            Ok(loaded) => loaded,
            Err(error) => {
                return Err(format!("is not valid YAML: {error}"));
            }
        };
        // What: `.first()` lends the first document; `?` is not used because an empty file has no document.
        // Why:  pnpm reads the first document, and an empty workspace file declares no catalog and no packages.
        let Some(document) = documents.first() else {
            return Ok(WorkspaceCatalog {
                default_entries: HashSet::new(),
                named_entries: Vec::new(),
                override_names: HashSet::new(),
                package_patterns: Vec::new(),
            });
        };
        if document.is_null() || document.is_badvalue() {
            return Ok(WorkspaceCatalog {
                default_entries: HashSet::new(),
                named_entries: Vec::new(),
                override_names: HashSet::new(),
                package_patterns: Vec::new(),
            });
        }
        // What: `document.as_hash()` returns `Some(map)` only when the root is a YAML mapping.
        // Why:  A root that is a list or a scalar cannot hold the catalog blocks.
        let Some(root) = document.as_hash() else {
            return Err(String::from("the document root is not a mapping"));
        };
        let default_entries: HashSet<String> = mapping_names(member(root, "catalog"), "catalog")?;
        let mut named_entries: Vec<(String, HashSet<String>)> = Vec::new();
        if let Some(catalogs) = member(root, "catalogs") {
            match catalogs {
                Yaml::Null => {}
                Yaml::Hash(map) => {
                    for (key, block) in map {
                        let Some(name) = key.as_str() else {
                            return Err(String::from(
                                "`catalogs` holds a key that is not a catalog name",
                            ));
                        };
                        let entries: HashSet<String> =
                            mapping_names(Some(block), format!("catalogs.{name}").as_str())?;
                        named_entries.push((name.to_string(), entries));
                    }
                }
                _ => {
                    return Err(String::from("`catalogs` is not a mapping"));
                }
            }
        }
        let mut override_names: HashSet<String> = HashSet::new();
        if let Some(overrides) = member(root, "overrides") {
            match overrides {
                Yaml::Null => {}
                Yaml::Hash(map) => {
                    for (key, _) in map {
                        let Some(name) = key.as_str() else {
                            continue;
                        };
                        override_names.insert(override_target_name(name).to_string());
                    }
                }
                _ => {
                    return Err(String::from("`overrides` is not a mapping"));
                }
            }
        }
        let mut patterns: Vec<String> = Vec::new();
        if let Some(packages) = member(root, "packages") {
            match packages {
                Yaml::Null => {}
                Yaml::Array(items) => {
                    for item in items {
                        let Some(pattern) = item.as_str() else {
                            return Err(String::from(
                                "`packages` holds a pattern that is not a string",
                            ));
                        };
                        patterns.push(pattern.to_string());
                    }
                }
                _ => {
                    return Err(String::from("`packages` is not a list of patterns"));
                }
            }
        }
        let package_patterns: Vec<PackagePattern> = compile_packages(patterns.as_slice())?;
        return Ok(WorkspaceCatalog {
            default_entries,
            named_entries,
            override_names,
            package_patterns,
        });
    }

    /// What:
    /// Whether `catalog` (the default catalog or a named one) has an entry for `package`.
    /// Why:
    /// A `catalog:` or `catalog:<name>` reference is only valid when its own catalog lists the package.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasEntry(catalog: string, pkg: string): boolean { return catalog === 'default' ? this.#defaultEntries.has(pkg) : this.#namedEntries.get(catalog)?.has(pkg) ?? false; }
    /// ```
    pub fn has_entry(
        &self,
        catalog: &str,
        package: &str,
    ) -> bool {
        if catalog == DEFAULT_CATALOG_NAME {
            return self.default_entries.contains(package);
        }
        for (name, entries) in &self.named_entries {
            if name == catalog {
                return entries.contains(package);
            }
        }
        return false;
    }

    /// What:
    /// Whether the `overrides` block names `package` as a key or a target.
    /// Why:
    /// An override is not a catalog entry,
    /// and the finding says so when one of that name exists.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasOverrideFor(pkg: string): boolean { return this.#overrideNames.has(pkg); }
    /// ```
    pub fn has_override_for(
        &self,
        package: &str,
    ) -> bool {
        return self.override_names.contains(package);
    }

    /// What:
    /// Whether a directory of a source tree could hold or lead to a workspace package,
    /// and whether a `**` pattern reaches below it.
    /// Why:
    /// A walk of the source opens only directories whose parts match the beginning of a positive pattern;
    /// negated patterns open nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// directoryReach(directory: string): DirectoryReach {
    ///   let couldHoldMember = false; let belowWildcard = false;
    ///   const parts = directory.split('/').filter(Boolean);
    ///   for (const p of this.#patterns) {
    ///     if (p.exclude) continue;
    ///     const take = Math.min(parts.length, p.prefixMatchers.length);
    ///     if (take > 0 && !p.prefixMatchers[take - 1].isMatch(parts.slice(0, take).join('/'))) continue;
    ///     if (p.prefixMatchers.length === 0 && !p.opensBelow) continue;
    ///     if (parts.length <= p.prefixMatchers.length || p.opensBelow) couldHoldMember = true;
    ///     if (p.opensBelow && parts.length >= p.prefixMatchers.length) belowWildcard = true;
    ///   }
    ///   return { couldHoldMember, belowWildcard };
    /// }
    /// ```
    pub fn directory_reach(
        &self,
        directory: &str,
    ) -> DirectoryReach {
        // What: the directory's parts, without empty pieces.
        // Why:  a pattern matches one part at a time.
        let parts: Vec<&str> = directory
            .split('/')
            .filter(|part| return !part.is_empty())
            .collect();
        let mut reach: DirectoryReach = DirectoryReach {
            could_hold_member: false,
            below_wildcard: false,
        };
        for pattern in &self.package_patterns {
            if pattern.exclude {
                continue;
            }
            let fixed: usize = pattern.prefix_matchers.len();
            let take: usize = std::cmp::min(parts.len(), fixed);
            if take > 0 {
                let joined: String = parts[..take].join("/");
                if !pattern.prefix_matchers[take - 1].is_match(joined.as_str()) {
                    continue;
                }
            } else if fixed > 0 && !pattern.opens_below {
                continue;
            }
            if parts.len() <= fixed || pattern.opens_below {
                reach.could_hold_member = true;
            }
            if pattern.opens_below && parts.len() >= fixed {
                reach.below_wildcard = true;
            }
        }
        return reach;
    }

    /// What:
    /// Whether a manifest path names the workspace root or a package directory the `packages` patterns select.
    /// Why:
    /// pnpm resolves the workspace catalog only for workspace packages,
    /// so a manifest outside the workspace pattern,
    /// such as one under `package-paused/`,
    /// is not judged for an entry.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isMember(path: string): boolean { if (path === 'package.json') return true; const dir = path.replace(/\/package\.json$/, ''); let member = false; for (const p of this.#patterns) if (p.matcher.isMatch(dir)) member = !p.exclude; return member; }
    /// ```
    pub fn is_member(
        &self,
        manifest_path: &str,
    ) -> bool {
        // What: the workspace root manifest is always a workspace package, whatever the patterns say.
        // Why:  pnpm documents that the root package is always included.
        if manifest_path == "package.json" {
            return true;
        }
        // What: `strip_suffix("/package.json")` yields the package directory, or `None` for another file name.
        // Why:  the patterns select package directories, not manifest files.
        let Some(directory) = manifest_path.strip_suffix("/package.json") else {
            return false;
        };
        let mut member: bool = false;
        for pattern in &self.package_patterns {
            if pattern.matcher.is_match(directory) {
                member = !pattern.exclude;
            }
        }
        return member;
    }
}

/// Workspace parsing and matching controls stay out of the release build.
#[cfg(test)]
#[path = "workspace_tests.rs"]
mod tests;
