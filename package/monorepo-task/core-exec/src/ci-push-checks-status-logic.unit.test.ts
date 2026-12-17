/**
 The last job's comparison: what the plan said would run against what the jobs concluded, and the one status a commit gets.

 The quick job never fails on a check's result, so without this comparison a red check would end a green run: every check
 step carries `continue-on-error`, and the jobs API reports such a step as `success` even when its outcome was a failure
 (`advisory-core.yml` run 47659907688, measured 2026-12-06). The plan's own answers and every job's own outcomes are built
 here as literals, so the comparison is checked without a runner.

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
  concurrencyGroupOf,
  jobVariableOf,
  recordOf,
  replacementMessageOf,
  reportOf,
  verdictOf,
  type JobAnswer,
  type PushCheck,
  type StatusInput,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The words the fixtures use

/**
 The checks this suite's fixtures plan for, taken from the catalogue so a rename cannot leave them behind.
 */
const LINT = idOf({ id: 'lint', },);
const LOGGER_FUZZ = idOf({ id: 'logger-fuzz', },);
const FSD = idOf({ id: 'fs-id-macos', },);

/**
 The status a step and a job report when their own work carried through.
 */
const SUCCEEDED = 'success';

/**
 The status a step reports when its own work failed.
 */
const FAILED = 'failure';

/**
 The word the plan writes for a check it runs.
 */
const PLANNED = 'true';

/**
 The job result GitHub reports for a job a higher-priority waiting request took the runner of.
 */
const CANCELLED = 'cancelled';

/**
 The workflow's name, the event and the ref a fixture's run was started by, which are the three GitHub variables the
 workflow's concurrency group expression reads.
 */
const WORKFLOW_NAME = 'push-checks';
const EVENT_NAME = 'push';
const REF_NAME = 'refs/heads/main';

/**
 The words GitHub puts around one job's concurrency group in the annotation it writes on the job a higher-priority waiting
 request replaced, and nothing else.

 Copied from a real capture: run 47677572586's heavy Linux check run 146172162060 answers exactly one annotation, whose
 message is `Canceling since a higher priority waiting request for push-checks-heavy-linux-push-refs/heads/main exists`
 (`gh api repos/Aquaticats/Monochromatic/check-runs/146172162060/annotations`, read 2026-12-06).
 */
const REPLACEMENT_LEAD = 'Canceling since a higher priority waiting request for ';
const REPLACEMENT_TAIL = ' exists';

/**
 The run's own names, as the last job's `runOf` reads them from GitHub's variables.
 */
const RUN_OF_FIXTURE = {
  workflow: WORKFLOW_NAME,
  event: EVENT_NAME,
  ref: REF_NAME,
  repository: 'Example/Repository',
  runId: '47677572586',
};

/**
 The replacement message GitHub would write on one job of this fixture's run, built here from the parts as the workflow's
 own group expression builds them, so a case never asks the code under test what the message is.

 @param options - the job whose group the message names, and the event and ref this fixture's run was started by

 @returns the exact message

 @example
 ```ts
 replacementMessageFor({ job: 'heavy-linux' });
 ```
 */
function replacementMessageFor({
  job,
  event = EVENT_NAME,
  ref = REF_NAME,
}: {
  readonly job: string;
  readonly event?: string;
  readonly ref?: string;
},): string {
  return `${REPLACEMENT_LEAD}${WORKFLOW_NAME}-${job}-${event}-${ref}${REPLACEMENT_TAIL}`;
}

/**
 The job one check of the catalogue runs in.

 @param id - the check's id

 @returns the job's id

 @throws {@link Error} When the catalogue holds no such check

 @example
 ```ts
 jobOfCheck({ id: 'logger-fuzz' }); // 'heavy-linux'
 ```
 */
function jobOfCheck({ id, }: { readonly id: string; },): string {
  for (const check of CHECK_CATALOGUE) {
    if (check.id === id) return check.job;
  }
  throw new Error(`the catalogue holds no check named ${id}`,);
}

/**
 What a case says when the catalogue it reads holds no check at all, which would make every fixture below empty.

 @throws {@link Error} Always

 @example
 ```ts
 notInCatalogue();
 ```
 */
function notInCatalogue(): never {
  throw new Error('the catalogue holds no checks, so this fixture has nothing to plan for',);
}

/**
 One check's id, checked against the catalogue so a case can never name a check the plan does not know.

 @param check - the id the fixture wants

 @returns that id

 @throws {@link Error} When the catalogue holds no such check

 @example
 ```ts
 idOf({ id: 'lint' }); // 'lint'
 ```
 */
function idOf({ id, }: { readonly id: string; },): string {
  if (!CHECK_CATALOGUE.some(function isCheck(check,): boolean {
    return check.id === id;
  },)) {
    throw new Error(`the catalogue holds no check named ${id}`,);
  }
  return id;
}

/**
 The plan's own answers for a run, as the quick job's outputs would hold them.

 @param options - the checks the plan runs, the checks whose records could not be read, and the outcomes the quick job
   published

 @returns the plan's answers

 @example
 ```ts
 planOf2({ planned: [LINT], failed: [], outcomes: { lint: 'success' } });
 ```
 */
function planOf2({
  planned,
  reported,
  outcomes,
  checked = true,
}: {
  readonly planned: readonly string[];
  readonly reported: readonly string[];
  readonly outcomes: Readonly<Record<string, string>>;
  readonly checked?: boolean;
},): Readonly<Record<string, string>> {
  /**
   The answers being built, which start with the run's own facts.
   */
  const plan: Record<string, string> = checked
    ? {
      'checks-failed': reported.join(' ',),
      'checks-run': planned.join(' ',),
      event: 'push',
      head: 'a'.repeat(40,),
      records: '1 run(s) read',
    }
    : {};
  for (const check of CHECK_CATALOGUE) {
    plan[`check-${check.id}-runs`] = planned.includes(check.id,) ? PLANNED : 'false';
    plan[`check-${check.id}-fail`] = reported.includes(check.id,) ? PLANNED : 'false';
    plan[`check-${check.id}-reason`] = `the reason for ${check.id}`;
  }
  for (const [id, outcome,] of Object.entries(outcomes,)) plan[`${id}-outcome`] = outcome;
  return plan;
}

/**
 One job's answer, with the outcomes its own checks published.

 @param options - the job's id, its conclusion, and its checks' outcomes

 @returns the job's answer

 @example
 ```ts
 jobOf2({ job: 'heavy-linux', result: 'success', outcomes: { 'logger-fuzz': 'success' } });
 ```
 */
function jobOf2({
  job,
  result,
  outcomes = {},
}: {
  readonly job: string;
  readonly result: string;
  readonly outcomes?: Readonly<Record<string, string>>;
},): JobAnswer {
  /**
   The outcomes as the job publishes them, under `<id>-outcome`.
   */
  const outputs: Record<string, string> = {};
  for (const [id, outcome,] of Object.entries(outcomes,)) outputs[`${id}-outcome`] = outcome;
  return {
    job,
    result,
    outputs,
  };
}

/**
 Every job the fixture does not name, concluded without running.

 @param named - the jobs the fixture gave an answer of its own

 @returns one skipped answer per other job

 @example
 ```ts
 otherJobsOf([jobOf2({ job: 'heavy-linux', result: 'success' })]);
 ```
 */
function otherJobsOf(named: readonly JobAnswer[],): readonly JobAnswer[] {
  return allJobs()
    .filter(function isNotNamed(job: string,): boolean {
      return !named.some(function isNamed(candidate: JobAnswer,): boolean {
        return candidate.job === job;
      },);
    },)
    .map(function skipped(job: string,): JobAnswer {
      return jobOf2({
        job,
        result: 'skipped',
      },);
    },);
}

/**
 One run's input: the plan and every job's answer.

 @param options - the jobs the fixture names

 @returns the comparison's input

 @example
 ```ts
 inputOf2({ plan: planOf2({ planned: [], reported: [], outcomes: {} }), named: [] });
 ```
 */
function inputOf2({
  plan,
  named,
  annotations = {},
  run = RUN_OF_FIXTURE,
}: {
  readonly plan: Readonly<Record<string, string>>;
  readonly named: readonly JobAnswer[];
  readonly annotations?: StatusInput['annotations'];
  readonly run?: StatusInput['run'];
},): StatusInput {
  return {
    plan,
    jobs: [...named, ...otherJobsOf(named,),],
    run,
    annotations,
  };
}

/**
 One run's answer for a push that planned the logger fuzz check, whose heavy job was cancelled, with the annotations a case
 gives that job.

 @param options - the job's id and what its annotations say

 @returns the run's answer

 @example
 ```ts
 cancelledHeavyRunOf({ job: 'heavy-linux', annotations: {} });
 ```
 */
function cancelledHeavyRunOf({
  job,
  annotations,
}: {
  readonly job: string;
  readonly annotations: StatusInput['annotations'];
},): ReturnType<typeof verdictOf> {
  return verdictOf({
    input: inputOf2({
      plan: planOf2({
        planned: [LOGGER_FUZZ,],
        reported: [],
        outcomes: {},
      },),
      named: [jobOf2({
        job,
        result: CANCELLED,
      },),],
      annotations,
    },),
  },);
}

/**
 One check's answer out of a report.

 @param options - the report and the check's id

 @returns the check's own answer

 @throws {@link Error} When the report holds no such check

 @example
 ```ts
 verdictOfCheck({ report, id: 'lint' });
 ```
 */
function verdictOfCheck({
  report,
  id,
}: {
  readonly report: ReturnType<typeof verdictOf>;
  readonly id: string;
},) {
  for (const check of report.checks) {
    if (check.id === id) return check;
  }
  throw new Error(`the report holds no check named ${id}`,);
}

//endregion The words the fixtures use

await describe({
  name: 'the last job\'s comparison',
  children: [
    //region Reading the variables
    describe({
      name: jobVariableOf.name,
      children: [
        it({
          name: 'names one job\'s result and outputs the way the workflow\'s env writes them',
          fn: async () => {
            expect(jobVariableOf({
              job: 'env-local-json-host',
              suffix: '_RESULT',
            },),).toBe('ENV_LOCAL_JSON_HOST_RESULT',);
            expect(jobVariableOf({
              job: 'fs-id-windows',
              suffix: '_OUTPUTS',
            },),).toBe('FS_ID_WINDOWS_OUTPUTS',);
          },
        },),
      ],
    },),
    describe({
      name: recordOf.name,
      children: [
        it({
          name: 'reads one variable\'s JSON, answers no key for text that is not an object, and keeps numbers as text',
          fn: async () => {
            expect(recordOf({ text: '{"checks-run":"lint","lint-outcome":"success"}', },),).toStrictEqual({
              'checks-run': 'lint',
              'lint-outcome': 'success',
            },);
            expect(recordOf({ text: '', },),).toStrictEqual({},);
            expect(recordOf({ text: 'not json', },),).toStrictEqual({},);
            expect(recordOf({ text: '[1,2]', },),).toStrictEqual({ '0': '1', '1': '2', },);
            expect(recordOf({ text: '{"a":3}', },),).toStrictEqual({ a: '3', },);
          },
        },),
      ],
    },),
    //endregion Reading the variables
    //region What one check's answer is
    describe({
      name: reportOf.name,
      children: [
        it({
          name: 'answers passed for a check the plan ran whose own step succeeded, naming the plan\'s reason',
          fn: async () => {
            /**
             What the check's answer is.
             */
            const report = reportOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LINT,],
                  reported: [],
                  outcomes: { [LINT]: SUCCEEDED, },
                },),
                named: [],
              },),
              check: CHECK_CATALOGUE.find(function isLint(check: PushCheck,): boolean {
                return check.id === LINT;
              },) ?? CHECK_CATALOGUE[0] ?? notInCatalogue(),
            },);
            expect(report.verdict,).toBe('passed',);
            expect(report.detail,).toBe(`the reason for ${LINT}`,);
          },
        },),
        it({
          name: 'answers failed for a check the plan ran whose own step did not succeed, naming the outcome it saw',
          fn: async () => {
            /**
             What the check's answer is, for a step that ended in failure and for one nobody reported.
             */
            const failed = verdictOfCheck({
              report: verdictOf({
                input: inputOf2({
                  plan: planOf2({
                    planned: [LINT,],
                    reported: [],
                    outcomes: { [LINT]: FAILED, },
                  },),
                  named: [],
                },),
              },),
              id: LINT,
            },);
            expect(failed.verdict,).toBe('failed',);
            expect(failed.detail,).toContain('failure',);
            /**
             The same check when no job published an outcome at all.
             */
            const unreported = verdictOfCheck({
              report: verdictOf({
                input: inputOf2({
                  plan: planOf2({
                    planned: [LINT,],
                    reported: [],
                    outcomes: {},
                  },),
                  named: [],
                },),
              },),
              id: LINT,
            },);
            expect(unreported.verdict,).toBe('failed',);
            expect(unreported.detail,).toContain('unreported',);
          },
        },),
        it({
          name: 'answers unreadable for a heavy check whose record could not be read, which the plan refuses to run blind',
          fn: async () => {
            /**
             What the check's answer is.
             */
            const report = verdictOfCheck({
              report: verdictOf({
                input: inputOf2({
                  plan: planOf2({
                    planned: [],
                    reported: [LOGGER_FUZZ,],
                    outcomes: {},
                  },),
                  named: [jobOf2({
                    job: 'heavy-linux',
                    result: 'success',
                  },),],
                },),
              },),
              id: LOGGER_FUZZ,
            },);
            expect(report.verdict,).toBe('unreadable',);
            expect(report.detail,).toContain('must not run blind',);
          },
        },),
        it({
          name: 'answers not-needed for a check the plan did not select, which is a decision and never a failure',
          fn: async () => {
            /**
             What the check's answer is.
             */
            const report = verdictOfCheck({
              report: verdictOf({
                input: inputOf2({
                  plan: planOf2({
                    planned: [],
                    reported: [],
                    outcomes: {},
                  },),
                  named: [],
                },),
              },),
              id: FSD,
            },);
            expect(report.verdict,).toBe('not-needed',);
          },
        },),
      ],
    },),
    //endregion What one check's answer is
    //region The run's own answer
    describe({
      name: verdictOf.name,
      children: [
        it({
          name: 'answers green when every planned check passed and no job failed, and counts what was planned and what was not needed',
          fn: async () => {
            /**
             The run's answer.
             */
            const report = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LINT,],
                  reported: [],
                  outcomes: { [LINT]: SUCCEEDED, },
                },),
                named: [jobOf2({
                  job: 'heavy-linux',
                  result: SUCCEEDED,
                },),],
              },),
            },);
            expect(report.passed,).toBe(true,);
            expect(report.problem,).toBe('',);
            expect(report.failedJobs,).toStrictEqual([],);
            expect(report.planned,).toBe(1,);
            expect(report.notNeeded,).toBe(CHECK_CATALOGUE.length - 1,);
          },
        },),
        it({
          name: 'answers red for a planned check that failed, for a check whose record could not be read, and for a job that failed outside its checks',
          fn: async () => {
            expect(verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LINT,],
                  reported: [],
                  outcomes: { [LINT]: FAILED, },
                },),
                named: [],
              },),
            },).passed,).toBe(false,);
            expect(verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [],
                  reported: [LOGGER_FUZZ,],
                  outcomes: {},
                },),
                named: [],
              },),
            },).passed,).toBe(false,);
            /**
             The run's answer when a job concluded a failure of its own, which is a setup or record step failing.
             */
            const jobFailed = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LINT,],
                  reported: [],
                  outcomes: { [LINT]: SUCCEEDED, },
                },),
                named: [jobOf2({
                  job: 'heavy-linux',
                  result: FAILED,
                },),],
              },),
            },);
            expect(jobFailed.passed,).toBe(false,);
            expect(jobFailed.failedJobs,).toStrictEqual(['heavy-linux ended "failure"',],);
          },
        },),
        it({
          name: 'answers red when the plan step wrote nothing, and says so instead of calling the run green',
          fn: async () => {
            /**
             The run's answer for a plan nobody read.
             */
            const report = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [],
                  reported: [],
                  outcomes: {},
                  checked: false,
                },),
                named: [],
              },),
            },);
            expect(report.passed,).toBe(false,);
            expect(report.problem,).toContain('checks-run',);
          },
        },),
      ],
    },),
    //endregion The run's own answer
    //region Which jobs it reads
    describe({
      name: allJobs.name,
      children: [
        it({
          name: 'names every job the catalogue\'s checks run in but the quick job, sorted, so the workflow env and this program agree',
          fn: async () => {
            // The quick job is read outside this list, under `QUICK_RESULT`, because its checks report through `PLAN`
            // and only its own conclusion tells the comparison that a step of that job failed.
            expect(allJobs(),).toStrictEqual([
              'fs-id-macos',
              'fs-id-windows',
              'heavy-linux',
              'host-evidence-linux',
              'oxlint-packages',
              'semantic-bridge-macos',
              'semantic-bridge-windows',
            ],);
            for (const job of allJobs()) expect(job,).not.toBe('quick',);
          },
        },),
      ],
    },),
    //endregion Which jobs it reads
    //region A job GitHub replaced while it waited
    describe({
      name: 'a replaced waiting job',
      children: [
        it({
          name: 'answers green, and prints a cancelled job\'s planned checks as moved, when GitHub\'s own replacement message is that job\'s annotation',
          fn: async () => {
            /**
             The job the heavy check runs in, which is the one this case has GitHub replace.
             */
            const job = jobOfCheck({ id: LOGGER_FUZZ, },);
            /**
             The run's answer for a push whose heavy job a later run took the runner of.
             */
            const report = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LOGGER_FUZZ,],
                  reported: [],
                  outcomes: {},
                },),
                named: [jobOf2({
                  job,
                  result: CANCELLED,
                },),],
                annotations: {
                  [job]: {
                    kind: 'read',
                    messages: [replacementMessageFor({ job, },),],
                  },
                },
              },),
            },);
            expect(report.passed,).toBe(true,);
            expect(report.problem,).toBe('',);
            expect(report.failedJobs,).toStrictEqual([],);
            // The check was planned and is covered by a later run, so the summary line counts it as planned and as moved.
            expect(report.planned,).toBe(1,);
            expect(report.moved,).toBe(1,);
            expect(report.notNeeded,).toBe(CHECK_CATALOGUE.length - 1,);
            /**
             The check's own line, which must say where it ran instead of that it failed.
             */
            const moved = verdictOfCheck({
              report,
              id: LOGGER_FUZZ,
            },);
            expect(moved.verdict,).toBe('moved',);
            expect(moved.detail,).toContain(job,);
            expect(moved.detail,).toContain('a later run',);
          },
        },),
        it({
          name: 'stays red for a cancelled job whose annotations say something else, that carries none, or that nobody read',
          fn: async () => {
            /**
             The job the heavy check runs in.
             */
            const job = jobOfCheck({ id: LOGGER_FUZZ, },);
            /**
             Any annotation that is not the replacement message. The words are made up for the boundary this case needs:
             nothing here claims GitHub writes them for a cancel a person asked for.
             */
            const byHand = cancelledHeavyRunOf({
              job,
              annotations: {
                [job]: {
                  kind: 'read',
                  messages: ['The job was canceled by a person.',],
                },
              },
            },);
            expect(byHand.passed,).toBe(false,);
            expect(verdictOfCheck({
              report: byHand,
              id: LOGGER_FUZZ,
            },).verdict,).toBe('failed',);
            expect(byHand.failedJobs.join('\n',),).toContain('are not GitHub\'s replacement message',);
            // A job GitHub ended with no annotation at all, which is what a timeout leaves behind.
            const unannotated = cancelledHeavyRunOf({
              job,
              annotations: {
                [job]: {
                  kind: 'read',
                  messages: [],
                },
              },
            },);
            expect(unannotated.passed,).toBe(false,);
            expect(unannotated.failedJobs.join('\n',),).toContain('no annotation at all',);
            // A job nobody read the annotations of, which must never be read as replaced.
            const unread = cancelledHeavyRunOf({
              job,
              annotations: {},
            },);
            expect(unread.passed,).toBe(false,);
            expect(unread.failedJobs.join('\n',),).toContain('nothing read its annotations',);
          },
        },),
        it({
          name: 'stays red for a cancelled job whose annotation is the replacement message of another job\'s group',
          fn: async () => {
            /**
             The job the heavy check runs in, and the other job whose group the annotation names.
             */
            const job = jobOfCheck({ id: LOGGER_FUZZ, },);
            const otherJob = jobOfCheck({ id: FSD, },);
            expect(otherJob,).not.toBe(job,);
            /**
             The run's answer, with the other job's message on this job.
             */
            const report = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LOGGER_FUZZ,],
                  reported: [],
                  outcomes: {},
                },),
                named: [jobOf2({
                  job,
                  result: CANCELLED,
                },),],
                annotations: {
                  [job]: {
                    kind: 'read',
                    messages: [replacementMessageFor({ job: otherJob, },),],
                  },
                },
              },),
            },);
            expect(report.passed,).toBe(false,);
            expect(report.moved,).toBe(0,);
            expect(report.failedJobs.join('\n',),).toContain(`concurrency group ${WORKFLOW_NAME}-${job}-${EVENT_NAME}-${REF_NAME}`,);
          },
        },),
        it({
          name: 'stays red, and prints the reason, when a cancelled job\'s annotations could not be read',
          fn: async () => {
            /**
             The job the heavy check runs in.
             */
            const job = jobOfCheck({ id: LOGGER_FUZZ, },);
            /**
             What the refused read said.
             */
            const refusal = 'the Actions API read repos/Example/Repository/check-runs/7/annotations could not be read (exit 1): gh: Not Found (HTTP 404)';
            /**
             The run's answer for a read that failed.
             */
            const report = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LOGGER_FUZZ,],
                  reported: [],
                  outcomes: {},
                },),
                named: [jobOf2({
                  job,
                  result: CANCELLED,
                },),],
                annotations: {
                  [job]: {
                    kind: 'unread',
                    message: refusal,
                  },
                },
              },),
            },);
            expect(report.passed,).toBe(false,);
            expect(verdictOfCheck({
              report,
              id: LOGGER_FUZZ,
            },).verdict,).toBe('failed',);
            expect(report.failedJobs.join('\n',),).toContain('could not be read',);
            expect(report.failedJobs.join('\n',),).toContain(refusal,);
          },
        },),
        it({
          name: 'stays red for a cancelled quick job whose annotations say something other than GitHub\'s replacement message, or that nobody read',
          fn: async () => {
            /**
             The quick job GitHub reports as cancelled.
             */
            const quick = jobOf2({
              job: 'quick',
              result: CANCELLED,
            },);
            /**
             The run's answer for a quick job whose annotations nobody read.
             */
            const unread = verdictOf({
              input: {
                plan: {},
                jobs: [quick,],
                run: RUN_OF_FIXTURE,
                annotations: {},
              },
            },);
            expect(unread.passed,).toBe(false,);
            expect(unread.problem,).toContain('checks-run',);
            expect(unread.failedJobs.join('\n',),).toContain('nothing read its annotations',);
            /**
             The run's answer for a quick job whose annotation is some other message, made up for this boundary: nothing
             here claims GitHub writes those words for a cancel a person asked for.
             */
            const byHand = verdictOf({
              input: {
                plan: {},
                jobs: [quick,],
                run: RUN_OF_FIXTURE,
                annotations: {
                  quick: {
                    kind: 'read',
                    messages: ['The job was canceled by a person.',],
                  },
                },
              },
            },);
            expect(byHand.passed,).toBe(false,);
            expect(byHand.failedJobs.join('\n',),).toContain('are not GitHub\'s replacement message',);
          },
        },),
        it({
          name: 'answers green for a quick job GitHub replaced while it waited, because every check the overtaken commit needed runs in a later run',
          fn: async () => {
            /**
             The run's answer for a quick job a newer push replaced, with every other job skipped and no plan written.
             */
            const report = verdictOf({
              input: {
                plan: {},
                jobs: [jobOf2({
                  job: 'quick',
                  result: CANCELLED,
                },),],
                run: RUN_OF_FIXTURE,
                annotations: {
                  quick: {
                    kind: 'read',
                    messages: [replacementMessageFor({ job: 'quick', },),],
                  },
                },
              },
            },);
            expect(report.passed,).toBe(true,);
            expect(report.problem,).toBe('',);
            expect(report.failedJobs,).toStrictEqual([],);
            expect(report.replacedRun,).toContain('quick job',);
            expect(report.replacedRun,).toContain('later run',);
          },
        },),
      ],
    },),
    describe({
      name: concurrencyGroupOf.name,
      children: [
        it({
          name: 'builds a job\'s group from the workflow name, the job, the event and the ref, and the message GitHub writes around it',
          fn: async () => {
            /**
             The group of the heavy job of the run this suite's capture came from.
             */
            const group = concurrencyGroupOf({
              ...RUN_OF_FIXTURE,
              job: 'heavy-linux',
            },);
            expect(group,).toBe('push-checks-heavy-linux-push-refs/heads/main',);
            // The message the real check run carries, word for word, so the program matches the API's own text.
            expect(replacementMessageOf({ group, },),).toBe(replacementMessageFor({ job: 'heavy-linux', },),);
            expect(replacementMessageOf({ group, },),).toBe(
              'Canceling since a higher priority waiting request for push-checks-heavy-linux-push-refs/heads/main exists',
            );
          },
        },),
      ],
    },),
    //endregion A job GitHub replaced while it waited
  ],
},);
