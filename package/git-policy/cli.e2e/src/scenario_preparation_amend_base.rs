//! What:
//!  Commits a token-free setup change with real Git for amend baselines.
//! Why:
//!  The TypeScript `commitAmendBase` writes synthesized bytes to a path,
//!  commits it with all config hooks disabled and pushes it,
//!  then returns the new commit ID.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const base = await commitAmendBase({ context, path: 'amend.txt' });
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::commit_helper_hook_program::hook_disable_arguments;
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
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;

/// What:
///  Commit one setup change with real Git so an amend has a token-free commit to replace.
/// Why:
///  Amend scenarios need a published commit that carries no attempt token,
///  and its commit ID is the base an amend is checked against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeWorktree({ ...context, path, bytes: synthesizeText({ random: context.random.fork('amend-base'), size: 300 }) });
/// await realGit({ repository, args: [...hookDisableArguments(ALL_HOOK_EVENTS), 'commit', '--quiet', '--no-verify', '--message', 'e2e amend base', '--', path] });
/// await realGit({ repository, args: ['push', '--quiet'] });
/// return (await realGit({ repository, args: ['rev-parse', 'HEAD'] })).trim();
/// ```
pub async fn commit_amend_base<R>(
    runner: &R,
    repository: &dyn ConcurrentWorkerRepository,
    ledger: &mut WorkloadLedger,
    random: &SeededRandom,
    path: &str,
) -> Result<String, String>
where
    R: RepositoryCommandRunner + ?Sized,
{
    let mut source: SeededRandom = random.fork("amend-base");
    let bytes: Vec<u8> = match synthesize_text(&mut source, 300.0) {
        Ok(value) => value,
        Err(error) => return Err(error.to_string()),
    };
    write_worktree(
        repository,
        ledger,
        path,
        Some(bytes.as_slice()),
    )
    .await?;
    let target: RealGitTarget<'_> = RealGitTarget {
        real_git: repository.real_git(),
        real_env: repository.real_environment(),
        worktree: repository.worktree(),
    };
    let mut commit_arguments: Vec<String> = hook_disable_arguments(&ALL_HOOK_EVENTS);
    commit_arguments.extend(git_arguments(&[
        "commit",
        "--quiet",
        "--no-verify",
        "--message",
        "e2e amend base",
        "--",
    ]));
    commit_arguments.push(String::from(path));
    let _committed: String = real_git(runner, &target, &commit_arguments, None).await?;
    let push_arguments: Vec<String> = git_arguments(&["push", "--quiet"]);
    let _pushed: String = real_git(runner, &target, &push_arguments, None).await?;
    let head_arguments: Vec<String> = git_arguments(&["rev-parse", "HEAD"]);
    let output: String = real_git(runner, &target, &head_arguments, None).await?;
    return Ok(trim_javascript(output.as_str()).to_owned());
}
