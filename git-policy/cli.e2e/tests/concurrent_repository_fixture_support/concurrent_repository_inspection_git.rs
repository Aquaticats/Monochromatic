//! What:
//!  Real-Git query helpers for the captured repository fact document.
//! Why:
//!  Status,
//!  refs,
//!  upstream,
//!  seed message,
//!  directory reports and worktree listing come from real Git in both implementations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // requireGit queries from the capture driver
//! ```

/// Import the disposable command harness.
/// What:
///     `DisposableCommandHarness` implements the production command runner trait.
/// Why:
///     Every inspection query runs through the same runner boundary as setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DisposableCommandHarness } from './disposable-command-harness.ts';
/// ```
use super::concurrent_repository_command_harness::DisposableCommandHarness;

/// Import text normalization for root-carrying answers.
/// What:
///     `normalize_text` replaces the disposable root with `<root>`.
/// Why:
///     Path facts and worktree lines carry the scenario root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalizeText } from './fixture-documents.ts';
/// ```
use super::concurrent_repository_fixture_documents::normalize_text;

/// Import the JSON text value helper.
/// What:
///     `text_value` wraps a captured string in a JSON value.
/// Why:
///     Git answers are inserted into the fact object as JSON strings or arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(answer)
/// ```
use super::concurrent_repository_inspection_files::text_value;

/// Import the repository record.
/// What:
///     `ScenarioRepository` supplies real Git path,
///     environment and worktree paths.
/// Why:
///     Query helpers never read host Git configuration or paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_model::ScenarioRepository;

/// Import production real-Git execution.
/// What:
///     `RealGitTarget`,
/// `git_arguments` and `real_git` issue exact Git queries.
/// Why:
///     Inspection uses the same command semantics as fixture setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit } from './real-git-fixture.ts';
/// ```
use git_policy_cli_e2e::concurrent_repository_real_git::{
    RealGitTarget,
    git_arguments,
    real_git,
};

/// Import borrowed and owned path types.
/// What:
///     `Path` borrows query working directories and `PathBuf` owns the main repository path.
/// Why:
///     Queries run in the scenario worktree,
///     main repository or bare remote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import JSON object and value types.
/// What:
///     `Map` and `Value` form the Git facts object merged into the fact document.
/// Why:
///     Each captured fact key is an entry of one JSON object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { status, branchRefs, ... };
/// ```
use serde_json::{
    Map,
    Value,
};

/// What:
///  Ask real Git one question and return its standard output.
/// Why:
///  Captured Git facts come from real Git in the scenario's real environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// requireGit(args, cwd, repository.realEnv)
/// ```
pub async fn git_answer(
    harness: &DisposableCommandHarness,
    repository: &ScenarioRepository,
    words: &[&str],
    cwd: &Path,
) -> String {
    let target: RealGitTarget<'_> = RealGitTarget {
        real_git: repository.real_git.as_path(),
        real_env: &repository.real_env,
        worktree: cwd,
    };
    let args: Vec<String> = git_arguments(words);
    return real_git(harness, &target, &args, None)
        .await
        .expect("the inspection Git command succeeds");
}

/// What:
///  Collect every captured Git fact for one ready repository.
/// Why:
///  Status,
///  refs,
///  upstream,
///  seed message,
///  directory reports and worktree list are compared in one object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { status, branchRefs, remoteRefs, upstream, ... };
/// ```
pub async fn git_facts(
    harness: &DisposableCommandHarness,
    repository: &ScenarioRepository,
    root: &Path,
) -> Map<String, Value> {
    let main_directory: PathBuf = root.join("repo");
    // What: query the worktree status in porcelain branch form.
    // Why:  the captured status pins the checked-out branch and upstream line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = requireGit(['status', '--porcelain=v1', '-b', '--untracked-files=all'], worktree, env);
    // ```
    let status: String = git_answer(
        harness,
        repository,
        &["status", "--porcelain=v1", "-b", "--untracked-files=all"],
        &repository.worktree,
    )
    .await;
    // What: list branch reference names in the main repository.
    // Why:  commit IDs vary,
    //       so the capture records ref names only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const branchRefs = requireGit(['for-each-ref', '--format=%(refname)'], join(root, 'repo'), env).split('\n').filter(Boolean);
    // ```
    let branch_text: String = git_answer(
        harness,
        repository,
        &["for-each-ref", "--format=%(refname)"],
        &main_directory,
    )
    .await;
    let branch_refs: Vec<Value> = branch_text
        .lines()
        .filter(|line| return !line.is_empty())
        .map(|line| return text_value(line))
        .collect();
    // What: list reference names in the bare remote.
    // Why:  the seed push must land main and the linked push must add work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const remoteRefs = requireGit(['for-each-ref', '--format=%(refname)'], remote, env).split('\n').filter(Boolean);
    // ```
    let remote_text: String = git_answer(
        harness,
        repository,
        &["for-each-ref", "--format=%(refname)"],
        &repository.remote,
    )
    .await;
    let remote_refs: Vec<Value> = remote_text
        .lines()
        .filter(|line| return !line.is_empty())
        .map(|line| return text_value(line))
        .collect();
    // What: read the upstream branch and seed commit message and count.
    // Why:  these pin the checked-out branch and one seed commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const upstream = requireGit(['rev-parse', '--abbrev-ref', '--symbolic-full-name', '@{u}'], worktree, env).trim();
    // ```
    let upstream: String = git_answer(
        harness,
        repository,
        &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"],
        &repository.worktree,
    )
    .await
    .trim()
    .to_owned();
    let head_message: String = git_answer(
        harness,
        repository,
        &["log", "-1", "--format=%s"],
        &repository.worktree,
    )
    .await
    .trim()
    .to_owned();
    let commit_count: String = git_answer(
        harness,
        repository,
        &["rev-list", "--count", "HEAD"],
        &repository.worktree,
    )
    .await
    .trim()
    .to_owned();
    // What: read Git's reported own directory,
    //       common directory and worktree top level.
    // Why:  main and linked variants must report the captured directory shapes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gitDirReported = normalizeText(requireGit(['rev-parse', '--git-dir'], worktree, env).trim(), root);
    // ```
    let git_dir_reported: String = normalize_text(
        git_answer(
            harness,
            repository,
            &["rev-parse", "--git-dir"],
            &repository.worktree,
        )
        .await
        .trim(),
        root,
    );
    let common_dir_reported: String = normalize_text(
        git_answer(
            harness,
            repository,
            &["rev-parse", "--git-common-dir"],
            &repository.worktree,
        )
        .await
        .trim(),
        root,
    );
    let top_level_reported: String = normalize_text(
        git_answer(
            harness,
            repository,
            &["rev-parse", "--show-toplevel"],
            &repository.worktree,
        )
        .await
        .trim(),
        root,
    );
    // What: list every Git worktree line normalized under the root.
    // Why:  linked scenarios must keep exactly the main and linked worktrees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktreeCount = requireGit(['worktree', 'list', '--porcelain'], join(root, 'repo'), env).split('\n').filter((line) => line.startsWith('worktree ')).map((line) => normalizeText(line, root));
    // ```
    let worktree_text: String = git_answer(
        harness,
        repository,
        &["worktree", "list", "--porcelain"],
        &main_directory,
    )
    .await;
    let worktree_lines: Vec<Value> = worktree_text
        .lines()
        .filter(|line| return line.starts_with("worktree "))
        .map(|line| return text_value(&normalize_text(line, root)))
        .collect();
    // What: assemble the ten Git fact entries under their captured names.
    // Why:  the caller merges these into the top-level fact document.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { status, branchRefs, remoteRefs, upstream, headMessage, commitCount, gitDirReported, commonDirReported, topLevelReported, worktreeCount };
    // ```
    let mut facts: Map<String, Value> = Map::new();
    facts.insert("status".to_owned(), text_value(&status));
    facts.insert("branchRefs".to_owned(), Value::Array(branch_refs));
    facts.insert("remoteRefs".to_owned(), Value::Array(remote_refs));
    facts.insert("upstream".to_owned(), text_value(&upstream));
    facts.insert("headMessage".to_owned(), text_value(&head_message));
    facts.insert("commitCount".to_owned(), text_value(&commit_count));
    facts.insert("gitDirReported".to_owned(), text_value(&git_dir_reported));
    facts.insert(
        "commonDirReported".to_owned(),
        text_value(&common_dir_reported),
    );
    facts.insert(
        "topLevelReported".to_owned(),
        text_value(&top_level_reported),
    );
    facts.insert("worktreeCount".to_owned(), Value::Array(worktree_lines));
    return facts;
}
