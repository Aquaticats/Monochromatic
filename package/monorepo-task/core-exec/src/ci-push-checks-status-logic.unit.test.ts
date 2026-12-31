/**
 The last job's comparison: what the check chooser said would run against what the jobs concluded, and the one status a
 commit gets.

 The quick job never fails on a check's result, so without this comparison a red check would end a green run: every check
 step carries `continue-on-error`, and the jobs API reports such a step as `success` even when its outcome was a failure
 (`advisory-core.yml` run 47659907688, measured 2026-12-06). The check chooser's own answers and every job's own
 outcomes are built here as literals, so the comparison is checked without a runner.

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
  jobVariableOf,
  CHECK_CHOOSER_JOB,
  QUICK_JOB,
  recordOf,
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
const TOML_FUZZ = idOf({ id: 'toml-edit-fuzz', },);
const PLUGIN_BUNDLES = idOf({ id: 'plugin-bundles', },);
const OXLINT = idOf({ id: 'oxlint-packages', },);
const PACKAGE_TESTS = idOf({ id: 'package-tests', },);
const FSD = idOf({ id: 'fs-id-macos', },);
const RUST_LINT = idOf({ id: 'rust-lint', },);
const RUST_TESTS = idOf({ id: 'rust-tests', },);

/**
 The checks whose job publishes every matrix leg's outcome under its shard number.
 */
const RUST_CHECKS: readonly string[] = [RUST_LINT, RUST_TESTS,];

/**
 The plan's matrix for two Namespace legs of either Rust job.
 */
const TWO_NAMESPACE_LEGS = '[{"shard":1,"shards":2,"namespace":true},{"shard":2,"shards":2,"namespace":true}]';

/**
 The plan's matrix for one Namespace machine of either Rust job.
 */
const ONE_NAMESPACE_LEG = '[{"shard":1,"shards":1,"namespace":true}]';

/**
 The plan's matrix for two GitHub legs of either Rust job.
 */
const TWO_GITHUB_LEGS = '[{"shard":1,"shards":2},{"shard":2,"shards":2}]';

/**
 The plan's matrix for one GitHub machine of either Rust job.
 */
const ONE_GITHUB_LEG = '[{"shard":1,"shards":1}]';

/**
 The status a step and a job report when their own work carried through.
 */
const SUCCEEDED = 'success';

/**
 The status a step reports when its own work failed.
 */
const FAILED = 'failure';

/**
 The word the check chooser writes for a check it runs.
 */
const PLANNED = 'true';

/**
 The job result GitHub reports for a job a timeout or a person cancelled.
 */
const CANCELLED = 'cancelled';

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
 One check's id, checked against the catalogue so a case can never name a check the check chooser does not know.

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
 The check chooser's own answers for a run, as the check chooser job's outputs would hold them, with the quick job's
 outcomes kept on the side for `inputOf2` to put in the quick job's outputs.

 @param options - the checks the check chooser runs, the checks whose records could not be read, the outcomes the quick
 job
   published, and the checks the plan split into shards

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
  sharded = [],
  matrices = {},
}: {
  readonly planned: readonly string[];
  readonly reported: readonly string[];
  readonly outcomes: Readonly<Record<string, string>>;
  readonly checked?: boolean;
  readonly sharded?: readonly string[];
  readonly matrices?: Readonly<Record<string, string>>;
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
  for (const id of sharded) plan[`check-${id}-matrix`] = '[{"shard":1,"shards":2},{"shard":2,"shards":2}]';
  for (const [id, matrix,] of Object.entries(matrices,)) plan[`check-${id}-matrix`] = matrix;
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
  legOutcomes = {},
}: {
  readonly job: string;
  readonly result: string;
  readonly outcomes?: Readonly<Record<string, string>>;
  readonly legOutcomes?: Readonly<Record<string, Readonly<Record<string, string>>>>;
},): JobAnswer {
  /**
   The outcomes as the job publishes them, under `<id>-outcome`, and under `<id>-outcome-<shard>` for the two Rust jobs.
   */
  const outputs: Record<string, string> = {};
  for (const [id, outcome,] of Object.entries(outcomes,)) outputs[`${id}-outcome`] = outcome;
  for (const [id, byShard,] of Object.entries(legOutcomes,)) {
    for (const [shard, outcome,] of Object.entries(byShard,)) outputs[`${id}-outcome-${shard}`] = outcome;
  }
  return {
    job,
    result,
    outputs,
  };
}

/**
 Every job the fixture does not name: the plan and quick jobs concluded green, as they do when no check of either
 failed, and every other job concluded without running. The workflow hands the last job an answer for each of them.

 @param named - the jobs the fixture gave an answer of its own

 @param quickOutputs - the quick job's outputs, which hold its checks' own step outcomes

 @returns one answer per other job

 @example
 ```ts
 otherJobsOf([jobOf2({ job: 'heavy-linux', result: 'success' })]);
 ```
 */
function otherJobsOf(
  named: readonly JobAnswer[],
  quickOutputs: Readonly<Record<string, string>> = {},
): readonly JobAnswer[] {
  return [CHECK_CHOOSER_JOB, QUICK_JOB, ...allJobs(),]
    .filter(function isNotNamed(job: string,): boolean {
      return !named.some(function isNamed(candidate: JobAnswer,): boolean {
        return candidate.job === job;
      },);
    },)
    .map(function answered(job: string,): JobAnswer {
      return {
        job,
        result: ((job === CHECK_CHOOSER_JOB) || (job === QUICK_JOB)) ? SUCCEEDED : 'skipped',
        outputs: job === QUICK_JOB ? quickOutputs : {},
      };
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
}: {
  readonly plan: Readonly<Record<string, string>>;
  readonly named: readonly JobAnswer[];
},): StatusInput {
  /**
   The plan's answers without the outcomes that now belong to the quick job.
   */
  const planOnly: Record<string, string> = {};
  /**
   The quick job's outputs, as the plan fixture's outcomes name them.
   */
  const quickOutputs: Record<string, string> = {};
  for (const [key, value,] of Object.entries(plan,)) {
    if (key.endsWith('-outcome',)) quickOutputs[key] = value;
    else planOnly[key] = value;
  }
  /**
   The named jobs with the quick job's outputs merged into its own answer when it is named.
   */
  const namedMerged = named.map(function withQuickOutputs(answer: JobAnswer,): JobAnswer {
    return answer.job === QUICK_JOB
      ? {
        ...answer,
        outputs: {
          ...quickOutputs,
          ...answer.outputs,
        },
      }
      : answer;
  },);
  /**
   Whether the fixture named the quick job itself.
   */
  const namesQuick = namedMerged.some(function isQuick(answer: JobAnswer,): boolean {
    return answer.job === QUICK_JOB;
  },);
  return {
    plan: planOnly,
    jobs: [
      ...namedMerged,
      ...otherJobsOf(namedMerged, namesQuick ? {} : quickOutputs,),
    ],
  };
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

/**
 One Rust check's answer for a plan that names its matrix and a job that publishes the given leg outcomes.

 @param options - the check's id, the matrix the check chooser names, the outcomes its job published, and the job's
 result

 @returns the check's answer

 @example
 ```ts
 rustLegReportOf({ id: RUST_TESTS, matrix: TWO_NAMESPACE_LEGS, outcomes: { '1': SUCCEEDED, '2': SUCCEEDED } });
 ```
 */
function rustLegReportOf({
  id,
  matrix,
  outcomes,
  result = SUCCEEDED,
}: {
  readonly id: string;
  readonly matrix: string;
  readonly outcomes: Readonly<Record<string, string>>;
  readonly result?: string;
},) {
  return verdictOfCheck({
    report: verdictOf({
      input: inputOf2({
        plan: planOf2({
          planned: [id,],
          reported: [],
          outcomes: {},
          matrices: { [id]: matrix, },
        },),
        named: [jobOf2({
          job: jobOfCheck({ id, },),
          result,
          legOutcomes: { [id]: outcomes, },
        },),],
      },),
    },),
    id,
  },);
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
          name: 'answers passed for a check the check chooser ran whose own step succeeded, naming the plan\'s reason',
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
          name: 'answers failed for a sharded check whose published step succeeded while its matrix job ended failure',
          fn: async () => {
            /**
             The answer for a sharded check: the check chooser wrote its shard matrix, and the job's one output holds
             what the last shard to finish published, which says nothing about the other shards.
             */
            const report = verdictOfCheck({
              report: verdictOf({
                input: inputOf2({
                  plan: planOf2({
                    planned: [OXLINT,],
                    reported: [],
                    outcomes: {},
                    sharded: [OXLINT,],
                  },),
                  named: [jobOf2({
                    job: jobOfCheck({ id: OXLINT, },),
                    result: FAILED,
                    outcomes: { [OXLINT]: SUCCEEDED, },
                  },),],
                },),
              },),
              id: OXLINT,
            },);
            expect(report.verdict,).toBe('failed',);
            expect(report.detail,).toContain('ended "failure"',);
          },
        },),
        it({
          name: 'keeps a check passed when its own step succeeded and another check of its job turned the job red',
          fn: async () => {
            /**
             One job with two planned checks: one step failed, so the job's last step ended the job red.
             */
            const report = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LOGGER_FUZZ, TOML_FUZZ,],
                  reported: [],
                  outcomes: {},
                },),
                named: [jobOf2({
                  job: jobOfCheck({ id: LOGGER_FUZZ, },),
                  result: FAILED,
                  outcomes: {
                    [LOGGER_FUZZ]: SUCCEEDED,
                    [TOML_FUZZ]: FAILED,
                  },
                },),],
              },),
            },);
            expect(verdictOfCheck({ report, id: LOGGER_FUZZ, },).verdict,).toBe('passed',);
            expect(verdictOfCheck({ report, id: TOML_FUZZ, },).verdict,).toBe('failed',);
            expect(report.passed,).toBe(false,);
            /**
             The quick job the same way, whose checks publish their outcomes through its own outputs.
             */
            const quick = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LINT, PLUGIN_BUNDLES,],
                  reported: [],
                  outcomes: {
                    [LINT]: SUCCEEDED,
                    [PLUGIN_BUNDLES]: FAILED,
                  },
                },),
                named: [jobOf2({
                  job: 'quick',
                  result: FAILED,
                },),],
              },),
            },);
            expect(verdictOfCheck({ report: quick, id: LINT, },).verdict,).toBe('passed',);
            expect(verdictOfCheck({ report: quick, id: PLUGIN_BUNDLES, },).verdict,).toBe('failed',);
          },
        },),
        it({
          name: 'never reads a job result the workflow did not hand over as a pass',
          fn: async () => {
            /**
             A planned check whose step succeeded, in a job the status step was given no result for.
             */
            const job = jobOfCheck({ id: LOGGER_FUZZ, },);
            const report = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LOGGER_FUZZ,],
                  reported: [],
                  outcomes: {},
                },),
                named: [jobOf2({
                  job,
                  result: '',
                  outcomes: { [LOGGER_FUZZ]: SUCCEEDED, },
                },),],
              },),
            },);
            expect(verdictOfCheck({ report, id: LOGGER_FUZZ, },).verdict,).toBe('failed',);
            expect(verdictOfCheck({ report, id: LOGGER_FUZZ, },).detail,).toContain(`no result for the job "${job}"`,);
            expect(report.failedJobs,).toStrictEqual([`${job} reported no result`,],);
            expect(report.passed,).toBe(false,);
          },
        },),
        it({
          name: 'answers failed for a check the check chooser ran whose own step did not succeed, naming the outcome it saw',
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
          name: 'answers passed when both Namespace legs of each Rust job published success, though the job stays green',
          fn: async () => {
            for (const id of RUST_CHECKS) {
              const report = rustLegReportOf({
                id,
                matrix: TWO_NAMESPACE_LEGS,
                outcomes: { '1': SUCCEEDED, '2': SUCCEEDED, },
              },);
              expect(report.verdict,).toBe('passed',);
            }
          },
        },),
        it({
          name: 'answers failed when the first Namespace leg is red and the job stayed green',
          fn: async () => {
            for (const id of RUST_CHECKS) {
              const report = rustLegReportOf({
                id,
                matrix: TWO_NAMESPACE_LEGS,
                outcomes: { '1': FAILED, '2': SUCCEEDED, },
              },);
              expect(report.verdict,).toBe('failed',);
              expect(report.detail,).toContain('leg 1 ended "failure"',);
            }
          },
        },),
        it({
          name: 'answers failed when the second Namespace leg is red and the job stayed green',
          fn: async () => {
            for (const id of RUST_CHECKS) {
              const report = rustLegReportOf({
                id,
                matrix: TWO_NAMESPACE_LEGS,
                outcomes: { '1': SUCCEEDED, '2': FAILED, },
              },);
              expect(report.verdict,).toBe('failed',);
              expect(report.detail,).toContain('leg 2 ended "failure"',);
            }
          },
        },),
        it({
          name: 'answers failed when one Namespace leg of a two-leg matrix wrote no outcome, though the job stayed green',
          fn: async () => {
            for (const id of RUST_CHECKS) {
              const report = rustLegReportOf({
                id,
                matrix: TWO_NAMESPACE_LEGS,
                outcomes: { '1': SUCCEEDED, },
              },);
              expect(report.verdict,).toBe('failed',);
              expect(report.detail,).toContain('leg 2 ended "unreported"',);
            }
          },
        },),
        it({
          name: 'answers passed on one Namespace machine only when its one leg succeeded, and failed when that leg is red with the job left green',
          fn: async () => {
            for (const id of RUST_CHECKS) {
              const passed = rustLegReportOf({
                id,
                matrix: ONE_NAMESPACE_LEG,
                outcomes: { '1': SUCCEEDED, },
              },);
              expect(passed.verdict,).toBe('passed',);
              const red = rustLegReportOf({
                id,
                matrix: ONE_NAMESPACE_LEG,
                outcomes: { '1': FAILED, },
              },);
              expect(red.verdict,).toBe('failed',);
              expect(red.detail,).toContain('leg 1 ended "failure"',);
            }
          },
        },),
        it({
          name: 'answers GitHub\'s legs by the job conclusion, without asking for per-leg outcomes',
          fn: async () => {
            for (const id of RUST_CHECKS) {
              const one = rustLegReportOf({
                id,
                matrix: ONE_GITHUB_LEG,
                outcomes: {},
              },);
              expect(one.verdict,).toBe('passed',);
              const two = rustLegReportOf({
                id,
                matrix: TWO_GITHUB_LEGS,
                outcomes: {},
              },);
              expect(two.verdict,).toBe('passed',);
              const red = rustLegReportOf({
                id,
                matrix: TWO_GITHUB_LEGS,
                outcomes: {},
                result: FAILED,
              },);
              expect(red.verdict,).toBe('failed',);
              expect(red.detail,).toContain('ended "failure"',);
            }
          },
        },),
        it({
          name: 'names a matrix that could not be read instead of passing the check',
          fn: async () => {
            for (const id of RUST_CHECKS) {
              const report = rustLegReportOf({
                id,
                matrix: '{not json',
                outcomes: {},
              },);
              expect(report.verdict,).toBe('failed',);
              expect(report.detail,).toContain('could not be read',);
            }
          },
        },),
        it({
          name: 'answers failed when an Oxlint or package-tests Namespace leg is red though the job stayed green',
          fn: async () => {
            for (const id of [OXLINT, PACKAGE_TESTS,]) {
              const red = rustLegReportOf({
                id,
                matrix: ONE_NAMESPACE_LEG,
                outcomes: { '1': FAILED, },
              },);
              expect(red.verdict,).toBe('failed',);
              expect(red.detail,).toContain('leg 1 ended "failure"',);
            }
          },
        },),
        it({
          name: 'answers unreadable for a heavy check whose record could not be read, which the check chooser refuses to run blind',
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
          name: 'answers not-needed for a check the check chooser did not select, which is a decision and never a failure',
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
            // The plan and quick jobs are read outside this list, under `PLAN`, `CHOOSE_CHECKS_RESULT`, `QUICK_RESULT` and
            // `QUICK_OUTPUTS`, because the quick job's checks report their outcomes through its own outputs.
            expect(allJobs(),).toStrictEqual([
              'browser-tests',
              'build-monochromatic-lint',
              'cargo-shadow-suite',
              'closure-rust',
              'container-tests',
              'fs-id-macos',
              'fs-id-windows',
              'fuzz',
              'guard-inspections',
              'heavy-linux',
              'host-evidence-linux',
              'music-player-android-app',
              'music-player-android-device-tests',
              'music-player-desktop-e2e',
              'music-player-desktop-tests',
              'mvm-cli-unit-tests-under-node',
              'oxlint-packages',
              'package-tests',
              'rust-lint',
              'rust-tests',
              'semantic-bridge-macos',
              'semantic-bridge-windows',
              'windows-crate-tests',
              'windows-firewall-tests',
            ],);
            for (const job of allJobs()) expect(job,).not.toBe('quick',);
          },
        },),
      ],
    },),
    //endregion Which jobs it reads
    //region A cancelled job
    describe({
      name: 'a cancelled job',
      children: [
        it({
          name: 'keeps a cancelled job and its planned check red, so a cancelled job is never taken for a later run\'s work',
          fn: async () => {
            /**
             The job the heavy check runs in.
             */
            const job = jobOfCheck({ id: LOGGER_FUZZ, },);
            /**
             The run's answer for a cancelled job carrying the plan's planned check.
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
              },),
            },);
            expect(report.passed,).toBe(false,);
            expect(report.failedJobs,).toStrictEqual([`${job} ended "${CANCELLED}"`,],);
            expect(verdictOfCheck({
              report,
              id: LOGGER_FUZZ,
            },).verdict,).toBe('failed',);
          },
        },),
        it({
          name: 'keeps a cancelled quick job red and names both the missing plan and the quick job',
          fn: async () => {
            /**
             The run's answer for a check chooser that never wrote its plan and a quick job GitHub cancelled.
             */
            const report = verdictOf({
              input: {
                plan: {},
                jobs: [
                  jobOf2({
                    job: CHECK_CHOOSER_JOB,
                    result: CANCELLED,
                  },),
                  jobOf2({
                    job: 'quick',
                    result: CANCELLED,
                  },),
                ],
              },
            },);
            expect(report.passed,).toBe(false,);
            expect(report.problem,).toContain('checks-run',);
            expect(report.failedJobs,).toStrictEqual([
              `choose-checks ended "${CANCELLED}"`,
              `quick ended "${CANCELLED}"`,
            ],);
          },
        },),
        it({
          name: 'keeps a failed job of the check chooser red even when every planned check passed',
          fn: async () => {
            /**
             The run's answer for a check chooser's job that ended red after writing its answers.
             */
            const report = verdictOf({
              input: inputOf2({
                plan: planOf2({
                  planned: [LINT,],
                  reported: [],
                  outcomes: { [LINT]: SUCCEEDED, },
                },),
                named: [jobOf2({
                  job: CHECK_CHOOSER_JOB,
                  result: FAILED,
                },),],
              },),
            },);
            expect(report.passed,).toBe(false,);
            expect(report.failedJobs,).toStrictEqual([`choose-checks ended "${FAILED}"`,],);
            expect(verdictOfCheck({ report, id: LINT, },).verdict,).toBe('passed',);
          },
        },),
      ],
    },),
    //endregion A cancelled job
  ],
},);
