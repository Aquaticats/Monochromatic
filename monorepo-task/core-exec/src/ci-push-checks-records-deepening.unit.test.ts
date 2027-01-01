/**
 How far back the record store has the checkout's history fetched: as far as the runs its jobs reads can reach, and to
 the oldest run listed only when the reading goes past them.

 A page of finished runs reaches days back, and every plan pays for the history it asks for, so the reader is driven here
 with a stand-in for the Actions API and the moments it asks the history to reach are what each case reads.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  readRecordsOf,
  recordStepNameOf,
  type Ancestry,
  type ProgramRunner,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 How many finished runs the stand-in lists, more than the limit the cases read with.
 */
const LISTED = 5;

/**
 The limit the cases read with, which leaves jobs reads for two runs.
 */
const RUNS_LIMIT = 3;

/**
 The finished runs the stand-in lists, newest first, one hour apart.
 */
const RUNS: readonly {
  readonly id: number;
  readonly head_sha: string;
  readonly created_at: string;
}[] = Array.from(
  { length: LISTED, },
  function runAt(_nothing: unknown, at: number,) {
    return {
      id: at + 1,
      head_sha: String(at + 1,).repeat(40,),
      created_at: new Date(Date.parse('2026-12-24T12:00:00Z',) - (at * 3_600_000),).toISOString(),
    };
  },
);

/**
 A stand-in for `gh api`, and a stand-in only: the success list holds every run, the failure list none, every run lists
 the record step of one check as skipped, and the count counts the listed runs.
 */
async function answerOfStandIn(request: Parameters<ProgramRunner>[0],): ReturnType<ProgramRunner> {
  /**
   The path asked for, which stands last.
   */
  const path = request.args
    .at(-1,)
    ?? '';
  /**
   One record step that was skipped for every check, so a run can hold a record and holds none.
   */
  const steps = CHECK_CATALOGUE.map(function skippedRecordOf(check: PushCheck,) {
    return {
      name: `${recordStepNameOf({ check, },)} `,
      conclusion: 'skipped',
    };
  },);
  /**
   What the path answers.
   */
  const body = path.includes('/jobs',)
    ? { jobs: [{ steps, },], }
    : {
      total_count: RUNS.length,
      workflow_runs: path.includes('status=failure',) ? [] : RUNS,
    };
  return {
    code: 0,
    stdout: JSON.stringify(body,),
    stderr: '',
  };
}

/**
 The moments one reading asked the history to reach, for heads of some runs that this one does not descend from.

 @param elsewhere - ids of the runs on another line

 @returns each moment asked for, in order

 @example
 ```ts
 await momentsAskedFor({ elsewhere: [1] });
 ```
 */
async function momentsAskedFor({ elsewhere, }: { readonly elsewhere: readonly number[]; },): Promise<readonly string[]> {
  /**
   The moments, as the reader asks for them.
   */
  const asked: string[] = [];
  await readRecordsOf({
    runner: answerOfStandIn,
    repository: 'Example/Repository',
    workflowFile: 'push-checks.yml',
    headCommit: 'f'.repeat(40,),
    ownRunId: 0,
    checks: CHECK_CATALOGUE,
    ancestryOf: async function descentOf(commit: string,): Promise<Ancestry> {
      return elsewhere.some(function isRunHead(id: number,): boolean {
        return commit === String(id,).repeat(40,);
      },)
        ? 'elsewhere'
        : 'ancestor';
    },
    deepenHistoryTo: async function deepen(moment: Date,): Promise<string> {
      asked.push(moment.toISOString(),);
      return 'deepened';
    },
    runsLimit: RUNS_LIMIT,
  },);
  return asked;
}

await describe({
  name: readRecordsOf.name,
  children: [
    it({
      name: 'deepens the history to the oldest run its jobs reads reach, not to the oldest run listed',
      fn: async () => {
        expect(await momentsAskedFor({ elsewhere: [], },),).toStrictEqual([RUNS[RUNS_LIMIT - 2]?.created_at,],);
      },
    },),
    it({
      name: 'deepens once more, to the oldest run listed, when runs on another line send the reading further back',
      fn: async () => {
        expect(await momentsAskedFor({ elsewhere: [1, 2,], },),).toStrictEqual([
          RUNS[RUNS_LIMIT - 2]?.created_at,
          RUNS.at(-1,)
            ?.created_at,
        ],);
      },
    },),
  ],
},);
