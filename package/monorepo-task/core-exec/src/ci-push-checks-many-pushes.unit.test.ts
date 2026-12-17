/**
 Many pushes, and the newest state still gets its result.

 This is the case of the page of 2026-12-16: pushes arrive nearly every minute, so GitHub's one-running-one-waiting
 quick-job group replaces the waiting quick jobs of commits a newer push overtook. Those runs write no plan and no
 carry; the runs whose quick job still finishes carry every check's last pass forward, so the newest push plans its
 checks from the carried pass and covers every change since it, and its status is a whole result. Every replaced quick
 run reads green with the replacement GitHub wrote, and a hand cancel stays red.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  allJobs,
  CHECK_CATALOGUE,
  outputLinesOf,
  planOf,
  verdictOf,
  type ChangedPaths,
  type CheckDecision,
  type DependencyGraph,
  type JobAnswer,
  type RecordState,
  type StatusInput,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The fixture: sixty pushes, one carried pass at the base

/**
 How many pushes arrive in the case, one a minute for an hour.
 */
const PUSH_COUNT = 60;

/**
 The commit every check last passed at, before the hour of pushes.
 */
const BASE = 'a'.repeat(40,);

/**
 The commit the newest push validates.
 */
const HEAD = 'f'.repeat(40,);

/**
 The workflow name, the event and the ref the concurrency group and its replacement message read.
 */
const WORKFLOW_NAME = 'push-checks';
const EVENT_NAME = 'push';
const REF_NAME = 'refs/heads/main';

/**
 The words GitHub puts around one job's concurrency group in the annotation it writes on the job a higher-priority waiting
 request replaced, copied from the real capture quoted in `ci-push-checks-status-logic.unit.test.ts`.
 */
const REPLACEMENT_LEAD = 'Canceling since a higher priority waiting request for ';
const REPLACEMENT_TAIL = ' exists';

/**
 The run's own names, as the last job reads them from GitHub's variables.
 */
const RUN_OF_FIXTURE = {
  workflow: WORKFLOW_NAME,
  event: EVENT_NAME,
  ref: REF_NAME,
  repository: 'Example/Repository',
  runId: '49969239538',
};

/**
 The graph of a fixture that declares no workspace dependencies, so only the checks' own `reads` patterns select.
 */
const EMPTY_GRAPH: DependencyGraph = {
  folderOfName: new Map(),
  declares: new Map(),
};

/**
 The changes every one of the sixty pushes made, together, as the range from the carried pass holds them.
 */
const changedPaths = new Set<string>(
  Array.from({ length: PUSH_COUNT, }, function pathAt(_, at) {
    return `doc/push-${String(at,)}.md`;
  },),
);

/**
 The range the plan reads from the carried pass: every path the sixty pushes between it and the head changed.
 */
const RANGE_FROM_BASE: ChangedPaths = {
  start: BASE,
  paths: changedPaths,
};

/**
 What the record store answers for one check: its last pass at the base, carried forward by every surviving run. The
 Oxlint check carries its state token so its range starts at the same pass instead of linting every package.

 @param id - the check id the store answers for

 @returns the record state

 @example
 ```ts
 recordAtBase('lint');
 ```
 */
function recordAtBase(id: string,): RecordState {
  return {
    kind: 'found',
    commit: BASE,
    ...(id === 'oxlint-packages' ? { state: 'state=0', } : {}),
    observedAt: new Date('2026-12-16T22:00:00Z',),
  };
}

/**
 The replacement message GitHub writes for one job's group, built here from the parts and not asked of the code under
 test.

 @param job - the job whose group the message names

 @returns the exact message

 @example
 ```ts
 replacementMessageFor({ job: 'quick' });
 ```
 */
function replacementMessageFor({ job, }: { readonly job: string; },): string {
  return `${REPLACEMENT_LEAD}${WORKFLOW_NAME}-${job}-${EVENT_NAME}-${REF_NAME}${REPLACEMENT_TAIL}`;
}

/**
 Every job's answer for the newest run: the quick job passed, each other job whose plan selected a check passed with that
 check's outcome, and every other job saw nothing to do.

 @param decisions - the newest run's plan answers

 @returns one answer per job the last job reads

 @example
 ```ts
 jobAnswersFor({ decisions });
 ```
 */
function jobAnswersFor({ decisions, }: { readonly decisions: readonly CheckDecision[]; },): readonly JobAnswer[] {
  /**
   The outcomes for each non-quick job, by job id.
   */
  const outcomesByJob = new Map<string, Record<string, string>>();
  for (const decision of decisions) {
    /**
     The check this decision is for.
     */
    const check = CHECK_CATALOGUE.find(function isCheck(candidate,): boolean {
      return candidate.id === decision.id;
    },);
    if ((check === undefined) || (!decision.run) || (check.job === 'quick')) continue;
    /**
     The outcomes already gathered for this check's job.
     */
    const outcomes = outcomesByJob.get(check.job,) ?? {};
    outcomes[`${check.id}-outcome`] = 'success';
    outcomesByJob.set(check.job, outcomes,);
  }
  /**
   The quick job's own answer, whose checks report through the plan and whose own result is the one part of it no check
   outcome carries.
   */
  const quick: JobAnswer = {
    job: 'quick',
    result: 'success',
    outputs: {},
  };
  /**
   Every other job's answer, in sorted job id order.
   */
  const other = allJobs()
    .map(function answerOfJob(job: string,): JobAnswer {
      /**
       The check outcomes this job published, when the plan selected any check of it.
       */
      const outcomes = outcomesByJob.get(job,);
      if (outcomes === undefined) {
        return {
          job,
          result: 'skipped',
          outputs: {},
        };
      }
      return {
        job,
        result: 'success',
        outputs: outcomes,
      };
    },);
  return [quick, ...other,];
}

//endregion The fixture: sixty pushes, one carried pass at the base

await describe({
  name: '',
  children: [
    describe({
      name: 'many pushes and the newest state',
      children: [
        it({
          name: 'plans the newest head from the carried pass over the whole range the sixty pushes changed, and gets a whole green result',
          fn: async () => {
            /**
             The newest run's decisions, read with no per-push record because the quick jobs for the fifty-nine earlier
             pushes were replaced while they waited.
             */
            const decisions = await planOf({
              kind: 'push-main',
              headCommit: HEAD,
              baseCommit: '',
              dayStart: '',
              checks: CHECK_CATALOGUE,
              graph: EMPTY_GRAPH,
              recordOf: recordAtBase,
              changedPathsFrom: async function rangeFrom(start: string,): Promise<ChangedPaths> {
                return start === BASE ? RANGE_FROM_BASE : RANGE_FROM_BASE;
              },
            },);
            /**
             A check the changed Markdown selects, so the case has a planned quick check to judge.
             */
            const lint = decisions.find(function isLint(decision: CheckDecision,): boolean {
              return decision.id === 'lint';
            },);
            expect(lint,).toBeDefined();
            expect(lint?.run,).toBe(true,);
            expect(lint?.start,).toBe(BASE,);
            /**
             The planned checks, which the newest state's result counts.
             */
            const planned = decisions.filter(function runs(decision: CheckDecision,): boolean {
              return decision.run;
            },);
            expect(planned.length,).toBeGreaterThan(0,);
            for (const decision of planned) expect(decision.start,).toBe(BASE,);
            /**
             The newest run's plan lines, with each planned quick check's own step outcome as the quick job would write
             it.
             */
            const planLines = [...outputLinesOf({
              event: 'push',
              headCommit: HEAD,
              decisions,
              recordsDetail: '1 run(s) read',
            },),];
            for (const decision of planned) {
              /**
               The check this decision is for.
               */
              const check = CHECK_CATALOGUE.find(function isCheck(candidate,): boolean {
                return candidate.id === decision.id;
              },);
              if (check?.job === 'quick') planLines.push(`${check.id}-outcome=success`,);
            }
            /**
             The plan's lines as the quick job's outputs hold them.
             */
            const plan: Record<string, string> = {};
            for (const line of planLines) {
              /**
               Where the line's name ends.
               */
              const equalsAt = line.indexOf('=',);
              if (equalsAt <= 0) continue;
              plan[line.slice(0, equalsAt,)] = line.slice(equalsAt + 1,);
            }
            /**
             The newest run's whole answer.
             */
            const report = verdictOf({
              input: {
                plan,
                jobs: jobAnswersFor({ decisions, },),
                run: RUN_OF_FIXTURE,
                annotations: {},
              },
            },);
            expect(report.problem,).toBe('',);
            expect(report.failedJobs,).toStrictEqual([],);
            expect(report.passed,).toBe(true,);
            expect(report.replacedRun,).toBe('',);
            expect(report.planned,).toBe(planned.length,);
          },
        },),
        it({
          name: 'reads each of the replaced waiting quick jobs as green with its checks moved to a later run, and a hand cancel as red',
          fn: async () => {
            /**
             The answer every other job gives for a run whose quick job never ran: skipped, with no outputs.
             */
            const skipped = allJobs()
              .map(function skippedJob(job: string,): JobAnswer {
                return {
                  job,
                  result: 'skipped',
                  outputs: {},
                };
              },);
            /**
             The quick job GitHub reports as cancelled after the newer push waited on its group.
             */
            const replacedQuick = {
              job: 'quick',
              result: 'cancelled',
              outputs: {},
            };
            for (let at = 0; at < (PUSH_COUNT - 1); at += 1) {
              /**
               The run's answer for one of the fifty-nine overtaken pushes.
               */
              const replaced = verdictOf({
                input: {
                  plan: {},
                  jobs: [replacedQuick, ...skipped,],
                  run: RUN_OF_FIXTURE,
                  annotations: {
                    quick: {
                      kind: 'read',
                      messages: [replacementMessageFor({ job: 'quick', },),],
                    },
                  },
                },
              },);
              expect(replaced.passed,).toBe(true,);
              expect(replaced.failedJobs,).toStrictEqual([],);
              expect(replaced.replacedRun,).toContain('quick job',);
            }
            /**
             The same run when a person cancelled the quick job instead, whose annotation is not GitHub's replacement
             message: the words are made up for this boundary alone.
             */
            const cancelledByHand: StatusInput = {
              plan: {},
              jobs: [replacedQuick, ...skipped,],
              run: RUN_OF_FIXTURE,
              annotations: {
                quick: {
                  kind: 'read',
                  messages: ['The job was canceled by a person.',],
                },
              },
            };
            expect(verdictOf({ input: cancelledByHand, },).passed,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
