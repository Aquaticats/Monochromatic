/**
 Looks for the run of the push checks that proves a release: which push runs of `main` tested the released commit's
 suites, what their record steps say, and whether one that could still prove it is under way. It reads the Actions API,
 and fetches a run's commit only when this checkout lacks it.

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

import { readApi, } from './ci-push-checks-api-answer.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import {
  gitRead,
  isShallowRepository,
} from './ci-push-checks-git.ts';
import { pushRunOfAnswer, } from './ci-push-checks-passed-packages-read.ts';
import { recordEntriesInJobsOf, } from './ci-push-checks-records-marks.ts';
import {
  JOB_QUERY,
  stepsOf,
} from './ci-push-checks-records-runs.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';
import {
  judgedByRecords,
  movedSuitesOf,
  type ProductNeeds,
} from './product-release-proof-needs.ts';

//region The runs that could prove a release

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
 One push run of `main` that was not replaced before it started.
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
   Whether every job of it has ended.
   */
  readonly finished: boolean;
  /**
   Its page.
   */
  readonly url: string;
  /**
   When it was made, in milliseconds.
   */
  readonly createdAt: number;
};

/**
 What one look found.
 */
export type ProofAnswer = ProofFound | ProofNotFound;

/**
 A look that found the proof.
 */
type ProofFound = {
  readonly state: 'proven';
  /**
   The run that proves the release.
   */
  readonly run: ProofRun;
};

/**
 A look that found none.
 */
type ProofNotFound = {
  readonly state: 'refused' | 'waiting';
  /**
   Why there is no proof: a failure or a commit no later run can speak for, or what is still awaited.
   */
  readonly reason: string;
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
 Whether one run of the list was made before a moment.

 @param run - the run, as the API answers it

 @param moment - the moment, in milliseconds

 @returns whether it was

 @example
 ```ts
 wasMadeBefore({ run: { created_at: '2000-01-01T00:00:00Z' }, moment: Date.now() }); // true
 ```
 */
function wasMadeBefore({
  run,
  moment,
}: {
  readonly run: unknown;
  readonly moment: number;
},): boolean {
  /**
   When it was made, as the API spells it.
   */
  const made = String(answerField({
    value: run,
    key: 'created_at',
  },),);
  return Date.parse(made,) < moment;
}

/**
 The push runs of `main` that may have records, newest first, read back to the first page that reaches a run made before
 the released commit: every run that tested it or a later commit is on those pages.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param since - when the released commit was made, in milliseconds

 @param attempts - how many times one read may be tried

 @returns the runs, those replaced while they waited left out

 @throws {@link SelectionError} when a read fails or answers something else

 @example
 ```ts
 await proofRunsOf({ runner, repository: 'owner/name', since: Date.now(), attempts: 3 });
 ```
 */
async function proofRunsOf({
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
     The page's runs, as far as the answer holds a list.
     */
    const runs = answerField({
      value: await readApi({
        runner,
        path: `repos/${repository}/actions/workflows/push-checks.yml/runs?branch=main&event=push&per_page=${String(RUNS_PER_PAGE,)}&page=${String(page,)}`,
        attempts,
      },),
      key: 'workflow_runs',
    },);
    if (!Array.isArray(runs,))
      throw new SelectionError('the list of push runs is no list',);
    listed.push(...runs as readonly unknown[],);
    if ((runs.length < RUNS_PER_PAGE) || (runs as readonly unknown[]).some(function isOlder(run: unknown,): boolean {
      return wasMadeBefore({
        run,
        moment: since,
      },);
    },))
      break;
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return listed
    .filter(function wasNotReplaced(run: unknown,): boolean {
      return answerField({
        value: run,
        key: 'conclusion',
      },)
        !== 'cancelled';
    },)
    .map(function runOf(run: unknown,): ProofRun {
      /**
       The run, checked to be a push run of the push checks on `main`.
       */
      const {
        id,
        headSha,
      } = pushRunOfAnswer(run,);
      /**
       The fields a proof run needs beside those.
       */
      const [
        status,
        url,
        created,
      ] = [
        'status',
        'html_url',
        'created_at',
      ].map(function read(key: string,): string {
        return String(answerField({
          value: run,
          key,
        },),);
      },);
      return {
        id,
        headSha,
        finished: status === 'completed',
        url: url ?? '',
        createdAt: Date.parse(created ?? '',),
      };
    },);
}

//endregion The runs that could prove a release

//region Reading one run

/**
 Makes sure this checkout holds a commit, fetching it when it does not. A shallow checkout, which a runner's is, takes
 the commit alone; a whole one is never given a shallow boundary, which would cut the history every worktree of it shares.

 @param runner - the program every read goes through

 @param commit - the commit wanted

 @throws {@link SelectionError} when it cannot be fetched

 @example
 ```ts
 await holdCommit({ runner, commit: run.headSha });
 ```
 */
async function holdCommit({
  runner,
  commit,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
},): Promise<void> {
  /**
   Whether it is held already.
   */
  const held = await gitRead({
    runner,
    args: [
      'cat-file',
      '-e',
      `${commit}^{commit}`,
    ],
  },);
  if (held.code === 0)
    return;
  /**
   What the fetch answered.
   */
  const fetched = await gitRead({
    runner,
    args: [
      'fetch',
      '--no-tags',
      ...((await isShallowRepository({ runner, },)) ? ['--depth=1',] : []),
      'origin',
      commit,
    ],
  },);
  if (fetched.code !== 0) {
    throw new SelectionError(`fetching ${commit}, which a push run tested, failed: ${fetched.stderr
      .trim()}`,);
  }
}

/**
 Whether one commit of `main` came after another, asked of the API because a shallow checkout cannot tell.

 @param runner - the program every read goes through

 @param repository - the repository the read is addressed to

 @param base - the earlier commit

 @param head - the commit that may have come after it

 @param attempts - how many times the read may be tried

 @returns whether `head` holds `base` and more

 @example
 ```ts
 await isAfter({ runner, repository: 'owner/name', base, head, attempts: 3 });
 ```
 */
async function isAfter({
  runner,
  repository,
  base,
  head,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly base: string;
  readonly head: string;
  readonly attempts: number;
},): Promise<boolean> {
  return answerField({
    value: await readApi({
      runner,
      path: `repos/${repository}/compare/${base}...${head}?per_page=1`,
      attempts,
    },),
    key: 'status',
  },)
    === 'ahead';
}

//endregion Reading one run

//region One look

/**
 A run that could prove the release and has not decided, with what it lacks.
 */
type UndecidedRun = {
  readonly run: ProofRun;
  readonly lacking: string;
};

/**
 Whether an undecided run still has a job to end.

 @param run - run of the entry that is asked about

 @returns whether it has

 @example
 ```ts
 isUnderWay({ run, lacking: '' });
 ```
 */
function isUnderWay({ run, }: UndecidedRun,): boolean {
  return !run.finished;
}

/**
 Makes the looking for a release's proof, one look at a time, remembering what never changes: which runs tested the
 released commit's suites as it holds them.

 A run at another commit counts when nothing the release's suites read differs between the two
 (`movedSuitesOf`). The newest such run that says anything decides: all passed proves the release, a named failure
 refuses it. Otherwise the release waits while such a run is under way or may still be listed, and is refused once
 `main` has moved on with changes to those suites, or every such run has ended without a pass.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param needs - what the release needs

 @param attempts - how many times one read may be tried

 @returns the function that looks once

 @example
 ```ts
 const look = proofSearchOf({ runner, repository: 'owner/name', needs, attempts: 3 });
 await look();
 ```
 */
export function proofSearchOf({
  runner,
  repository,
  needs,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly needs: ProductNeeds;
  readonly attempts: number;
},): () => Promise<ProofAnswer> {
  /**
   What differs at each run's commit already compared, by commit.
   */
  const movedAt = new Map<string, readonly string[]>();
  return async function look(): Promise<ProofAnswer> {
    /**
     The runs that may have records, newest first.
     */
    const runs = await proofRunsOf({
      runner,
      repository,
      since: needs.committedAt,
      attempts,
    },);
    /**
     The runs that tested the suites as the released commit holds them and did not yet decide anything, each with what it
     lacks.
     */
    const undecided: UndecidedRun[] = [];
    for (const run of runs) {
      if (!movedAt.has(run.headSha,)) {
        // One run at a time, so that a proof found in a newer run fetches no older commit.
        // oxlint-disable-next-line no-await-in-loop
        await holdCommit({
          runner,
          commit: run.headSha,
        },);
        movedAt.set(
          run.headSha,
          // oxlint-disable-next-line no-await-in-loop
          await movedSuitesOf({
            needs,
            from: run.headSha,
            runner,
          },),
        );
      }
      if ((movedAt.get(run.headSha,) ?? []).length > 0) {
        // A run made before the released commit tested an earlier one; when that already differs, the runs before it
        // tested commits further back still, so looking at them would fetch a commit each for nothing.
        if (run.createdAt < needs.committedAt)
          break;
        continue;
      }
      /**
       What the run's record steps say.
       */
      const {
        verdict,
        reasons,
      } = judgedByRecords({
        needs,
        records: recordEntriesInJobsOf({
          // oxlint-disable-next-line no-await-in-loop
          jobs: stepsOf(await readApi({
            runner,
            path: `repos/${repository}/actions/runs/${String(run.id,)}/jobs${JOB_QUERY}`,
            attempts,
          },),),
          checks: CHECK_CATALOGUE,
        },),
        headCommit: run.headSha,
      },);
      if (verdict === 'passed') {
        return {
          state: 'proven',
          run,
        };
      }
      if (verdict === 'red') {
        // A newer run that is under way tests the same again, and may still pass it.
        if (undecided.some(isUnderWay,))
          break;
        return {
          state: 'refused',
          reason: `${run.url} failed it. ${reasons.join('. ',)}`,
        };
      }
      undecided.push({
        run,
        lacking: `${run.url} has no pass of: ${reasons.join('. ',)}`,
      },);
    }
    /**
     What the newest undecided run lacks, or an empty string when there is none.
     */
    const lacking = undecided[0]
      ?.lacking
      ?? '';
    if (undecided.some(isUnderWay,)) {
      return {
        state: 'waiting',
        reason: lacking,
      };
    }
    /**
     The newest run, which says how far `main` has been pushed.
     */
    const [newest,] = runs;
    if ((newest !== undefined) && ((movedAt.get(newest.headSha,) ?? []).length > 0)
      && (await isAfter({
        runner,
        repository,
        base: needs.commit,
        head: newest.headSha,
        attempts,
      },))) {
      return {
        state: 'refused',
        reason: `no run passed it, and none later can: main has moved past ${needs.commit} with changes to ${(movedAt.get(newest.headSha,) ?? []).join(', ',)}. Release a newer commit of main${lacking === '' ? '' : `. ${lacking}`}`,
      };
    }
    return lacking === ''
      ? {
        state: 'waiting',
        reason: `no push run of main that tested ${needs.commit}'s suites is listed yet`,
      }
      : {
        state: 'refused',
        reason: `every run that tested it has ended. ${lacking}`,
      };
  };
}

//endregion One look
