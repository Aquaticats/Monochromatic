//! What:
//!  Real-Git reads of kept references,
//!  pruning records,
//!  branch reachability and recovered commit subjects.
//! Why:
//!  A service-kill scenario reads its repository through the real Git executable
//!  and supplies the results to the pure judgement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './scenario-kept-reference-fixture.ts'
//! ```

/// Import the sorted set type for reachable commits.
/// What:
///     `BTreeSet` stores unique strings in sorted order and is a sibling of `HashSet` and `Vec`.
/// Why:
///     Reachability is a set membership check and stable order serves fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reachable: Set<string> = new Set();
/// ```
use std::collections::BTreeSet;

/// Import the real-Git runner boundary and target record.
/// What:
///     `GitReadTarget` names the worktree,
///     real Git path and environment,
///     `RunningRealGit` runs one command and `checked_stdout` requires exit zero.
/// Why:
///     The read helpers accept the existing runner seam instead of owning process control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realGit, runProcess } from './repository-fixture.ts';
/// ```
use crate::concurrent_git_read_target::{
    GitReadTarget,
    RunningRealGit,
    checked_stdout,
    process_outcome,
};

/// Import the ready scenario repository record.
/// What:
///     `ScenarioRepository` holds the worktree,
///     common directory,
///     real Git path and real environment these reads need.
/// Why:
///     The live scenario repository is the one repository type workloads already hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-model-fixture.ts';
/// ```
use crate::concurrent_repository_model::ScenarioRepository;

/// Import the existing exact Git-argument builder.
/// What:
///     `git_arguments` turns short string words into an owned Git argument vector.
/// Why:
///     Commands carry exact argument vectors and reusable literals stay short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['log', '-1', '--format=%s', object];
/// ```
use crate::concurrent_repository_real_git::git_arguments;

/// Import the existing optional file reader.
/// What:
///     `read_optional_text` returns empty text for a missing file and rejects other errors.
/// Why:
///     The pruned kept-reference log is absent until a pruning pass writes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readOptionalText(path)
/// ```
use crate::concurrent_process_markers::read_optional_text;

/// Import the wrapper's JavaScript whitespace trim helper.
/// What:
///     `trim_javascript` removes the whitespace ECMAScript `trim` removes.
/// Why:
///     Commit subjects and Git stderr trim exactly as the TypeScript reader trims them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stdout.trim(); stderr.trim();
/// ```
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript;

/// Import the pruning log name constant.
/// What:
///     `PRUNED_KEPT_REFERENCE_LOG_NAME` names the pruning log file in the common Git directory.
/// Why:
///     The log reader uses the same constant the judgement and fixture corpus record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PRUNED_KEPT_REFERENCE_LOG_NAME } from './scenario-kept-reference-fixture.ts';
/// ```
use crate::scenario_kept_evidence_constants::PRUNED_KEPT_REFERENCE_LOG_NAME;

/// Import the pruned-log parser and recovery-line reader.
/// What:
///     `parse_pruned_kept_references` parses log text and
///     `recovered_kept_reference_identities` reads service keep lines.
/// Why:
///     These read helpers compose the pure parsers with repository access.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseKeptRecoveryLog, parsePrunedKeptReferences } from './scenario-kept-reference-fixture.ts';
/// ```
use crate::scenario_kept_evidence_pruned_log::parse_pruned_kept_references;
/// What:
///  `recovered_kept_reference_identities` reads the service's recovery log text and
///  answers the kept reference identities it names.
///  Its sibling `parse_pruned_kept_references` above parses the pruning log instead.
/// Why:
///  the read helpers below call it to list the kept references the service recovered,
///  beside the ones it pruned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { recoveredKeptReferenceIdentities } from './scenario-kept-evidence-recovery-log.ts';
/// ```
use crate::scenario_kept_evidence_recovery_log::recovered_kept_reference_identities;

/// Import the record types these read helpers return.
/// What:
///     `KeptReferenceRead`,
/// `PrunedKeptReference`,
///     `RecoveredKeptIdentityInput` and `SideReference` describe inputs and results.
/// Why:
///     The public functions return the shared typed records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeptReferenceRead, PrunedKeptReference, RecoveredKeptIdentityInput, SideReference } from './scenario-kept-reference-fixture.ts';
/// ```
use crate::scenario_kept_evidence_types::{
    KeptReferenceRead,
    PrunedKeptReference,
    RecoveredKeptIdentityInput,
    SideReference,
};

/// What:
///  Build the real-Git read target from a ready scenario repository.
/// Why:
///  The existing real-Git runner takes a target carrying worktree,
///  executable and complete environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv }
/// ```
fn read_target(repository: &ScenarioRepository) -> GitReadTarget {
    // What: Clone the three borrowed repository fields into the target record.
    // Why: The runner trait borrows a target for the whole async call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv };
    // ```
    return GitReadTarget {
        worktree: repository.worktree.clone(),
        real_git: repository.real_git.clone(),
        real_env: repository.real_env.clone(),
    };
}

/// What:
///  The references of one namespace in the scenario's repository,
///  as `name object` pairs.
/// Why:
///  The scenario lists scratch and kept references through real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sideRefs({ context: { repository }, namespace }): Promise<readonly SideReference[]>
/// ```
pub async fn side_refs<R: RunningRealGit + ?Sized>(
    runner: &R,
    repository: &ScenarioRepository,
    namespace: &str,
) -> Result<Vec<SideReference>, String> {
    // What: Build the target for this repository.
    // Why: The command runs real Git in the repository's worktree and environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv };
    // ```
    let target: GitReadTarget = read_target(repository);
    // What: Build the exact for-each-ref command with the name and object format.
    // Why: Each output line is one reference name and the object it names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['for-each-ref', '--format=%(refname) %(objectname)', namespace];
    // ```
    let args: Vec<String> = git_arguments(&[
        "for-each-ref",
        "--format=%(refname) %(objectname)",
        namespace,
    ]);
    // What: Run real Git and require exit zero.
    // Why: A failed listing rejects with the checked-command message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = await realGit({ repository, args });
    // ```
    let listed: String = checked_stdout(
        runner,
        &target,
        args.as_slice(),
        target.worktree.as_path(),
    )
    .await?;
    // What: Start an empty list of reference pairs.
    // Why: Each non-empty line becomes one pair in output order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refs: SideReference[] = [];
    // ```
    let mut refs: Vec<SideReference> = Vec::new();
    // What: Visit every line Git printed.
    // Why: A trailing newline produces an empty line to skip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of listed.split('\n')) { ... }
    // ```
    for line in listed.split('\n') {
        // What: Skip the empty line after a trailing newline.
        // Why: Empty output or a trailing newline is not a reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line === '') continue;
        // ```
        if line.is_empty() {
            continue;
        }
        // What: Split the line into its first two space-separated fields.
        // Why: The format prints one space between reference name and object ID.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [name = '', object = ''] = line.split(' ');
        // ```
        let mut fields = line.split(' ');
        // What: Read the reference name or empty text when absent.
        // Why: A malformed line still yields the same pair shape as TypeScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = fields.next() ?? '';
        // ```
        let name: &str = fields.next().unwrap_or_default();
        // What: Read the object ID or empty text when absent.
        // Why: The judge and fixtures expect a pair even for a shortened line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const object = fields.next() ?? '';
        // ```
        let object: &str = fields.next().unwrap_or_default();
        // What: Store the owned name and object pair.
        // Why: The output outlives the listed string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // refs.push([name, object]);
        // ```
        refs.push((name.to_owned(), object.to_owned()));
    }
    // What: Return the listed reference pairs.
    // Why: Callers inspect scratch leftovers or read kept reference commits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return refs;
    // ```
    return Ok(refs);
}

/// What:
///  Read one kept reference's commit subject,
///  or why that commit cannot be read.
/// Why:
///  Judgement requires a readable subject and reports an unreadable object's error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readKeptReference({ context: { repository }, name, object }): Promise<KeptReferenceRead>
/// ```
pub async fn read_kept_reference<R: RunningRealGit + ?Sized>(
    runner: &R,
    repository: &ScenarioRepository,
    name: &str,
    object: &str,
) -> Result<KeptReferenceRead, String> {
    // What: Build the target for this repository.
    // Why: Git log runs in the repository worktree with its complete environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv };
    // ```
    let target: GitReadTarget = read_target(repository);
    // What: Build the exact git log command that prints one commit subject.
    // Why: The subject carries the agent token the judge checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['log', '-1', '--format=%s', object];
    // ```
    let args: Vec<String> = git_arguments(&["log", "-1", "--format=%s", object]);
    // What: Run git log and keep its outcome without requiring exit zero.
    // Why: A missing or unreadable object becomes an unreadable kept reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await runProcess({ command: repository.realGit, args, cwd: repository.worktree, env: repository.realEnv });
    // ```
    let outcome: crate::concurrent_report_ledger_model::ProcessOutcome = process_outcome(
        runner,
        &target,
        args.as_slice(),
        target.worktree.as_path(),
    )
    .await?;
    // What: Return the trimmed subject when Git exited zero.
    // Why: A readable kept reference carries its subject and no unreadable text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.exitCode === 0) return { name, object, subject: outcome.stdout.trim() };
    // ```
    if outcome.exit_code == 0.0 {
        let subject: String = trim_javascript(outcome.stdout.as_str()).to_owned();
        return Ok(KeptReferenceRead {
            name: name.to_owned(),
            object: object.to_owned(),
            subject: Some(subject),
            unreadable: None,
        });
    }
    // What: Trim Git's standard error for the unreadable explanation.
    // Why: The detail uses the trimmed stderr when Git printed one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stderr = outcome.stderr.trim();
    // ```
    let stderr_text: &str = trim_javascript(outcome.stderr.as_str());
    // What: Use trimmed stderr or the exit-code fallback when stderr is empty.
    // Why: Some failures print no diagnostic and still need a reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unreadable = stderr || `git log exited ${String(outcome.exitCode)}`;
    // ```
    let unreadable: String = if stderr_text.is_empty() {
        format!("git log exited {}", outcome.exit_code)
    } else {
        stderr_text.to_owned()
    };
    // What: Return the kept reference with its unreadable reason.
    // Why: The judge reports this reason when the subject cannot be read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name, object, unreadable };
    // ```
    return Ok(KeptReferenceRead {
        name: name.to_owned(),
        object: object.to_owned(),
        subject: None,
        unreadable: Some(unreadable),
    });
}

/// What:
///  Read the pruned kept reference log of the scenario repository.
/// Why:
///  Pruning records account for kept references removed once a branch reached them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readPrunedKeptReferences(context): Promise<readonly PrunedKeptReference[]>
/// ```
pub fn read_pruned_kept_references(
    repository: &ScenarioRepository,
) -> Result<Vec<PrunedKeptReference>, String> {
    // What: Join the common Git directory and the pruning log file name.
    // Why: The wrapper writes the log inside the common Git directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(repository.commonDir, PRUNED_KEPT_REFERENCE_LOG_NAME);
    // ```
    let path = repository
        .common_dir
        .join(PRUNED_KEPT_REFERENCE_LOG_NAME);
    // What: Read the log text or empty text when no pass wrote one.
    // Why: An absent log means no kept reference was pruned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = await readOptionalText(path);
    // ```
    let text: String = read_optional_text(path.as_path())?;
    // What: Parse the log's JSON lines and return the pruning records.
    // Why: Malformed lines reject through the shared parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parsePrunedKeptReferences(text);
    // ```
    return parse_pruned_kept_references(text.as_str());
}

/// What:
///  Commit IDs reachable from any local branch,
///  remote-tracking reference or tag of the scenario repository.
/// Why:
///  A reached-a-branch pruning record is accepted only for a reachable commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function branchReachableCommits(context): Promise<ReadonlySet<string>>
/// ```
pub async fn branch_reachable_commits<R: RunningRealGit + ?Sized>(
    runner: &R,
    repository: &ScenarioRepository,
) -> Result<BTreeSet<String>, String> {
    // What: Build the real-Git target for this repository.
    // Why: The rev-list command reads the repository's refs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = { worktree: repository.worktree, realGit: repository.realGit, realEnv: repository.realEnv };
    // ```
    let target: GitReadTarget = read_target(repository);
    // What: Build the exact rev-list query over branches,
    //  remotes and tags.
    // Why: A pruning record must be backed by one of those three reference kinds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const args = ['rev-list', '--branches', '--remotes', '--tags'];
    // ```
    let args: Vec<String> = git_arguments(&["rev-list", "--branches", "--remotes", "--tags"]);
    // What: Run the query and require exit zero.
    // Why: A failed read rejects instead of reporting an empty reachable set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listed = await realGit({ repository, args });
    // ```
    let listed: String = checked_stdout(
        runner,
        &target,
        args.as_slice(),
        target.worktree.as_path(),
    )
    .await?;
    // What: Start an empty set of reachable commit IDs.
    // Why: Membership checks decide whether a pruning record is supported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reachable: Set<string> = new Set();
    // ```
    let mut reachable: BTreeSet<String> = BTreeSet::new();
    // What: Insert every non-empty line Git printed.
    // Why: `rev-list` prints one commit ID per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of listed.split('\n')) if (line !== '') reachable.add(line);
    // ```
    for line in listed.split('\n') {
        if !line.is_empty() {
            reachable.insert(line.to_owned());
        }
    }
    // What: Return the reachable commit set.
    // Why: The judge receives it beside the final kept references.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return reachable;
    // ```
    return Ok(reachable);
}

/// What:
///  The kept commits the recovery wrote,
///  read from the service's keep lines and their commit objects.
/// Why:
///  A kill before the branch move must leave a readable kept commit named by the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function recoveredKeptReferences({ context, beforeTheBranchMoved, serviceLog }): Promise<readonly KeptReferenceRead[]>
/// ```
pub async fn recovered_kept_references<R: RunningRealGit + ?Sized>(
    runner: &R,
    repository: &ScenarioRepository,
    before_the_branch_moved: bool,
    service_log: &str,
) -> Result<Vec<KeptReferenceRead>, String> {
    // What: Read the recovered reference pairs from the service log.
    // Why: A kill after the branch move yields no pairs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const identities = recoveredKeptReferenceIdentities({ beforeTheBranchMoved, serviceLog });
    // ```
    let identities: Vec<SideReference> = recovered_kept_reference_identities(
        &RecoveredKeptIdentityInput {
            before_the_branch_moved,
            service_log: service_log.to_owned(),
        },
    );
    // What: Start an empty list of kept reference reads.
    // Why: Reads keep the order the service named them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reads: KeptReferenceRead[] = [];
    // ```
    let mut reads: Vec<KeptReferenceRead> = Vec::new();
    // What: Read each named commit object in order.
    // Why: Each pair becomes a readable subject or an unreadable explanation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, object] of identities) reads.push(await readKeptReference({ context, name, object }));
    // ```
    for (name, object) in identities {
        // What: Read one commit subject through the real-Git runner.
        // Why: The judgement needs the subject text for the token check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await readKeptReference({ context, name, object })
        // ```
        let read: KeptReferenceRead = read_kept_reference(
            runner,
            repository,
            name.as_str(),
            object.as_str(),
        )
        .await?;
        reads.push(read);
    }
    // What: Return the recovered reference reads.
    // Why: The caller passes them to the kept-reference judgement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return reads;
    // ```
    return Ok(reads);
}
