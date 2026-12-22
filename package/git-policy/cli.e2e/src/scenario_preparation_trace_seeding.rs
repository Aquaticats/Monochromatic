//! What:
//!  Seeds trace replay paths with real Git before the replay window.
//! Why:
//!  The TypeScript `seedTracePaths` writes synthesized text for each seed,
//!  stages every seed path,
//!  commits with all config hooks disabled and pushes the seed commit upstream.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await seedTracePaths({ context, seeds });
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger::WorkloadLedger;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_repository_command::RepositoryCommandRunner;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_repository_real_git::{
    RealGitTarget,
    git_arguments,
    real_git,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_repository::ConcurrentWorkerRepository;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_worktree::write_worktree;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::scenario_preparation_constants::ALL_HOOK_EVENTS;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::seeded_random::SeededRandom;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::trace_replay_content::synthesize_text;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::trace_replay_planning::TraceReplaySeed;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::commit_helper_hook_program::hook_disable_arguments;

/// What:
///  Commit synthesized trace seed files with real Git and push the seed commit.
/// Why:
///  Seeding bypasses the wrapper and its hooks on purpose because it is fixture
///  setup before the workload window starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (seeds.length === 0) return;
/// for (const entry of seeds) await writeWorktree({ ...context, path: entry.path, bytes: synthesizeText({ random: context.random.fork(`seed:${entry.path}`), size: entry.size }) });
/// await realGit({ repository, args: ['add', '--', ...seedPaths] });
/// await realGit({ repository, args: [...hookDisableArguments(ALL_HOOK_EVENTS), 'commit', '--quiet', '--no-verify', '--message', 'e2e trace seed'] });
/// await realGit({ repository, args: ['push', '--quiet'] });
/// ```
pub async fn seed_trace_paths<R>(
    runner: &R,
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    seeds: &[TraceReplaySeed],
) -> Result<(), String>
where
    R: RepositoryCommandRunner + ?Sized,
{
    if seeds.is_empty() {
        return Ok(());
    }
    let mut prepared: Vec<(String, Vec<u8>)> = Vec::with_capacity(seeds.len());
    for entry in seeds {
        let mut source: SeededRandom = random.fork(format!("seed:{}", entry.path));
        let bytes: Vec<u8> = match synthesize_text(&mut source, entry.size) {
            Ok(value) => value,
            Err(error) => return Err(error.to_string()),
        };
        prepared.push((entry.path.clone(), bytes));
    }
    for (path, bytes) in &prepared {
        write_worktree(
            repository,
            ledger,
            path.as_str(),
            Some(bytes.as_slice()),
        )
        .await?;
    }
    let target: RealGitTarget<'_> = RealGitTarget {
        real_git: repository.real_git(),
        real_env: repository.real_environment(),
        worktree: repository.worktree(),
    };
    let mut add_arguments: Vec<String> = Vec::with_capacity(prepared.len() + 2);
    add_arguments.push(String::from("add"));
    add_arguments.push(String::from("--"));
    for (path, _bytes) in &prepared {
        add_arguments.push(path.clone());
    }
    let _added: String = real_git(runner, &target, &add_arguments, None).await?;
    let mut commit_arguments: Vec<String> = hook_disable_arguments(&ALL_HOOK_EVENTS);
    commit_arguments.extend(git_arguments(&[
        "commit",
        "--quiet",
        "--no-verify",
        "--message",
        "e2e trace seed",
    ]));
    let _committed: String = real_git(runner, &target, &commit_arguments, None).await?;
    let push_arguments: Vec<String> = git_arguments(&["push", "--quiet"]);
    let _pushed: String = real_git(runner, &target, &push_arguments, None).await?;
    return Ok(());
}
