//! What:
//!  Decide,
//!  before any rule runs,
//!  what each input file is and which configuration governs it.
//! Why:
//!  Configuration and setup errors must stop the run with status 2 before a single file is
//! read for linting or rewritten,
//!  and worker threads then need only immutable plans.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // planFile(store, path) -> { absolute, display, relative, language, config, root } | skipped
//! ```

/// Import configuration loading,
///  matching and typed rule selection.
use crate::{
    config_error::ConfigError,
    config_lookup::{
        ConfigurationSource,
        NearestAnswer,
        NearestSource,
        discover_configuration,
        load_configuration_at,
        nearest_above,
    },
    config_match::{
        FileConfiguration,
        PreparedConfiguration,
        PrunedConfigurations,
        prepare_configuration,
    },
    directive_options::DirectiveOptions,
    edits::FixScope,
    markdown_rule_settings::{
        MarkdownRuleSettings,
        markdown_rule_settings,
    },
    run_paths::{
        Language,
        absolute_normal,
        display_name,
        language_of,
        relative_from,
    },
    rust_rule_settings::{
        RustRuleSettings,
        rust_rule_settings,
    },
};
/// Import an ordered map and shared immutable ownership for configurations used by many files.
use std::{
    collections::BTreeMap,
    path::{
        Path,
        PathBuf,
    },
    sync::Arc,
};

/// What:
///  The rules selected for a host file itself,
///  already typed for its language.
/// Why:
///  A host with no matching block still has its embedded virtual files checked,
///  so "no root rules" is a normal plan,
///  not a skipped file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RootRules = { kind: 'none' } | { kind: 'rust'; settings } | { kind: 'markdown'; settings };
/// ```
#[derive(Clone, Debug)]
pub enum RootRules {
    /// No configuration block selects the host file.
    None,
    /// Rules for a `.rs` host.
    Rust {
        /// Typed selection of the Rust rules.
        settings: RustRuleSettings,
    },
    /// Rules for a `.md` or `.mdx` host.
    Markdown {
        /// Typed selection of the Markdown rules.
        settings: MarkdownRuleSettings,
    },
}

/// What:
///  Everything a worker needs to lint one file,
///  with no further setup that can fail.
/// Why:
///  Plans are immutable and shareable across threads;
///  only file contents remain to be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilePlan = { absolute: Path; display: string; relative: Path; language: Language; config: PreparedConfiguration; root: RootRules };
/// ```
#[derive(Clone)]
pub struct FilePlan {
    /// Absolute,
    ///  lexically normal location used for reads,
    ///  writes and repository discovery.
    pub absolute: PathBuf,
    /// Name reported in findings,
    ///  relative to the working directory when inside it.
    pub display: String,
    /// Logical path relative to the configuration's base,
    ///  used to match virtual files.
    pub relative: PathBuf,
    /// Language chosen by the file extension.
    pub language: Language,
    /// The single configuration governing this file and its virtual files.
    pub config: Arc<PreparedConfiguration>,
    /// Rules for the host file itself.
    pub root: RootRules,
    /// Whether and how loudly unused suppression directives are reported;
    ///  the same for every file of a run.
    pub directives: DirectiveOptions,
    /// Which classes of fix this run may apply;
    ///  the same for every file of a run.
    pub fix_scope: FixScope,
}

/// What:
///  Whether this plan needs the Cargo-backed semantic engine.
/// Why:
///  Semantic sessions are owned by one thread;
///  such plans are processed there,
///  after the workers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plan.needsSemanticEngine()
/// ```
impl FilePlan {
    /// True only for a Rust host whose own rules select `rust/require-explicit-types`.
    pub fn needs_semantic_engine(&self) -> bool {
        if let RootRules::Rust {
            settings,
        } = &self.root
        {
            return settings.explicit_types.is_some();
        }
        return false;
    }
}

/// What:
///  The outcome of planning one input path.
/// Why:
///  A skipped file is distinguished by reason,
///  so the run can tell "nothing configured anywhere" (a setup error) from "this file is deliberately ignored".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Planned = { kind: 'lint'; plan } | { kind: 'ignored' } | { kind: 'no-configuration' } | { kind: 'unsupported' };
/// ```
pub enum Planned {
    /// The file is linted under this plan.
    Lint {
        /// The complete plan;
        ///  `Box` keeps this enum small next to its field-less variants.
        plan: Box<FilePlan>,
    },
    /// An ignores-only block removes the file from linting entirely.
    Ignored,
    /// No configuration file exists in the file's directory or any ancestor.
    NoConfiguration,
    /// The extension is not `.rs`,
    ///  `.md` or `.mdx`.
    Unsupported,
}

/// What:
///  Per-run configuration loading with one parse per configuration file.
/// Why:
///  Thousands of files share a few configurations;
///  lookup is memoized by directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ConfigStore { private byDirectory = new Map<Path, PreparedConfiguration | undefined>(); }
/// ```
pub struct ConfigStore {
    /// Working directory:
    ///  the base for `--config` patterns and for display names.
    cwd: PathBuf,
    /// The `--config` file,
    ///  used for every input when present.
    explicit: Option<Arc<PreparedConfiguration>>,
    /// Nearest configuration for each directory already looked up;
    ///  `None` records "none found".
    by_directory: BTreeMap<PathBuf, Option<Arc<PreparedConfiguration>>>,
    /// Unused-directive settings copied into every plan.
    directives: DirectiveOptions,
    /// Classes of fix copied into every plan.
    fix_scope: FixScope,
}

/// What:
///  What one directory contributes to the executable's nearest-file lookup:
///  its remembered answer,
///  or the one a native read produces.
/// Why:
///  The ancestor walk is owned by `nearest_above`;
///  the store contributes only the per-directory answer,
/// so its memo and the walk cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CachedNearest { constructor(byDirectory: Map<Path, PreparedConfiguration | undefined>) {} }
/// ```
struct CachedNearest<'store> {
    /// Answers already known,
    ///  keyed by the directory they govern.
    by_directory: &'store BTreeMap<PathBuf, Option<Arc<PreparedConfiguration>>>,
}

/// What:
///  Answer one directory from the memo,
///  or read and prepare its configuration file.
/// Why:
///  Thousands of files share a few configurations;
///  this keeps each candidate file parsed once per run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// at(directory: Path): PreparedConfiguration | undefined;
/// ```
impl NearestSource for CachedNearest<'_> {
    /// The prepared configuration governing this one directory.
    type Found = Arc<PreparedConfiguration>;

    /// The remembered answer,
    ///  or the one a native read of this directory produces.
    fn at(
        &self,
        directory: &Path,
    ) -> Result<Option<Arc<PreparedConfiguration>>, ConfigError> {
        if let Some(known) = self.by_directory.get(directory) {
            return Ok(known.clone());
        }
        let Some(source): Option<ConfigurationSource> = load_configuration_at(directory)? else {
            return Ok(None);
        };
        return Ok(Some(Arc::new(prepare_configuration(source)?)));
    }
}

/// What:
///  Build the store and answer per-file configuration questions.
/// Why:
///  `--config` skips lookup and resolves patterns against the working directory,
///  so a temporary file outside the repository still matches repository paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new ConfigStore(cwd, explicitPath).plan(path)
/// ```
impl ConfigStore {
    /// What:
    ///  Load the explicit configuration now,
    ///  if one was given.
    /// Why:
    ///  A missing or malformed `--config` file is a setup error before any file is planned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(cwd: Path, explicit?: Path)
    /// ```
    pub fn new(
        cwd: &Path,
        explicit: Option<&Path>,
    ) -> Result<ConfigStore, ConfigError> {
        let mut prepared: Option<Arc<PreparedConfiguration>> = None;
        if let Some(path) = explicit {
            // The file argument is unused when an explicit path is supplied.
            let source: Option<ConfigurationSource> =
                discover_configuration(Path::new("."), cwd, Some(path))?;
            let selected: ConfigurationSource =
                source.expect("explicit configuration is present or an error");
            prepared = Some(Arc::new(prepare_configuration(selected)?));
        }
        return Ok(ConfigStore::with_explicit(cwd, prepared));
    }

    /// What:
    ///  A store whose one configuration is the given source,
    ///  used for every input as `--config` would,
    ///  without reading a file.
    /// Why:
    ///  An embedding caller supplies the document in memory;
    ///  patterns resolve against the working directory exactly as for `--config`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ConfigStore.fromSource(cwd, source)
    /// ```
    pub fn from_source(
        cwd: &Path,
        source: ConfigurationSource,
    ) -> Result<ConfigStore, ConfigError> {
        let prepared: Arc<PreparedConfiguration> = Arc::new(prepare_configuration(source)?);
        return Ok(ConfigStore::with_explicit(cwd, Some(prepared)));
    }

    /// The one place a store is assembled,
    ///  so the file and in-memory constructors cannot drift apart.
    fn with_explicit(
        cwd: &Path,
        explicit: Option<Arc<PreparedConfiguration>>,
    ) -> ConfigStore {
        return ConfigStore {
            cwd: cwd.to_path_buf(),
            explicit,
            by_directory: BTreeMap::<PathBuf, Option<Arc<PreparedConfiguration>>>::new(),
            directives: DirectiveOptions::default(),
            fix_scope: FixScope::default(),
        };
    }

    /// What:
    ///  Set the unused-directive reporting that every later plan carries.
    /// Why:
    ///  The command line fixes it for the whole run,
    ///  and planning is the one place that builds file plans.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// store.withDirectives(options)
    /// ```
    pub fn with_directives(
        mut self,
        directives: DirectiveOptions,
    ) -> ConfigStore {
        self.directives = directives;
        return self;
    }

    /// Choose the classes of fix every plan of this store may apply;
    ///  a store starts at whitespace only.
    pub fn with_fix_scope(
        mut self,
        fix_scope: FixScope,
    ) -> ConfigStore {
        self.fix_scope = fix_scope;
        return self;
    }

    /// What:
    ///  The nearest configuration for a directory,
    ///  walking toward the filesystem root.
    /// Why:
    ///  Each directory on the way is remembered,
    ///  so siblings and descendants reuse the answer.
    /// The nearest file is used alone;
    ///  configurations are never merged across directories.
    /// The walk itself belongs to `nearest_above`,
    ///  which discovery also uses;
    ///  this store only answers for one directory and records what the walk asked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// private nearest(directory: Path): PreparedConfiguration | undefined
    /// ```
    fn nearest(
        &mut self,
        directory: &Path,
    ) -> Result<Option<Arc<PreparedConfiguration>>, ConfigError> {
        let NearestAnswer {
            found,
            consulted,
        }: NearestAnswer<Arc<PreparedConfiguration>> = nearest_above(
            directory,
            &CachedNearest {
                by_directory: &self.by_directory,
            },
        )?;
        for ancestor in consulted {
            self.by_directory.insert(ancestor, found.clone());
        }
        return Ok(found);
    }

    /// What:
    ///  The configuration governing one absolute file path,
    ///  explicit or nearest.
    /// Why:
    ///  Both `--print-config` and linting ask the same question through the same code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// configurationFor(absolute: Path): PreparedConfiguration | undefined
    /// ```
    pub fn configuration_for(
        &mut self,
        absolute: &Path,
    ) -> Result<Option<Arc<PreparedConfiguration>>, ConfigError> {
        if let Some(explicit) = &self.explicit {
            return Ok(Some(Arc::clone(explicit)));
        }
        let Some(directory): Option<&Path> = absolute.parent() else {
            return Ok(None);
        };
        return self.nearest(directory);
    }

    /// What:
    ///  The configuration governing a directory's files,
    ///  explicit or nearest.
    /// Why:
    ///  The walker asks before descending,
    ///  so the global ignores of the configuration apply as traversal exclusions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// configuration_for_directory(absolute: Path): PreparedConfiguration | undefined
    /// ```
    pub fn configuration_for_directory(
        &mut self,
        absolute: &Path,
    ) -> Result<Option<Arc<PreparedConfiguration>>, ConfigError> {
        if let Some(explicit) = &self.explicit {
            return Ok(Some(Arc::clone(explicit)));
        }
        return self.nearest(absolute);
    }

    /// What:
    ///  Build the directory-pruning set from the configurations governing the walk roots.
    /// Why:
    ///  A global ignores-only block removes matching files during planning;
    ///  pruning their directories keeps the walk from reading them at all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walkExclusions(walkRoots: Path[]): PrunedConfigurations | undefined
    /// ```
    pub fn walk_exclusions(
        &mut self,
        directories: &[PathBuf],
    ) -> Result<Option<Arc<PrunedConfigurations>>, ConfigError> {
        // What: `Vec::<Arc<PreparedConfiguration>>::new()` builds an empty growable list of configurations.
        // Why: each walk root may be governed by a different nearest configuration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const configurations: PreparedConfiguration[] = [];
        // ```
        let mut configurations: Vec<Arc<PreparedConfiguration>> =
            Vec::<Arc<PreparedConfiguration>>::new();
        for directory in directories {
            // What: `configuration_for_directory(directory)?` answers this root's configuration or absence.
            // Why: a root with no configuration contributes no ignored tree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const configuration = this.configurationForDirectory(directory);
            // ```
            let configuration: Option<Arc<PreparedConfiguration>> =
                self.configuration_for_directory(directory)?;
            let Some(configuration) = configuration else {
                continue;
            };
            // What: A loop checks whether an earlier root already reported this configuration file.
            // Why: one prepared configuration serves every root it governs, so it is remembered once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (configurations.some((known) => known.path === configuration.path)) continue;
            // ```
            let mut known: bool = false;
            for existing in &configurations {
                if existing.path == configuration.path {
                    known = true;
                    break;
                }
            }
            if known {
                continue;
            }
            configurations.push(configuration);
        }
        if configurations.is_empty() {
            return Ok(None);
        }
        return Ok(Some(Arc::new(PrunedConfigurations::new(configurations))));
    }

    /// What:
    ///  Plan one input path given by the user or the walker.
    /// Why:
    ///  Language,
    ///  names,
    ///  governing configuration and typed root rules are all fixed here,
    /// so every configuration error surfaces before linting starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// plan(path: Path): Planned
    /// ```
    pub fn plan(
        &mut self,
        path: &Path,
    ) -> Result<Planned, ConfigError> {
        let Some(language): Option<Language> = language_of(path) else {
            return Ok(Planned::Unsupported);
        };
        let absolute: PathBuf = absolute_normal(path, &self.cwd);
        let Some(config): Option<Arc<PreparedConfiguration>> = self.configuration_for(&absolute)?
        else {
            return Ok(Planned::NoConfiguration);
        };
        let relative: PathBuf = relative_from(&config.base, &absolute);
        let root: RootRules = match config.resolve(&relative)? {
            FileConfiguration::Ignored => return Ok(Planned::Ignored),
            FileConfiguration::Unconfigured => RootRules::None,
            FileConfiguration::Configured {
                rules,
            } => {
                if language == Language::Yaml {
                    // A workflow has no host rules; its steps are linted as virtual shell files.
                    RootRules::None
                } else if language == Language::Rust {
                    RootRules::Rust {
                        settings: rust_rule_settings(&rules)?,
                    }
                } else {
                    RootRules::Markdown {
                        settings: markdown_rule_settings(&rules)?,
                    }
                }
            }
        };
        return Ok(Planned::Lint {
            plan: Box::new(FilePlan {
                display: display_name(&absolute, &self.cwd),
                absolute,
                relative,
                language,
                config,
                root,
                directives: self.directives,
                fix_scope: self.fix_scope,
            }),
        });
    }
}

/// Lookup,
///  memoization and classification controls stay outside release artifacts.
#[cfg(test)]
#[path = "run_plan_tests.rs"]
mod tests;
