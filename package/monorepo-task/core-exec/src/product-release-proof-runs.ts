/**
 The runs of the push checks a release can take a proof from, read from the Actions API: the push runs of `main` and the
 runs started by hand or by a release.

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

import { readApi, } from './ci-push-checks-api-answer.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import { pushRunOfAnswer, } from './ci-push-checks-passed-packages-read.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

/**
 The workflow whose runs hold the records, as the API names it.
 */
export const PROOF_WORKFLOW = 'push-checks.yml';

/**
 How many runs one page of the API holds at most. Most push runs of `main` are replaced while they wait: 479 of the 500
 newest at 2026-12-25T02:28-05:00, and 100 of them covered as little as 94 minutes, less than a release may wait. So one
 page does not reach back to a run a release is waiting on.
 */
const RUNS_PER_PAGE = 100;

/**
 How many pages one look reads at most. The API lists no more than 1000 runs of a filtered list.
 */
const PAGES_AT_MOST = 10;

/**
 One run of the push checks.
 */
export type ProofRun = {
  /**
   Its identifier.
   */
  readonly id: number;
  /**
   The commit it tests.
   */
  readonly headSha: string;
  /**
   The branch or tag it was started on.
   */
  readonly headBranch: string;
  /**
   What the API says it is doing: `pending` while it waits behind another run of its group and may be replaced,
   `queued` or `in_progress` once it has its turn, `completed` when every job ended.
   */
  readonly status: string;
  /**
   Its page.
   */
  readonly url: string;
  /**
   When it was made, in milliseconds.
   */
  readonly createdAt: number;
  /**
   Whether it was started by hand or by a release, and so carries no record of what it did not look at.
   */
  readonly manual: boolean;
  /**
   Whether it is a push run that ended as cancelled. Most were replaced while they waited and hold no job; one that had
   started may hold records, a failure among them.
   */
  readonly endedCancelled: boolean;
};

/**
 One field of an API answer.

 @param value - the answer or a part of it

 @param key - the field's name

 @returns the field, or nothing for a value without it

 @example
 ```ts
 answerField({ value: { status: 'queued' }, key: 'status' }); // 'queued'
 ```
 */
function answerField({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): unknown {
  return ((typeof value) === 'object') && (value !== null) ? Reflect.get(
    value,
    key,
  ) : undefined;
}

/**
 One field of an API answer, as text.

 @param value - the answer or a part of it

 @param key - the field's name

 @returns the text

 @example
 ```ts
 answerText({ value: { status: 'queued' }, key: 'status' }); // 'queued'
 ```
 */
function answerText({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): string {
  return String(answerField({
    value,
    key,
  },),);
}

/**
 The fields of a run a proof reads, beside its number and commit.

 @param run - the run, as the API answers it

 @returns them

 @example
 ```ts
 fieldsOfRun({ status: 'queued', html_url: 'u', head_branch: 'main', created_at: '2000-01-01T00:00:00Z' });
 ```
 */
function fieldsOfRun(run: unknown,): Pick<ProofRun, 'createdAt' | 'headBranch' | 'status' | 'url'> {
  return {
    headBranch: answerText({
      value: run,
      key: 'head_branch',
    },),
    status: answerText({
      value: run,
      key: 'status',
    },),
    url: answerText({
      value: run,
      key: 'html_url',
    },),
    createdAt: Date.parse(answerText({
      value: run,
      key: 'created_at',
    },),),
  };
}

/**
 One page of a list of runs.

 @param runner - the program every read goes through

 @param repository - the repository the read is addressed to

 @param query - which runs, as the API's query says it

 @param attempts - how many times the read may be tried

 @returns the page's runs

 @throws {@link SelectionError} when the read fails or answers no list

 @example
 ```ts
 await runsPage({ runner, repository: 'owner/name', query: 'branch=main&event=push&page=1', attempts: 3 });
 ```
 */
async function runsPage({
  runner,
  repository,
  query,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly query: string;
  readonly attempts: number;
},): Promise<readonly unknown[]> {
  /**
   The list the answer holds.
   */
  const runs = answerField({
    value: await readApi({
      runner,
      path: `repos/${repository}/actions/workflows/${PROOF_WORKFLOW}/runs?per_page=${String(RUNS_PER_PAGE,)}&${query}`,
      attempts,
    },),
    key: 'workflow_runs',
  },);
  if (!Array.isArray(runs,))
    throw new SelectionError('the list of push checks runs is no list',);
  return runs as readonly unknown[];
}

/**
 The push runs of `main` that may have records, newest first, read back to the first page that reaches a run made before
 the released commit: every run that tested it or a later commit is on those pages.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param since - when the released commit was made, in milliseconds

 @param attempts - how many times one read may be tried

 @returns the runs, the cancelled ones marked

 @throws {@link SelectionError} when a read fails or answers something else

 @example
 ```ts
 await pushRunsSince({ runner, repository: 'owner/name', since: Date.now(), attempts: 3 });
 ```
 */
export async function pushRunsSince({
  runner,
  repository,
  since,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly since: number;
  readonly attempts: number;
},): Promise<readonly ProofRun[]> {
  /**
   Every run of the pages read.
   */
  const listed: unknown[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- whether there is a further page to read is known once this one is read. */
  for (let page = 1; page <= PAGES_AT_MOST; page += 1) {
    /**
     The page's runs.
     */
    const runs = await runsPage({
      runner,
      repository,
      query: `branch=main&event=push&page=${String(page,)}`,
      attempts,
    },);
    listed.push(...runs,);
    if ((runs.length < RUNS_PER_PAGE) || runs.some(function isOlder(run: unknown,): boolean {
      return fieldsOfRun(run,)
        .createdAt
        < since;
    },))
      break;
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return listed
    .map(function runOf(run: unknown,): ProofRun {
      return {
        // Checked to be a push run of the push checks on `main`.
        ...pushRunOfAnswer(run,),
        ...fieldsOfRun(run,),
        manual: false,
        endedCancelled: answerText({
          value: run,
          key: 'conclusion',
        },) === 'cancelled',
      };
    },);
}

/**
 The runs of the push checks started by hand or by a release at one commit.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param commit - the commit

 @param attempts - how many times one read may be tried

 @returns the runs, newest first

 @throws {@link SelectionError} when a read fails or answers something else

 @example
 ```ts
 await manualRunsAt({ runner, repository: 'owner/name', commit, attempts: 3 });
 ```
 */
export async function manualRunsAt({
  runner,
  repository,
  commit,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly commit: string;
  readonly attempts: number;
},): Promise<readonly ProofRun[]> {
  return (await runsPage({
    runner,
    repository,
    query: `event=workflow_dispatch&head_sha=${commit}`,
    attempts,
  },))
    .filter(function isOfTheCommit(run: unknown,): boolean {
      return (answerText({
        value: run,
        key: 'head_sha',
      },) === commit)
        && (answerText({
          value: run,
          key: 'event',
        },) === 'workflow_dispatch')
        && answerText({
          value: run,
          key: 'path',
        },)
          .startsWith(`.github/workflows/${PROOF_WORKFLOW}`,);
    },)
    .map(function runOf(run: unknown,): ProofRun {
      return {
        id: Number(answerField({
          value: run,
          key: 'id',
        },),),
        headSha: commit,
        ...fieldsOfRun(run,),
        manual: true,
        endedCancelled: false,
      };
    },);
}
