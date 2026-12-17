//! What:
//!  Compile and apply configuration-relative file patterns.
//! Why:
//!  Each selected configuration keeps its own pattern base and ordered rule settings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prepareConfiguration(source).resolve(relativeFile) returns ignored, unconfigured, or effective rules.
//! ```

/// Import ordered merging and validated source blocks.
use crate::config_error::ConfigError;
/// Import the discovered configuration record that each candidate path is matched against.
use crate::config_lookup::ConfigurationSource;
/// Import the value merge that layers matching configuration blocks into one effective value.
use crate::config_merge::merge_values;
/// Import the block type whose path globs decide which files a configuration covers.
use crate::configuration::ConfigBlock;
/// Import the rule completion step that fills in defaults after merging.
use crate::resolved_rules::complete_rules;
/// Import the incumbent Rust glob compiler;
///  it matches native path bytes.
use globset::{
    GlobBuilder,
    GlobSet,
    GlobSetBuilder,
};
/// Import the JSONC value type that matched configuration is held in before merging.
use monochromatic_jsonc_edit::JsoncValue;
/// Import native paths and the configuration value model.
use std::path::{
    Path,
    PathBuf,
};
/// Import the shared ownership pointer that keeps the walk's configurations alive.
use std::sync::Arc;

/// What:
///  One compiled block and its validated settings.
/// Why:
///  Repeated files reuse pattern compilation instead of compiling each glob again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CompiledBlock = { files: GlobSet; ignores: GlobSet; block: ConfigBlock };
/// ```
struct CompiledBlock {
    /// Positive file selectors.
    files: GlobSet,
    /// Exclusions,
    ///  including directory descendants for trailing-slash patterns.
    ignores: GlobSet,
    /// Original ordered settings and global-ignore classification.
    block: ConfigBlock,
}

/// What:
///  A prepared configuration with explicit source and matching base.
/// Why:
///  Callers can report source paths and derive relative candidate names without rereading configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PreparedConfiguration { path: Path; base: Path; blocks: CompiledBlock[] }
/// ```
pub struct PreparedConfiguration {
    /// Source path used for diagnostics.
    pub path: PathBuf,
    /// Directory that candidate names are relative to.
    pub base: PathBuf,
    /// Compiled blocks retained in authored order.
    blocks: Vec<CompiledBlock>,
    /// Directory prefixes of global ignores that exclude a directory and everything under it,
    ///  so the walker never enters such a tree.
    pruned_directories: GlobSet,
}

/// What:
///  Distinguish global exclusion,
///  no matching block,
///  and configured files.
/// Why:
///  An empty effective rule set is not the same state as an unmatched file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileConfiguration = { kind: 'ignored' } | { kind: 'unconfigured' }
///   | { kind: 'configured'; rules: JsoncValue };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FileConfiguration {
    /// A global ignores-only block removes this candidate entirely.
    Ignored,
    /// No ordinary block selected this candidate.
    Unconfigured,
    /// At least one block selected the file;
    ///  absent rules remain absent.
    Configured {
        /// Final validated settings with per-rule option defaults.
        rules: JsoncValue,
    },
}

/// What:
///  The prefix of an ignore pattern that names a directory subtree,
///  or absence when the pattern names files only.
/// Why:
///  Only a subtree pattern keeps the walker out of a whole directory;
///  a file pattern must still let the walker visit the directory to find other files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directorySubtreePrefix(pattern: string): string | undefined {
///   if (pattern === '**') return '**';
///   if (pattern.endsWith('/**')) return pattern.slice(0, -3);
///   if (pattern.endsWith('/')) return pattern.slice(0, -1);
///   return undefined;
/// }
/// ```
fn directory_subtree_prefix(pattern: &str) -> Option<String> {
    if pattern == "**" {
        // What: `Some(String::from("**"))` wraps the owned glob text in the present variant.
        // Why: `**` excludes every path, directories included.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '**';
        // ```
        return Some(String::from("**"));
    }
    // What: `strip_suffix` removes a literal tail and answers `Option<&str>`.
    // Why: the two subtree spellings differ only by their trailing `/**` or `/`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let prefix = pattern.endsWith('/**') ? pattern.slice(0, -3)
    //   : pattern.endsWith('/') ? pattern.slice(0, -1) : undefined;
    // ```
    let stripped: Option<&str> = match pattern.strip_suffix("/**") {
        Some(prefix) => Some(prefix),
        None => pattern.strip_suffix('/'),
    };
    // What: `let Some(prefix) = stripped else` returns absence unless a suffix matched.
    // Why: a pattern naming files alone prunes no directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stripped === undefined) return undefined;
    // ```
    let Some(prefix) = stripped else {
        return None;
    };
    if prefix.is_empty() {
        return None;
    }
    // What: `String::from(prefix)` copies the borrowed prefix into an owned `String`.
    // Why: the caller keeps the prefix after the configuration source is dropped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return prefix;
    // ```
    return Some(String::from(prefix));
}

/// What:
///  Compile one OR-set of configuration patterns.
/// Why:
///  A single * does not cross directories,
///  and the pattern grammar is consistent across platforms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function compilePatterns(patterns: string[], directories: boolean): GlobSet;
/// ```
fn compile_patterns(
    patterns: &[String],
    directories: bool,
) -> Result<GlobSet, ConfigError> {
    let mut compiled = GlobSetBuilder::new();
    for pattern in patterns {
        // A trailing slash explicitly selects a directory's descendants.
        let expanded = if directories && pattern.ends_with('/') {
            format!("{pattern}**")
        } else {
            pattern.clone()
        };
        let mut builder = GlobBuilder::new(expanded.as_str());
        builder.literal_separator(true);
        builder.backslash_escape(true);
        let glob = match builder.build() {
            Ok(glob) => glob,
            Err(error) => {
                return Err(ConfigError::new(
                    format!("Invalid configuration pattern {pattern:?}: {error}").as_str(),
                ));
            }
        };
        compiled.add(glob);
    }
    match compiled.build() {
        Ok(pattern_set) => return Ok(pattern_set),
        Err(error) => {
            return Err(ConfigError::new(
                format!("Configuration pattern compilation failed: {error}").as_str(),
            ));
        }
    }
}

/// What:
///  Compile patterns once for the selected source.
/// Why:
///  This consumes validated blocks without making a second rule registry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareConfiguration(source: ConfigurationSource): PreparedConfiguration;
/// ```
pub fn prepare_configuration(
    source: ConfigurationSource
) -> Result<PreparedConfiguration, ConfigError> {
    let mut blocks = Vec::with_capacity(source.blocks.len());
    // What: `Vec::<String>::new()` builds an empty growable list of directory prefixes.
    // Why: every global ignores-only block contributes the patterns that prune a directory subtree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pruned: string[] = [];
    // ```
    let mut prefixes: Vec<String> = Vec::<String>::new();
    for block in &source.blocks {
        if !block.global_ignore {
            continue;
        }
        for pattern in &block.ignores {
            if let Some(prefix) = directory_subtree_prefix(pattern.as_str()) {
                prefixes.push(prefix);
            }
        }
    }
    // What: `compile_patterns(...)?` builds the matcher or returns the configuration error.
    // Why: an invalid pattern must fail configuration loading as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prunedDirectories = compilePatterns(prefixes, false);
    // ```
    let pruned_directories: GlobSet = compile_patterns(prefixes.as_slice(), false)?;
    for block in source.blocks {
        let files = compile_patterns(block.files.as_slice(), false)?;
        let ignores = compile_patterns(block.ignores.as_slice(), true)?;
        blocks.push(CompiledBlock {
            files,
            ignores,
            block,
        });
    }
    return Ok(PreparedConfiguration {
        path: source.path,
        base: source.base,
        blocks,
        pruned_directories,
    });
}

/// What:
///  Resolve one config-relative logical path,
///  including virtual-file suffixes.
/// Why:
///  The same operation selects rules for real files,
///  fenced Rust and rustdoc Markdown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(relativeFile: Path): FileConfiguration;
/// ```
impl PreparedConfiguration {
    /// What:
    ///  Whether this configuration excludes a directory and everything below it.
    /// Why:
    ///  The walker asks before descending,
    ///  so an ignored tree costs no walk at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// excludesDirectory(relativeDirectory: Path): boolean {
    ///   return this.prunedDirectories.some((prefix) => matchPrefixOrAncestor(prefix, relativeDirectory));
    /// }
    /// ```
    pub fn excludes_directory(
        &self,
        relative_directory: &Path,
    ) -> bool {
        // What: `let mut current: Option<&Path> = Some(relative_directory)` starts at the directory itself.
        // Why: a walk rooted inside an ignored tree still prunes its subdirectories.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let current: string | undefined = relativeDirectory;
        // ```
        let mut current: Option<&Path> = Some(relative_directory);
        // What: `while let Some(path) = current` walks the directory and each ancestor.
        // Why: a subtree pattern matches an ancestor of every directory below it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (current !== undefined) {
        //   if (current === '') return false;
        //   if (this.prunedDirectories.matches(current)) return true;
        //   current = parentDirectory(current);
        // }
        // ```
        while let Some(path) = current {
            if path.as_os_str().is_empty() {
                return false;
            }
            if self.pruned_directories.is_match(path) {
                return true;
            }
            current = path.parent();
        }
        return false;
    }

    /// Select matching blocks and finalize their full-group merge.
    pub fn resolve(
        &self,
        relative_file: &Path,
    ) -> Result<FileConfiguration, ConfigError> {
        // An absolute path would silently use the wrong pattern base.
        // Parent components remain valid for files explicitly selected outside cwd with --config.
        if relative_file.is_absolute() {
            return Err(ConfigError::new(
                "Configuration matching requires a candidate path relative to the configuration base.",
            ));
        }
        for compiled in &self.blocks {
            if compiled.block.global_ignore && compiled.ignores.is_match(relative_file) {
                return Ok(FileConfiguration::Ignored);
            }
        }
        let mut settings = Vec::new();
        for compiled in &self.blocks {
            if compiled.block.global_ignore {
                continue;
            }
            if compiled.files.is_match(relative_file) && !compiled.ignores.is_match(relative_file) {
                settings.push(&compiled.block.rules);
            }
        }
        if settings.is_empty() {
            return Ok(FileConfiguration::Unconfigured);
        }
        let rules = complete_rules(merge_values(settings.as_slice()))?;
        return Ok(FileConfiguration::Configured {
            rules,
        });
    }
}

/// What:
///  The configurations whose global ignores prune directories from a walk.
/// Why:
///  One walk may cover several walk roots,
///  each governed by its own nearest configuration,
///  and the walk asks this shared value per directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PrunedConfigurations {
///   constructor(readonly configurations: PreparedConfiguration[]) {}
///   excludesPath(path: Path): boolean { ... }
/// }
/// ```
pub struct PrunedConfigurations {
    /// Configurations that may prune a directory under their own base.
    configurations: Vec<Arc<PreparedConfiguration>>,
}

/// What:
///  Judge whether a configuration's walk excludes one directory.
/// Why:
///  The walker calls this before descending,
///  and the configuration nearest the directory is the one whose global ignores govern it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pruned.excludesPath(absoluteDirectory)
/// ```
impl PrunedConfigurations {
    /// What:
    ///  Keep the prepared configurations that contribute global directory ignores.
    /// Why:
    ///  A walk root with no configuration adds none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new PrunedConfigurations(configurations)
    /// ```
    pub fn new(configurations: Vec<Arc<PreparedConfiguration>>) -> PrunedConfigurations {
        // What: The struct literal stores the owned list without copying it again.
        // Why: the walker shares this value through an `Arc` for the whole walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new PrunedConfigurations(configurations);
        // ```
        return PrunedConfigurations {
            configurations,
        };
    }

    /// What:
    ///  Whether any configuration in the set prunes this directory.
    /// Why:
    ///  The deepest base holding an ancestor directory is the configuration that governs it,
    ///  and only that configuration's global ignores apply.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// excludesPath(absoluteDirectory: Path): boolean {
    ///   const governing = this.configurations
    ///     .filter((c) => isStrictlyInside(c.base, absoluteDirectory))
    ///     .sort((a, b) => b.base.length - a.base.length)[0];
    ///   return governing !== undefined &&
    ///     governing.excludesDirectory(relativeFrom(governing.base, absoluteDirectory));
    /// }
    /// ```
    pub fn excludes_path(
        &self,
        absolute_directory: &Path,
    ) -> bool {
        // What: `Option::<&Arc<PreparedConfiguration>>::None` starts with no governing configuration.
        // Why: the deepest configuration base that holds this directory decides it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let governing: PreparedConfiguration | undefined = undefined;
        // ```
        let mut governing: Option<&Arc<PreparedConfiguration>> = None;
        for configuration in &self.configurations {
            // What: `strip_prefix` answers the path below the base or `Err` when the directory is elsewhere.
            // Why: a configuration only governs directories under its own base.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const relative = absoluteDirectory.startsWith(configuration.base)
            //   ? absoluteDirectory.slice(configuration.base.length) : undefined;
            // ```
            let relative: &Path = match absolute_directory.strip_prefix(&configuration.base) {
                Ok(value) => value,
                Err(_) => continue,
            };
            if relative.as_os_str().is_empty() {
                continue;
            }
            // What: A longer base string names a deeper directory, which wins under nearest-file lookup.
            // Why: the configuration nearest the walked directory is the one that governs it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (governing === undefined || configuration.base.length > governing.base.length) {
            //   governing = configuration;
            // }
            // ```
            let deeper: bool = match governing {
                Some(current) => {
                    configuration.base.as_os_str().len() > current.base.as_os_str().len()
                }
                None => true,
            };
            if deeper {
                governing = Some(configuration);
            }
        }
        // What: `let Some(configuration) = governing else` answers false when no base holds the directory.
        // Why: a directory another configuration owns is not pruned by these configurations.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (governing === undefined) return false;
        // ```
        let Some(configuration) = governing else {
            return false;
        };
        // What: `strip_prefix` again yields the relative directory for the governing configuration.
        // Why: its global ignore patterns are relative to its base.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const relative = absoluteDirectory.slice(configuration.base.length);
        // ```
        let relative: &Path = match absolute_directory.strip_prefix(&configuration.base) {
            Ok(value) => value,
            Err(_) => return false,
        };
        return configuration.excludes_directory(relative);
    }
}

/// Keep matching regressions in the verification build.
#[cfg(test)]
#[path = "config_match_tests.rs"]
mod tests;
