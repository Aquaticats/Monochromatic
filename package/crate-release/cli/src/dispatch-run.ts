import {
  failureExitCode,
  ghProgram,
  originRemote,
  releaseWorkflow,
} from './constants.ts';
import {
  passesGate,
  printLines,
  resolveCommit,
} from './dispatch-gate.ts';
import type { DispatchOptions } from './dispatch-options.ts';
import { formatCommandLine } from './command-line.ts';
import { CrateReleaseError } from './error.ts';
import { fetchOriginBranch } from './origin-branch-fetch.ts';
import {
  checkOriginContainment,
  refusalLines,
} from './origin-containment.ts';
import { prepareReleaseBranches } from './release-branches-prepare.ts';
import {
  assertReleasable,
  type ReleaseSubject,
} from './release-guard.ts';
import { findRunAddress } from './run-results.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import { buildReleaseDispatchArguments } from './service-arguments.ts';

/**
 Runs one program call to completion and reports how it ended.
 */
export type DispatchRunner = (call: ProgramCall) => Promise<ProgramResult>;

/**
 The repository `gh` works on in the checkout, when none was named.

 @param options - validated dispatch options

 @param run - runs a program call

 @returns `owner/name`

 @throws CrateReleaseError when `gh` cannot say
 */
async function repositoryOf({
  options,
  run,
}: {
  readonly options: DispatchOptions;
  readonly run: DispatchRunner;
}): Promise<string> {
  if (options.repo !== undefined)
    return options.repo;
  /**
   How `gh` ended.
   */
  const result = await run({
    program: ghProgram,
    args: [
      'repo',
      'view',
      '--json=nameWithOwner',
      '--jq=.nameWithOwner',
    ],
    cwd: options.root,
  });
  if (result.status !== 0)
    throw new CrateReleaseError(`gh could not say which repository this checkout belongs to: ${result.stderr
      .trim()}. Name it with --repo.`);
  return result.stdout
    .trim();
}

/**
 Start the release workflow for a crate and report where its run is.

 A release publishes one commit: the one `--commit` names, or else the head of origin's default branch at this moment.
 It has to be on that branch. Without `--commit` the dispatch is refused when the local default branch holds commits
 origin lacks, because the person means what the checkout shows; a named commit is released whatever the local branch
 holds. What the default branch gains after this changes nothing about the release.

 In order: the checks that cost little (the commit, the version, the manifests), then the crate's own gate when its
 registry entry names one, then the release branch at the commit, made here with the token of the person, and the start
 of the workflow. The workflow does the bump, the check, the dry run, the signed commit on the branch and the publish
 start, and the publish run merges the bump into the default branch. A refusal by `gh` is shown as `gh` wrote it, with
 the call that made it, so the person sees the cause.

 @param options - validated dispatch options

 @param generation - generation of the release steps this checkout holds

 @param run - runs a program call and reports its status and output

 @param runGate - runs the gate; the caller passes a runner that streams when it can

 @param assertSource - refuses a commit whose manifests cannot be released, reading them as the commit holds them

 @param print - prints one line

 @returns zero when the workflow was started, the failure status when origin lacks local commits, the check could not
 finish, the checkout holds no such commit, the crate's release gate did not pass, or `gh` refused

 @throws CrateReleaseError when the commit or the version cannot be released, or a branch cannot be made

 @example
 ```ts
 await dispatchRelease({ options, generation: 1, run, print: console.log });
 ```
 */
export async function dispatchRelease({
  options,
  generation,
  run,
  runGate = run,
  assertSource,
  print,
}: {
  readonly options: DispatchOptions;
  readonly generation: number;
  readonly run: DispatchRunner;
  /**
   Runs the crate's gate with the caller's own streams when the caller can stream, so an hour of controls stays visible
   while it runs; the captured output is then empty and nothing is printed twice.
   */
  readonly runGate?: DispatchRunner;
  readonly assertSource?: (commit: string) => Promise<void>;
  readonly print: (line: string) => void;
}): Promise<number> {
  // The workflow releases a commit of origin, and a published crate version can never be taken back, so nothing is
  // dispatched until origin's branch is fetched, and, for a release of its head, until it is known to hold every local
  // commit of that branch.
  /**
   How origin's branch stands, or why that is unknown.
   */
  const origin = (options.commit === undefined) && (options.ref === undefined)
    ? await checkOriginContainment({
      root: options.root,
      run,
      print,
    })
    : await fetchOriginBranch({
      root: options.root,
      ...(options.ref === undefined ? {} : { branch: options.ref }),
      run,
      print,
    });
  if (origin.kind !== 'contained') {
    for (const line of refusalLines(origin))
      print(line);
    return failureExitCode;
  }
  /**
   The head of the branch the release is dispatched on.
   */
  const branchHead = await resolveCommit({
    root: options.root,
    revision: `refs/remotes/${originRemote}/${origin.branch}`,
    run,
  });
  /**
   The commit released, fixed now.
   */
  const commit = options.commit === undefined
    ? branchHead
    : await resolveCommit({
      root: options.root,
      revision: options.commit,
      run,
    });
  if ((branchHead === '') || (commit === '')) {
    print(`REFUSED ${releaseWorkflow} was not started: this checkout holds no commit ${commit === '' ? String(options.commit) : `${originRemote}/${origin.branch}`}. Fetch it, or name the commit by its full object name.`);
    return failureExitCode;
  }
  print(`releasing ${options.crate} ${options.to} from commit ${commit}`);
  /**
   What is being released.
   */
  const subject: ReleaseSubject = {
    root: options.root,
    repo: await repositoryOf({
      options,
      run,
    }),
    crate: options.crate,
    version: options.to,
    hasGithubRelease: options.hasGithubRelease,
  };
  await assertReleasable({
    subject,
    commit,
    branch: {
      name: origin.branch,
      head: branchHead,
    },
    generation,
    run,
  });
  await assertSource?.(commit);
  // The crate's own gate is the last refusal before anything is written: it is the expensive one, so every check that
  // costs little has already run.
  if (!(await passesGate({
    options,
    commit,
    run,
    runGate,
    print,
  })))
    return failureExitCode;
  // The branch is made here, with the person's own token, because GitHub refuses the token of a workflow job a new
  // branch at some commits whose workflow files differ from the default branch's.
  await prepareReleaseBranches({
    subject,
    commit,
    headCommit: branchHead,
    rehearsal: options.dryRun,
    run,
    print,
  });
  /**
   The call that starts the workflow.
   */
  const call: ProgramCall = {
    program: ghProgram,
    args: buildReleaseDispatchArguments({
      crate: options.crate,
      from: options.from,
      to: options.to,
      note: options.note,
      dryRun: options.dryRun,
      commit,
      ...(options.ref === undefined ? {} : { ref: options.ref }),
      ...(options.repo === undefined ? {} : { repo: options.repo }),
    }),
    cwd: options.root,
  };
  print(`$ ${formatCommandLine(call)}`);
  /**
   How `gh` ended.
   */
  const result = await run(call);
  printLines({
    text: result.stdout,
    print
  });
  printLines({
    text: result.stderr,
    print
  });
  if (result.status !== 0) {
    print(`FAILED ${releaseWorkflow} was not started (gh exited ${String(result.status)})`);
    return failureExitCode;
  }
  /**
   The address of the created run, when `gh` printed one.
   */
  const address = findRunAddress(result.stdout);
  /**
   What the run does, for the line that reports it.
   */
  const kind = options.dryRun ? 'RELEASE DRY RUN STARTED' : 'RELEASE STARTED';
  if (address.found)
    print(`${kind} ${address.value}`);
  else
    print(`${kind}, but ${address.reason} List it with: gh run list --workflow=${releaseWorkflow} --limit=1`);
  return 0;
}
