/**
 Starts the run of the push checks a release needs when no run of `main` will test its commit, and removes what that
 took: a branch at the released commit, because a manual run takes a branch or a tag and no commit. Its own branch gives
 the run a concurrency group of its own, so it waits for no run of `main` and replaces none.

 The job's own token creates and removes the branch with `contents: write`, also at a commit whose workflow files differ
 from the default branch's (probed on 2026-12-25, run 51757797934), and starts the run with `actions: write`.

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

import { join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';

import { SelectionError, } from './ci-push-checks-error.ts';
import { say, } from './github-actions-step-support.ts';
import type {
  ProgramRun,
  ProgramRunner,
} from './ci-push-checks-types.ts';
import type { Suite, } from './product-release-proof-needs.ts';
import {
  manualRunsAt,
  PROOF_WORKFLOW,
} from './product-release-proof-runs.ts';

/**
 The file in the runner's temporary folder that names the branch an attempt is about to make, written before the branch is
 asked for, so that the cleanup step asks the API nothing when the attempt made none. A file outlives a step that was
 cancelled.
 */
const MADE_BRANCH_FILE = 'release-proof-branch';

/**
 Where that file stands.

 @param runnerTemp - the runner's temporary folder

 @returns the file's path

 @example
 ```ts
 madeBranchFileOf('/runner/temp'); // '/runner/temp/release-proof-branch'
 ```
 */
export function madeBranchFileOf(runnerTemp: string,): string {
  return join(
    runnerTemp,
    MADE_BRANCH_FILE,
  );
}

/**
 What every branch this makes starts with.
 */
const PROOF_REF_PREFIX = 'release-proof/';

/**
 What GitHub says to a removal of a branch that is not there.
 */
const NO_SUCH_REF = 'Reference does not exist';

/**
 How long a dispatch is tried again after, when the API does not know the new branch yet, in milliseconds.
 */
const DISPATCH_AGAIN_MS = 2_000;

/**
 What the branches of one product's release start with, which tells its own runs apart from any other manual run.

 @param productId - the product

 @returns the prefix

 @example
 ```ts
 proofRefPrefixOf('ide'); // 'release-proof/ide/'
 ```
 */
export function proofRefPrefixOf(productId: string,): string {
  return `${PROOF_REF_PREFIX}${productId}/`;
}

/**
 The branch one attempt of a release job makes. A leftover of an earlier attempt has another name, so it is in nobody's
 way.

 @param productId - the product

 @param runId - the release run

 @param attempt - which attempt of it

 @returns the branch

 @example
 ```ts
 proofRefOf({ productId: 'ide', runId: '1', attempt: '2' }); // 'release-proof/ide/1-2'
 ```
 */
export function proofRefOf({
  productId,
  runId,
  attempt,
}: {
  readonly productId: string;
  readonly runId: string;
  readonly attempt: string;
},): string {
  return `${proofRefPrefixOf(productId,)}${runId}-${attempt}`;
}

/**
 Asks the API to change something.

 @param runner - the program every call goes through

 @param method - the HTTP method

 @param path - what is changed

 @param fields - the request's fields, each as `name=value`

 @returns what the program answered

 @example
 ```ts
 await apiChange({ runner, method: 'DELETE', path: 'repos/o/n/git/refs/heads/x', fields: [] });
 ```
 */
async function apiChange({
  runner,
  method,
  path,
  fields,
}: {
  readonly runner: ProgramRunner;
  readonly method: string;
  readonly path: string;
  readonly fields: readonly string[];
},): Promise<ProgramRun> {
  return await runner({
    program: 'gh',
    args: [
      'api',
      '--method',
      method,
      path,
      ...fields.flatMap(function asField(field: string,): readonly string[] {
        return [
          '--raw-field',
          field,
        ];
      },),
    ],
  },);
}

/**
 The same, for a change that has to happen.

 @param runner - the program every call goes through

 @param method - the HTTP method

 @param path - what is changed

 @param fields - the request's fields

 @throws {@link SelectionError} when the API refuses

 @example
 ```ts
 await requireApiChange({ runner, method: 'POST', path: 'repos/o/n/git/refs', fields: ['ref=refs/heads/x', 'sha=abc'] });
 ```
 */
async function requireApiChange({
  runner,
  method,
  path,
  fields,
  refusedMeans = '',
}: {
  readonly runner: ProgramRunner;
  readonly method: string;
  readonly path: string;
  readonly fields: readonly string[];
  /**
   What a refusal means for the release, told after the API's answer.
   */
  readonly refusedMeans?: string;
},): Promise<void> {
  /**
   What the API answered.
   */
  const answer = await apiChange({
    runner,
    method,
    path,
    fields,
  },);
  if (answer.code !== 0)
    throw new SelectionError(`${method} ${path} was refused: ${answer.stderr} ${answer.stdout}${refusedMeans}`,);
}

/**
 Starts one run of the push checks at the released commit, for the suites no run passed: the checks that run them, and
 the crates among them, on a branch made for it.

 @param runner - the program every call goes through

 @param repository - the repository

 @param ref - the branch to make

 @param commit - the released commit

 @param suites - the suites no run passed

 @param attempts - how many times the start may be tried

 @throws {@link SelectionError} when the branch or the run is refused

 @example
 ```ts
 await startProofRun({ runner, repository: 'o/n', ref: 'release-proof/ide/1-1', commit, suites, attempts: 3 });
 ```
 */
export async function startProofRun({
  runner,
  repository,
  ref,
  commit,
  suites,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly ref: string;
  readonly commit: string;
  readonly suites: readonly Suite[];
  readonly attempts: number;
},): Promise<void> {
  /**
   The checks that run the suites, each once.
   */
  const checks = [...new Set(suites.map(function checkOfSuite({ checkId, }: Suite,): string {
    return checkId;
  },),),];
  /**
   The crates among the suites, which the run is narrowed to.
   */
  const packages = suites
    .map(function folderOfSuite({ folder, }: Suite,): string {
      return folder;
    },)
    .filter(function isCrate(folder: string,): boolean {
      return folder !== '';
    },);
  await requireApiChange({
    runner,
    method: 'POST',
    path: `repos/${repository}/git/refs`,
    fields: [
      `ref=refs/heads/${ref}`,
      `sha=${commit}`,
    ],
    refusedMeans: ` So the branch ${ref} at ${commit}, on which the missing tests would run, was not made, and nothing `
      + 'is released. GitHub has refused a job\'s token new refs at some commits, tags too, and publishing such a '
      + 'commit would be refused as well: release a newer commit of main '
      + '(doc/decision/a-product-release-takes-a-commit-the-push-checks-passed.md).',
  },);
  /**
   The start of the run.
   */
  const start = {
    runner,
    method: 'POST',
    path: `repos/${repository}/actions/workflows/${PROOF_WORKFLOW}/dispatches`,
    fields: [
      `ref=${ref}`,
      `inputs[checks]=${checks.join(' ',)}`,
      `inputs[packages]=${packages.join(' ',)}`,
    ],
  } as const;
  /* oxlint-disable eslint/no-await-in-loop -- each try follows the one before it. */
  for (let attempt = 1; attempt < attempts; attempt += 1) {
    /**
     What this try was answered.
     */
    const answer = await apiChange(start,);
    if (answer.code === 0)
      return;
    await wait(DISPATCH_AGAIN_MS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  await requireApiChange(start,);
}

/**
 Ends the runs on a branch that are still under way. What cannot be listed or cancelled is said and left: a run that just
 ended refuses a cancel, and none of this may keep the branch.

 @param runner - the program every call goes through

 @param repository - the repository

 @param ref - the branch

 @param commit - the released commit

 @param attempts - how many times one read may be tried

 @example
 ```ts
 await endRunsOn({ runner, repository: 'o/n', ref: 'release-proof/ide/1-1', commit, attempts: 3 });
 ```
 */
async function endRunsOn({
  runner,
  repository,
  ref,
  commit,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly ref: string;
  readonly commit: string;
  readonly attempts: number;
},): Promise<void> {
  try {
    /**
     The runs on the branch that are still under way.
     */
    const running = (await manualRunsAt({
      runner,
      repository,
      commit,
      attempts,
    },))
      .filter(function isUnderWay(run,): boolean {
        return (run.headBranch === ref) && (run.status !== 'completed');
      },);
    await Promise.all(running.map(async function end(run,): Promise<void> {
      await requireApiChange({
        runner,
        method: 'POST',
        path: `repos/${repository}/actions/runs/${String(run.id,)}/cancel`,
        fields: [],
      },);
    },),);
  }
  catch (error) {
    if (!(error instanceof SelectionError))
      throw error;
    say(`A run on ${ref} could not be ended and ends by itself: ${error.message}`,);
  }
}

/**
 Removes the branch one attempt of a release job made, when it made one, and first ends the run on it when the release
 itself was cancelled.

 @param runner - the program every call goes through

 @param repository - the repository

 @param ref - the branch

 @param commit - the released commit

 @param cancel - whether to end a run that is still under way

 @param attempts - how many times one read may be tried

 A run that cannot be listed or cancelled is said and does not keep the branch: it ends by itself.

 @throws {@link SelectionError} when the branch is there and cannot be removed

 @example
 ```ts
 await removeProofRef({ runner, repository: 'o/n', ref: 'release-proof/ide/1-1', commit, cancel: false, attempts: 3 });
 ```
 */
export async function removeProofRef({
  runner,
  repository,
  ref,
  commit,
  cancel,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly ref: string;
  readonly commit: string;
  readonly cancel: boolean;
  readonly attempts: number;
},): Promise<void> {
  if (cancel) {
    await endRunsOn({
      runner,
      repository,
      ref,
      commit,
      attempts,
    },);
  }
  /**
   What the removal answered.
   */
  const answer = await apiChange({
    runner,
    method: 'DELETE',
    path: `repos/${repository}/git/refs/heads/${ref}`,
    fields: [],
  },);
  if ((answer.code !== 0) && (!`${answer.stderr} ${answer.stdout}`.includes(NO_SUCH_REF,)))
    throw new SelectionError(`the branch ${ref} could not be removed: ${answer.stderr
      .trim()}`,);
}
