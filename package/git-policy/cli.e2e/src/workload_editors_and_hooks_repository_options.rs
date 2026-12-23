//! What:
//!  Repository option overrides of the five editor,
//!  hook,
//!  signing and checker baseline scenarios.
//! Why:
//!  Each scenario definition in TypeScript derives its seed files from the repository fork and sets only its own overrides.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! repositoryOptions({ seedFiles: seedTexts({ random, paths }), ...overrides })
//! ```

/// Import the typed hook event list.
/// What:
///     `ALL_HOOK_EVENTS` holds the closed set of four Git hook event names in setup order.
/// Why:
///     The configured hooks baseline registers every event through the shared constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ALL_HOOK_EVENTS } from './scenario-setup-fixture.ts';
/// ```
use crate::scenario_preparation_constants::ALL_HOOK_EVENTS;

/// Import the repository option types and the shared option builder.
/// What:
///     `RepositoryHooks`,
/// `RepositoryOptions` and `RepositoryOverrides` carry option values,
///     and `repository_options` applies defaults once.
/// Why:
///     This module only chooses scenario overrides and does not repeat defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repositoryOptions } from './scenario-helper-fixture.ts';
/// ```
use crate::concurrent_repository_model::{
    RepositoryHooks,
    RepositoryOptions,
    SeedFile,
};
/// What:
/// `repository_options` builds a scenario's repository options,
/// `RepositoryOverrides` carries its overrides and `seed_texts` derives its seeded file texts.
/// Why:
/// this file reads the editor and hook options through those same shared helpers.
use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    repository_options,
    seed_texts,
};

/// Import the seeded source and its error message accessor.
/// What:
///     `SeededRandom` forks per path and `SeededRandomError` reports invalid draws.
/// Why:
///     Seed files replay from the caller's reproduction fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SeededRandom } from './seeded-random-fixture.ts';
/// ```
use crate::seeded_random::SeededRandom;

/// Import the scenario names and path constants.
/// What:
///     The names select overrides and the paths name the seed files.
/// Why:
///     The table below mirrors the two TypeScript baseline modules field for field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // scenario-baseline-editor-fixture.ts and scenario-baseline-hook-fixture.ts
/// ```
use super::workload_editors_and_hooks_scenario_names::{
    CHECKER_POSITIVE_CONTROL_SCENARIO,
    EDITOR_TRAILER_SCENARIO,
    FIRST_PATH,
    HOOKS_CONFIG_SCENARIO,
    SECOND_PATH,
    SIGKILL_AFTER_LANDING_SCENARIO,
    SSH_SIGNING_SCENARIO,
};

/// What:
///  Build seed files for the requested repository paths.
/// Why:
///  The TypeScript helper forks one source per path and synthesizes 1200-byte text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// seedTexts({ random, paths })
/// ```
fn seed_files_for(
    random: &SeededRandom,
    paths: &[&str],
) -> Result<Vec<SeedFile>, String> {
    let owned_paths: Vec<String> = paths
        .iter()
        .map(|path| return (*path).to_owned())
        .collect();
    return seed_texts(random, owned_paths.as_slice())
        .map_err(|error| return error.message().to_owned());
}

/// What:
///  Build repository options for one accepted scenario name.
/// Why:
///  Unknown names must fail instead of silently producing another scenario's options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// switch (name) { case 'baseline-editor-trailer': return repositoryOptions(...); ... }
/// ```
pub(super) fn repository_options_for_scenario(
    name: &str,
    random: &mut SeededRandom,
) -> Result<RepositoryOptions, String> {
    let overrides: RepositoryOverrides = if name == EDITOR_TRAILER_SCENARIO {
        let files: Vec<SeedFile> =
            seed_files_for(random, &[FIRST_PATH, SECOND_PATH])?;
        RepositoryOverrides {
            worktree: None,
            hooks: None,
            hook_events: None,
            hook_mode: None,
            signing: None,
            editor_trailer: Some(true),
            after_commit_records: Some(true),
            seed_files: files,
        }
    } else if name == SIGKILL_AFTER_LANDING_SCENARIO {
        let files: Vec<SeedFile> =
            seed_files_for(random, &[FIRST_PATH, SECOND_PATH])?;
        RepositoryOverrides {
            worktree: None,
            hooks: None,
            hook_events: None,
            hook_mode: None,
            signing: None,
            editor_trailer: None,
            after_commit_records: Some(true),
            seed_files: files,
        }
    } else if name == HOOKS_CONFIG_SCENARIO {
        let files: Vec<SeedFile> =
            seed_files_for(random, &[FIRST_PATH, SECOND_PATH])?;
        RepositoryOverrides {
            worktree: None,
            hooks: Some(RepositoryHooks::Config),
            hook_events: Some(ALL_HOOK_EVENTS.to_vec()),
            hook_mode: None,
            signing: None,
            editor_trailer: None,
            after_commit_records: Some(true),
            seed_files: files,
        }
    } else if name == SSH_SIGNING_SCENARIO {
        let files: Vec<SeedFile> =
            seed_files_for(random, &[FIRST_PATH, SECOND_PATH])?;
        RepositoryOverrides {
            worktree: None,
            hooks: None,
            hook_events: None,
            hook_mode: None,
            signing: Some(true),
            editor_trailer: None,
            after_commit_records: None,
            seed_files: files,
        }
    } else if name == CHECKER_POSITIVE_CONTROL_SCENARIO {
        let files: Vec<SeedFile> = seed_files_for(random, &[FIRST_PATH])?;
        RepositoryOverrides {
            worktree: None,
            hooks: None,
            hook_events: None,
            hook_mode: None,
            signing: None,
            editor_trailer: None,
            after_commit_records: None,
            seed_files: files,
        }
    } else {
        return Err(super::unknown_scenario_message(name));
    };
    return Ok(repository_options(overrides));
}
