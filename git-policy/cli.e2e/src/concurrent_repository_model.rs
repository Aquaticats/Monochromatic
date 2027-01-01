//! What:
//!  The scenario repository records shared by repository creation,
//!  setup,
//!  real Git commands and later scenario workloads.
//! Why:
//!  The TypeScript `repository-model-fixture.ts` declares the option and
//!  ready-repository shapes once so setup and workloads read one field set.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import type { RepositoryOptions, ScenarioRepository } from './repository-model-fixture.ts';
//! ```

/// Import the async future and pin types that describe one service bind call.
/// What:
///     `Future` is the value an async operation resolves later and `Pin` keeps
///     its storage fixed while it is polled by the runtime.
/// Why:
///     The service binding is supplied by another module,
///     and a boxed future keeps that dependency behind one typed boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BindPromise = Promise<void>;
/// ```
use std::future::Future;

/// Import the owned path type and the pinned pointer type.
/// What:
///     `PathBuf` owns a filesystem path and is the owned sibling of `Path`;
///     `Pin` fixes a heap value in memory for polling.
/// Why:
///     Repository paths must outlive creation,
/// and `Box<dyn Future>` is sent through the service-binding trait as one pinned value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// type Pinned<T> = T;
/// ```
use std::pin::Pin;

/// Import the borrowed filesystem path type.
/// What:
///     `Path` is a borrowed path slice and its owned sibling is `PathBuf`.
/// Why:
///     Service binding takes the Git directory without taking ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Spell one path as the UTF-8 text Git and environment maps carry.
/// Why:
///  Git config values and environment variables are strings,
///  and every scenario path is UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path // string
/// ```
pub fn path_text(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

/// Import the complete environment map type.
/// What:
///     `BTreeMap` is a sorted map keyed by strings and is a sibling of `HashMap`
///     and `Vec`.
/// Why:
///     The repository carries complete environments with stable order and exact key/value text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Environment = Record<string, string>;
/// ```
use std::collections::BTreeMap;

/// Import the typed hook event list used by repository options.
/// What:
///     `HookEvent` is the suite's closed set of four Git hook event names.
/// Why:
///     Options install config hooks from the same typed event words the hook program module owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HookEvent } from './hook-program-fixture.ts';
/// ```
use crate::commit_helper_hook_program::HookEvent;

/// What:
///  Whether scenario commands run in the main worktree or a linked one.
/// Why:
///  Creation branches on this to place commands in `repo` or `linked`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorktreeKind = 'linked' | 'main';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RepositoryWorktree {
    /// Commands run in the main repository's worktree.
    Main,
    /// Commands run in a linked worktree branch named `work`.
    Linked,
}

/// What:
///  This `impl` block adds the two string spellings to `RepositoryWorktree`:
///  `as_str` answers the captured option word,
///  `main` or `linked`,
///  and `from_word` reads such a word back into the variant.
/// Why:
///  captured options and reports print that word,
///  and fixture rows arrive as the same word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryWorktree = 'main' | 'linked';
/// ```
impl RepositoryWorktree {
    /// What:
    ///  Return the TypeScript option word for this worktree variant.
    /// Why:
    ///  Captured options and reports print `main` or `linked`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// worktree // 'main' | 'linked'
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::Main => "main",
            Self::Linked => "linked",
        };
    }

    /// What:
    ///  Parse a captured or caller-supplied worktree word.
    /// Why:
    ///  Fixture rows and scenario helpers pass the TypeScript option text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const worktree: 'linked' | 'main' = word;
    /// ```
    pub fn from_word(word: &str) -> Option<Self> {
        return match word {
            "main" => Some(Self::Main),
            "linked" => Some(Self::Linked),
            _ => None,
        };
    }
}

/// What:
///  Which hook source a scenario repository installs.
/// Why:
///  Only config-based hooks and no hooks are supported by the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HooksKind = 'config' | 'none';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RepositoryHooks {
    /// Config-based hooks registered through `git config`.
    Config,
    /// No hooks installed.
    None,
}

/// What:
///  This `impl` block adds the two string spellings to `RepositoryHooks`:
///  `as_str` answers the captured option word,
///  `config` or `none`,
///  and `from_word` reads such a word back into the variant.
/// Why:
///  captured options and reports spell the value that way,
///  and fixture rows arrive as the same word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryHooks = 'config' | 'none';
/// ```
impl RepositoryHooks {
    /// What:
    ///  Return the TypeScript option word for this hook source.
    /// Why:
    ///  Captured options and reports spell the value `config` or `none`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hooks // 'config' | 'none'
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::Config => "config",
            Self::None => "none",
        };
    }

    /// What:
    ///  Parse a captured hook-source word.
    /// Why:
    ///  Fixture rows carry the TypeScript option text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const hooks: 'config' | 'none' = word;
    /// ```
    pub fn from_word(word: &str) -> Option<Self> {
        return match word {
            "config" => Some(Self::Config),
            "none" => Some(Self::None),
            _ => None,
        };
    }
}

/// What:
///  The extra hook behavior value accepted by repository options.
/// Why:
///  A closed enum keeps the only supported mode,
///  `lint-staged`,
///  explicit in the environment and config setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HookMode = 'lint-staged';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RepositoryHookMode {
    /// The hook emulates lint-staged's backup and hide-unstaged sequence.
    LintStaged,
}

/// What:
///  This `impl` block adds the one string spelling to `RepositoryHookMode`:
///  `as_str` answers the environment value,
///  `lint-staged`.
/// Why:
///  repository creation sets `E2E_HOOK_MODE` to that exact word,
///  so the value the hook program compares with lives beside the variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryHookMode = 'lint-staged';
/// ```
impl RepositoryHookMode {
    /// What:
    ///  Return the environment value spelling of this hook mode.
    /// Why:
    ///  Repository creation sets `E2E_HOOK_MODE` to this exact word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'lint-staged'
    /// ```
    pub fn as_str(self) -> &'static str {
        return match self {
            Self::LintStaged => "lint-staged",
        };
    }
}

/// What:
///  One file committed and pushed before a scenario starts.
/// Why:
///  Seed files carry exact repository-relative paths and bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeedFile = { path: string; bytes: Buffer };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeedFile {
    /// Repository-relative path written into the main worktree.
    pub path: String,
    /// Exact bytes written to that path.
    pub bytes: Vec<u8>,
}

/// What:
///  Every choice that shapes a scenario's freshly created repository.
/// Why:
///  Creation reads these options for worktree shape,
///  hooks,
///  signing,
///  notifications and seed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryOptions = {
///   worktree: 'linked' | 'main'; hooks: 'config' | 'none';
///   hookEvents: readonly HookEvent[]; hookMode?: 'lint-staged';
///   signing: boolean; editorTrailer?: boolean; afterCommitRecords?: boolean;
///   seedFiles: readonly { path: string; bytes: Buffer }[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryOptions {
    /// Whether commands run in the main worktree or a linked one.
    pub worktree: RepositoryWorktree,
    /// Whether config hooks or no hooks are installed.
    pub hooks: RepositoryHooks,
    /// Hook events registered when config hooks are installed.
    pub hook_events: Vec<HookEvent>,
    /// Optional lint-staged hook behavior.
    pub hook_mode: Option<RepositoryHookMode>,
    /// Whether every commit is SSH-signed.
    pub signing: bool,
    /// Whether every landed message must carry the editor trailer.
    pub editor_trailer: Option<bool>,
    /// Whether every landed commit needs one settled push record.
    pub after_commit_records: Option<bool>,
    /// Files committed and pushed before scenario commands run.
    pub seed_files: Vec<SeedFile>,
}

/// What:
///  Metadata of one scenario's commit service that repository creation reads.
/// Why:
///  The runtime directory is needed in the wrapper environment,
///  while starting and controlling the service stays behind a separate binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Pick<ScenarioService, 'runtime'>
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScenarioService {
    /// Runtime directory the wrapper finds the commit service in.
    pub runtime: PathBuf,
}

/// What:
///  One injectable call that starts the service for a worktree's own Git directory.
/// Why:
///  The service module is supplied separately,
///  and repository setup needs only to bind it once before workload commands run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (worktree: { gitDir: string }) => Promise<void>
/// ```
pub trait ScenarioServiceBinding {
    /// What:
    ///  Start the service for one Git directory and wait until it listens.
    /// Why:
    ///  Scenario commands must find a bound service when creation returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// service.bind({ gitDir });
    /// ```
    fn bind<'a>(
        &'a self,
        git_dir: &'a Path,
    ) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>>;
}

/// What:
///  A ready scenario repository and everything a workload needs to address it.
/// Why:
///  Setup returns these paths,
///  environments and options once and workloads never recompute them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioRepository = Readonly<{
///   root: string; worktree: string; commonDir: string; gitDir: string;
///   remote: string; branch: string; realGit: string; markerDir: string;
///   logDir: string; editorProgram: string; scriptedEditorProgram: string;
///   service: ScenarioService; wrapperEnv: NodeJS.ProcessEnv;
///   realEnv: NodeJS.ProcessEnv; options: RepositoryOptions;
/// }>;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ScenarioRepository {
    /// Scenario root directory.
    pub root: PathBuf,
    /// Directory every scenario command runs in.
    pub worktree: PathBuf,
    /// Git common directory.
    pub common_dir: PathBuf,
    /// Own Git directory of the worktree commands run in.
    pub git_dir: PathBuf,
    /// Local bare remote.
    pub remote: PathBuf,
    /// Branch checked out in the worktree.
    pub branch: String,
    /// Absolute real Git executable.
    pub real_git: PathBuf,
    /// Hook marker directory.
    pub marker_dir: PathBuf,
    /// Hook log directory.
    pub log_dir: PathBuf,
    /// Holding editor program.
    pub editor_program: PathBuf,
    /// Scripted editor program that marks two points in commit preparation.
    pub scripted_editor_program: PathBuf,
    /// Service metadata read by repository setup and workloads.
    pub service: ScenarioService,
    /// Environment whose PATH puts the wrapper first.
    pub wrapper_env: BTreeMap<String, String>,
    /// Environment without the wrapper on PATH.
    pub real_env: BTreeMap<String, String>,
    /// Options the repository was built with.
    pub options: RepositoryOptions,
}
