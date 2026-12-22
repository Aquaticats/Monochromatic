//! What:
//!  Repository option defaults and synthetic seed files shared by scenario definitions.
//! Why:
//!  The TypeScript helper builds complete repository options from partial overrides and
//!  synthesizes deterministic seed files from a seeded source.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './scenario-helper-fixture.ts':
//! // RepositoryOverrides, seedTexts, repositoryOptions
//! ```

/// Import the typed hook event list carried by repository options.
/// What:
///     `HookEvent` is the closed set of Git hook event names.
/// Why:
///     Defaults leave the event list empty and overrides pass typed events through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HookEvent } from './hook-program-fixture';
/// ```
use crate::commit_helper_hook_program::HookEvent;
/// Import repository option types shared with repository setup.
/// What:
///     `RepositoryHookMode`,
/// `RepositoryHooks`,
/// `RepositoryOptions`,
/// `RepositoryWorktree` and `SeedFile` are the typed option records repository creation reads.
/// Why:
///     The helper returns the same option shape setup consumes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions } from './repository-model-fixture';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    SeedFile,
};
/// Import the seeded source and its error for child derivation.
/// What:
///     `SeededRandom` forks one independent child per seed path,
///     and `SeededRandomError` is propagated from text synthesis.
/// Why:
///     Seed text must replay exactly for one printed seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture';
/// ```
use crate::seeded_random::{
    SeededRandom,
    SeededRandomError,
};
/// Import deterministic synthetic text generation.
/// What:
///     `synthesize_text` builds canonical text bytes from one seeded source.
/// Why:
///     Every seed file is 1,200 target bytes of generated text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { synthesizeText } from './content-fixture';
/// ```
use crate::trace_replay_content::synthesize_text;

/// What:
///  Seed file text target size in bytes.
/// Why:
///  `seedTexts` asks `synthesizeText` for this exact target size,
///  and `rewritePaths` uses the same target size for rewritten files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SEED_TEXT_BYTES = 1_200;
/// ```
pub const SEED_TEXT_BYTES: f64 = 1_200.0;

/// What:
///  Partial repository option overrides plus the required seed files.
/// Why:
///  Scenario helper callers set only the fields that differ from defaults,
///  while seed files are always supplied by the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RepositoryOverrides = Readonly<{
///   worktree?: 'linked' | 'main'; hooks?: 'config' | 'none';
///   hookEvents?: readonly HookEvent[]; hookMode?: 'lint-staged';
///   signing?: boolean; editorTrailer?: boolean; afterCommitRecords?: boolean;
///   seedFiles: readonly { path: string; bytes: Buffer }[];
/// }>;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepositoryOverrides {
    /// Worktree kind override,
    /// default main.
    pub worktree: Option<RepositoryWorktree>,
    /// Hook source override,
    /// default none.
    pub hooks: Option<RepositoryHooks>,
    /// Hook event list override,
    /// default empty.
    pub hook_events: Option<Vec<HookEvent>>,
    /// Extra hook behavior override,
    /// default absent.
    pub hook_mode: Option<RepositoryHookMode>,
    /// SSH signing override,
    /// default false.
    pub signing: Option<bool>,
    /// Editor trailer check override,
    /// default absent.
    pub editor_trailer: Option<bool>,
    /// After-commit records check override,
    /// default absent.
    pub after_commit_records: Option<bool>,
    /// Seed files committed before scenario commands run.
    pub seed_files: Vec<SeedFile>,
}

/// What:
///  Build deterministic seed files for repository paths.
/// Why:
///  Each path gets its own child source forked by that path so one seed replays every file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// paths.map((path) => ({
///   path,
///   bytes: synthesizeText({ random: random.fork(path), size: SEED_TEXT_BYTES }),
/// }))
/// ```
pub fn seed_texts(
    random: &SeededRandom,
    paths: &[String],
) -> Result<Vec<SeedFile>, SeededRandomError> {
    // What: Reserve room for one seed file per requested path.
    // Why: The returned list preserves the caller's path order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const files = [];
    // ```
    let mut files: Vec<SeedFile> = Vec::with_capacity(paths.len());
    for path in paths {
        // What: Fork one independent source labelled with the repository path.
        // Why: The parent source is never advanced and each path has distinct content.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const child = random.fork(path);
        // ```
        let mut child: SeededRandom = random.fork(path.as_str());
        // What: Synthesize the fixed-size text bytes from the child.
        // Why: The `?` operator returns the seeded random error unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = synthesizeText({ random: child, size: SEED_TEXT_BYTES });
        // ```
        let bytes: Vec<u8> = synthesize_text(&mut child, SEED_TEXT_BYTES)?;
        // What: Record the exact repository path and generated bytes.
        // Why: Setup writes these bytes into the initial seed commit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // files.push({ path, bytes });
        // ```
        files.push(SeedFile {
            path: path.clone(),
            bytes,
        });
    }
    // What: Return the seed file list.
    // Why: Callers pass it into repository options.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return files;
    // ```
    return Ok(files);
}

/// What:
///  Build complete repository options with defaults and overrides applied.
/// Why:
///  Scenarios omit unchanged fields and still get main worktree,
///  no hooks,
///  no hook events and unsigned commits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return {
///   worktree: 'main', hooks: 'none', hookEvents: [], signing: false,
///   ...overrides,
/// };
/// ```
pub fn repository_options(overrides: RepositoryOverrides) -> RepositoryOptions {
    // What: Resolve the worktree kind from its override or the main default.
    // Why: The default is the main worktree when the caller omits the field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // overrides.worktree ?? 'main'
    // ```
    let worktree: RepositoryWorktree = overrides.worktree.unwrap_or(RepositoryWorktree::Main);
    // What: Resolve the hook source from its override or the none default.
    // Why: No config hooks are installed unless the caller asks for them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // overrides.hooks ?? 'none'
    // ```
    let hooks: RepositoryHooks = overrides.hooks.unwrap_or(RepositoryHooks::None);
    // What: Resolve the hook events from the override or an empty list.
    // Why: The default installs no hook events.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // overrides.hookEvents ?? []
    // ```
    let hook_events: Vec<HookEvent> = overrides.hook_events.unwrap_or_default();
    // What: Resolve the signing flag from its override or false.
    // Why: Commits are unsigned unless the scenario enables signing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // overrides.signing ?? false
    // ```
    let signing: bool = overrides.signing.unwrap_or(false);
    // What: Build the full option record with optional fields preserved.
    // Why: Absent optional fields stay absent rather than gaining false values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { worktree, hooks, hookEvents, signing, ...overrides };
    // ```
    return RepositoryOptions {
        worktree,
        hooks,
        hook_events,
        hook_mode: overrides.hook_mode,
        signing,
        editor_trailer: overrides.editor_trailer,
        after_commit_records: overrides.after_commit_records,
        seed_files: overrides.seed_files,
    };
}

/// What:
///  Captured-fixture controls for repository options and seed text synthesis.
/// Why:
///  The TypeScript capture pins defaults,
///  override pass-through and exact generated seed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see scenario_worker_plans_repository_options_tests.rs
/// ```
#[cfg(test)]
#[path = "scenario_worker_plans_repository_options_tests.rs"]
mod tests;
