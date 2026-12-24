//! What:
//!  Repository options for the amend and branch-switch workloads.
//! Why:
//!  Each assigned scenario derives seed files from its repository fork,
//!  and two scenarios also choose a linked worktree or config hooks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { repositoryOptions, seedTexts, workerPaths } from './scenario-helper-fixture.ts';
//! ```

/// Import the hook event type used by the lint-staged repository option.
/// What:
///     `HookEvent` names the configured `pre-commit` event.
/// Why:
///     The lint-staged baseline enables one config hook event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HookEvent } from './hook-program-fixture.ts';
/// ```
use crate::commit_helper_hook_program::HookEvent;
/// Import repository option types and seed file records.
/// What:
///     `RepositoryHookMode`,
/// `RepositoryHooks`,
/// `RepositoryOptions`,
/// `RepositoryWorktree` and `SeedFile` are the option field types.
/// Why:
///     The returned record matches the TypeScript option shape exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RepositoryOptions } from './repository-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    SeedFile,
};
/// Import the repository option model and its default builder.
/// What:
///     `RepositoryOverrides`,
/// `repository_options` and `seed_texts` build complete options.
/// Why:
///     Scenario definitions only override the fields that differ from defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions, seedTexts } from './scenario-helper-fixture.ts';
/// ```
use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    repository_options as build_repository_options,
    seed_texts,
};
/// Import the worker path helper.
/// What:
///     `worker_paths` names the bystander files `w-0.txt` through `w-<count-1>.txt`.
/// Why:
///     The amend-during-commits scenario seeds one file per bystander plus `amend.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { workerPaths } from './scenario-helper-fixture.ts';
/// ```
use crate::scenario_worker_plans_workers::worker_paths;
/// Import the seeded source type.
/// What:
///     `SeededRandom` derives each seed file from its path label.
/// Why:
///     Every scenario option set must replay from the suite's seeded source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;

/// What:
///  Number of explicit-path bystander agents beside the amend.
/// Why:
///  The TypeScript amend-during-commits scenario starts three bystanders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYSTANDERS = 3;
/// ```
pub const BYSTANDERS: f64 = 3.0;

/// What:
///  Repository path the amend scenarios replace or amend.
/// Why:
///  Both amend workload definitions select exactly `amend.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'amend.txt'
/// ```
pub const AMEND_PATH: &str = "amend.txt";

/// What:
///  Repository path the branch-switch workload edits.
/// Why:
///  The branch-switch scenario holds one explicit-path commit over `a.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'a.txt'
/// ```
pub const BRANCH_SWITCH_PATH: &str = "a.txt";

/// What:
///  Repository path the lint-staged baseline stages partially.
/// Why:
///  The baseline stages only part of `partial.txt` before its index commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'partial.txt'
/// ```
pub const LINT_STAGED_PATH: &str = "partial.txt";

/// What:
///  Build repository options for one assigned amend or branch-switch scenario.
/// Why:
///  The suite catalog passes the scenario's `repository` fork and expects the
///  same options the TypeScript definition builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (name) {
///   case 'baseline-amend': return repositoryOptions({ seedFiles: seedTexts({ random, paths: ['amend.txt'] }) });
///   ...
///   default: throw new Error(`unknown scenario name: ${name}`);
/// }
/// ```
pub fn repository_options_for_scenario(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    // What: Dispatch on the exact catalog scenario name.
    // Why: Unknown names must be rejected instead of silently building defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (name) { ... default: throw new Error(...) }
    // ```
    return match name {
        "baseline-amend" => baseline_amend_options(random),
        "baseline-lint-staged" => baseline_lint_staged_options(random),
        "amend-during-commits" => amend_during_commits_options(random),
        "branch-switch-during-commit" => branch_switch_options(random),
        _ => Err(format!("unknown amend and switch scenario name: {name}")),
    };
}

/// What:
///  Build seed file records for the requested repository paths.
/// Why:
///  Every scenario seeds its paths through the same 1,200-byte synthesized text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// seedTexts({ random, paths })
/// ```
fn seed_files_for_paths(
    random: &SeededRandom,
    paths: &[String],
) -> Result<Vec<SeedFile>, String> {
    // What: Delegate seed file synthesis to the shared helper.
    // Why: Seed bytes and fork labels stay identical to every other scenario.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return seedTexts({ random, paths });
    // ```
    return seed_texts(random, paths).map_err(|error| return error.message().to_owned());
}

/// What:
///  Build the baseline amend repository options.
/// Why:
///  The baseline seeds `amend.txt` in the main worktree with no hooks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repositoryOptions({ seedFiles: seedTexts({ random, paths: ['amend.txt'] }) })
/// ```
fn baseline_amend_options(random: &SeededRandom) -> Result<RepositoryOptions, String> {
    // What: List the one path the baseline amends.
    // Why: Seed file bytes depend on the exact repository path label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = ['amend.txt'];
    // ```
    let paths: Vec<String> = vec![AMEND_PATH.to_owned()];
    // What: Synthesize the seed files for those paths.
    // Why: The option record carries exact seed bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = seedTexts({ random, paths });
    // ```
    let seed_files: Vec<SeedFile> = seed_files_for_paths(random, paths.as_slice())?;
    // What: Apply defaults with only seed files overridden.
    // Why: All other option fields keep the main, no-hook, unsigned defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryOptions({ seedFiles });
    // ```
    return Ok(build_repository_options(RepositoryOverrides {
        worktree: None,
        hooks: None,
        hook_events: None,
        hook_mode: None,
        signing: None,
        editor_trailer: None,
        after_commit_records: None,
        seed_files,
    }));
}

/// What:
///  Build the baseline lint-staged repository options.
/// Why:
///  This baseline uses a linked worktree,
///  config hooks for `pre-commit` and the lint-staged mode word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repositoryOptions({ seedFiles, worktree: 'linked', hooks: 'config', hookEvents: ['pre-commit'], hookMode: 'lint-staged' })
/// ```
fn baseline_lint_staged_options(random: &SeededRandom) -> Result<RepositoryOptions, String> {
    // What: List the partially staged path name.
    // Why: The seed file path drives its synthesized bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = ['partial.txt'];
    // ```
    let paths: Vec<String> = vec![LINT_STAGED_PATH.to_owned()];
    // What: Synthesize the seed files.
    // Why: The linked worktree starts from the same seed commit bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = seedTexts({ random, paths });
    // ```
    let seed_files: Vec<SeedFile> = seed_files_for_paths(random, paths.as_slice())?;
    // What: Select the linked worktree option.
    // Why: This baseline exercises an index commit in a linked checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // worktree: 'linked'
    // ```
    let worktree: Option<RepositoryWorktree> = Some(RepositoryWorktree::Linked);
    // What: Select config hooks.
    // Why: The scenario options name config hooks even though the wrapper runs none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hooks: 'config'
    // ```
    let hooks: Option<RepositoryHooks> = Some(RepositoryHooks::Config);
    // What: Enable the `pre-commit` hook event.
    // Why: The reference option list carries exactly that event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hookEvents: ['pre-commit']
    // ```
    let hook_events: Option<Vec<HookEvent>> = Some(vec![HookEvent::PreCommit]);
    // What: Select the lint-staged hook mode.
    // Why: Repository setup passes this mode word in the environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hookMode: 'lint-staged'
    // ```
    let hook_mode: Option<RepositoryHookMode> = Some(RepositoryHookMode::LintStaged);
    // What: Build the complete option record with those overrides.
    // Why: Defaults still supply signing and absent trailer fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryOptions({ seedFiles, worktree, hooks, hookEvents, hookMode });
    // ```
    return Ok(build_repository_options(RepositoryOverrides {
        worktree,
        hooks,
        hook_events,
        hook_mode,
        signing: None,
        editor_trailer: None,
        after_commit_records: None,
        seed_files,
    }));
}

/// What:
///  Build the amend-during-commits repository options.
/// Why:
///  It seeds one bystander file per worker plus `amend.txt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repositoryOptions({ seedFiles: seedTexts({ random, paths: [...workerPaths({ prefix: 'w', count: 3 }), 'amend.txt'] }) })
/// ```
fn amend_during_commits_options(random: &SeededRandom) -> Result<RepositoryOptions, String> {
    // What: Generate the bystander paths in worker index order.
    // Why: The worker plans and seed files share those names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workerFiles = workerPaths({ prefix: 'w', count: BYSTANDERS });
    // ```
    let mut paths: Vec<String> = worker_paths("w", BYSTANDERS);
    // What: Add the amend path after the bystanders.
    // Why: The reference list appends `amend.txt` last.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // paths.push('amend.txt');
    // ```
    paths.push(AMEND_PATH.to_owned());
    // What: Synthesize every seed file from its path fork.
    // Why: Exact seed bytes are part of the captured options oracle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = seedTexts({ random, paths });
    // ```
    let seed_files: Vec<SeedFile> = seed_files_for_paths(random, paths.as_slice())?;
    // What: Build defaults with the seed file list.
    // Why: No other option differs for this concurrency scenario.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryOptions({ seedFiles });
    // ```
    return Ok(build_repository_options(RepositoryOverrides {
        worktree: None,
        hooks: None,
        hook_events: None,
        hook_mode: None,
        signing: None,
        editor_trailer: None,
        after_commit_records: None,
        seed_files,
    }));
}

/// What:
///  Build the branch-switch repository options.
/// Why:
///  It seeds `a.txt` in the main worktree with defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// repositoryOptions({ seedFiles: seedTexts({ random, paths: ['a.txt'] }) })
/// ```
fn branch_switch_options(random: &SeededRandom) -> Result<RepositoryOptions, String> {
    // What: List the one path the held commit edits.
    // Why: Its path label selects the seeded bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = ['a.txt'];
    // ```
    let paths: Vec<String> = vec![BRANCH_SWITCH_PATH.to_owned()];
    // What: Synthesize the seed file.
    // Why: The branch-switch scenario starts from an upstream seed commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seedFiles = seedTexts({ random, paths });
    // ```
    let seed_files: Vec<SeedFile> = seed_files_for_paths(random, paths.as_slice())?;
    // What: Build default options with the seed files.
    // Why: The scenario uses the main worktree and no hooks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return repositoryOptions({ seedFiles });
    // ```
    return Ok(build_repository_options(RepositoryOverrides {
        worktree: None,
        hooks: None,
        hook_events: None,
        hook_mode: None,
        signing: None,
        editor_trailer: None,
        after_commit_records: None,
        seed_files,
    }));
}
