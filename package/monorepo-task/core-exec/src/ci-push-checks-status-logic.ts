/**
 The last job of `.github/workflows/push-checks.yml`: what the plan said would run, compared with what the jobs concluded,
 and the one status the commit gets.

 The quick job never fails on a check's result, so a red check would otherwise end a green run: every check step carries
 `continue-on-error`, and a step's `continue-on-error` is what makes the jobs API report a failing step as `success`
 (measured in `advisory-core.yml` run 47659907688). Every job publishes each of its checks' own step outcomes, and this
 program compares them with the plan's `check-<id>-runs` and `check-<id>-fail` answers: a planned check that did not pass
 is the run's failure, and so is a check whose record could not be read, which the plan refuses to run at all.

 The entry beside this module, `ci-push-checks-status.ts`, reads `PLAN`, the quick job's own outputs as JSON, and, per
 job, `<JOB>_RESULT` and `<JOB>_OUTPUTS`, both as the workflow's `env` writes them from `needs`. The quick job is
 compared like every other job: its checks report through `PLAN`, so its own result is the only part of it that says a
 step of that job failed. Nothing here reads the environment, so a case drives the comparison with the plan and the jobs
 it writes down.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';


//region The words the answer is written in

/**
 The word the plan writes for a check it runs.
 */
const PLANNED = 'true';

/**
 The outcome a step and a job report when their own work carried through.
 */
const SUCCEEDED = 'success';

/**
 The job result a job reports when its `if` did not select it.
 */
const SKIPPED = 'skipped';

/**
 The key the plan's answers name one check's decision under.
 */
const RUNS_KEY_LEAD = 'check-';
/**
 The key the plan's answers name one check's decision under, as its last part.
 */
const RUNS_KEY_TAIL = '-runs';
/**
 The key the plan's answers name a check's unreadable record under.
 */
const FAIL_KEY_TAIL = '-fail';
/**
 The key the plan's answers name a check's reason under.
 */
const REASON_KEY_TAIL = '-reason';
/**
 The key a job publishes one check's own step outcome under.
 */
const OUTCOME_KEY_TAIL = '-outcome';

/**
 The job that holds the plan and the quick checks, as `jobs.<id>` spells it.

 Its own conclusion is the one part of a run no check's outcome carries: a setup step of that job that failed ends it
 red without any check step reporting a failure, so the comparison reads it like any other job's result.
 */
const QUICK_JOB = 'quick';

/**
 The ends of the two variables the workflow gives each job.
 */
const JOB_RESULT_SUFFIX = '_RESULT';
/**
 The end of the variable a job's outputs reach this program in.
 */
const JOB_OUTPUTS_SUFFIX = '_OUTPUTS';

//endregion The words the answer is written in

//region Reading what the workflow hands over

/**
 The name of the variable one job's result or outputs reaches this program in.

 @param job - the job's id, as `jobs.<id>` spells it

 @param suffix - what the variable carries, one of the two suffixes above

 @returns the variable's name

 @example
 ```ts
 jobVariableOf({ job: 'env-local-json-host', suffix: '_RESULT' }); // 'ENV_LOCAL_JSON_HOST_RESULT'
 ```
 */
export function jobVariableOf({
  job,
  suffix,
}: {
  readonly job: string;
  readonly suffix: string;
},): string {
  return `${job.toUpperCase()
    .replaceAll('-', '_',)}${suffix}`;
}

/**
 One job's own answer, as the workflow hands it over.

 `result` is the job's conclusion and `outputs` holds the job's `outputs` block, in which every check of that job
 publishes its own step outcome under `<id>-outcome`.
 */
export type JobAnswer = {
  /**
   The job's id, as `jobs.<id>` spells it.
   */
  readonly job: string;
  /**
   The conclusion the runner reports for the job.
   */
  readonly result: string;
  /**
   The job's own outputs.
   */
  readonly outputs: Readonly<Record<string, string>>;
};

/**
 The plan's answers and every job's own answer.

 A caller builds this from the variables the last job is given; a test builds it from literals.
 */
export type StatusInput = {
  /**
   The quick job's outputs, which hold the plan's answers and the quick checks' own outcomes.
   */
  readonly plan: Readonly<Record<string, string>>;
  /**
   Every job except the quick one and this one.
   */
  readonly jobs: readonly JobAnswer[];
};

/**
 The JSON of one variable's value, or an empty object when the variable is unset or holds something else.

 An unread answer is never made up: a variable a run did not set answers no keys, and the comparison below then reports
 the check that needed it.

 @param text - the variable's value

 @returns the object it holds, or nothing

 @example
 ```ts
 recordOf({ text: '{"checks-run":"lint"}' }); // { 'checks-run': 'lint' }
 ```
 */
export function recordOf({ text, }: { readonly text: string; },): Readonly<Record<string, string>> {
  if (text.trim() === '') return {};
  /**
   The parsed value, or nothing when the variable does not hold JSON.
   */
  let parsed: unknown;
  try {
    parsed = JSON.parse(text,);
  }
  catch (error) {
    // A variable that is not JSON answers no keys; nothing about the text reaches the log, which is the run's own.
    return String(error,).length === 0 ? {} : {};
  }
  if (((typeof parsed) !== 'object') || (parsed === null)) return {};
  /**
   The answer's own entries, with every value as the text the workflow wrote.
   */
  const entries: Record<string, string> = {};
  for (const [key, value,] of Object.entries(parsed,)) {
    entries[key] = (typeof value) === 'string' ? value : JSON.stringify(value,);
  }
  return entries;
}

//endregion Reading what the workflow hands over

//region The comparison

/**
 What one check's answer is.

 `passed` is a check that ran and did. `not-needed` is a check the plan did not select at this head. `failed` is one that
 ran and did not, and `unreadable` is one whose last passed commit no run could be read for.
 */
export type CheckVerdict = 'passed' | 'not-needed' | 'failed' | 'unreadable';

/**
 One check, and what the plan and the jobs said about it.
 */
export type CheckReport = {
  /**
   The check's own id.
   */
  readonly id: string;
  /**
   What its answer is.
   */
  readonly verdict: CheckVerdict;
  /**
   Why, in words a reader acts on.
   */
  readonly detail: string;
};

/**
 What the whole run's answer is.
 */
export type RunReport = {
  /**
   One line per check, in the catalogue's order.
   */
  readonly checks: readonly CheckReport[];
  /**
   One line per job whose conclusion is a failure, which is a job that failed outside any check's own result.
   */
  readonly failedJobs: readonly string[];
  /**
   The checks the plan said it would run, which is what the summary line counts.
   */
  readonly planned: number;
  /**
   The checks the plan did not need at this head.
   */
  readonly notNeeded: number;
  /**
   Whether the run is green: every planned check passed, every job concluded without a failure, and the plan was read.
   */
  readonly passed: boolean;
  /**
   What was wrong with the run as a whole, when anything was.
   */
  readonly problem: string;
};

/**
 The value the plan writes for a check it must report as failed rather than run.

 @param plan - the plan's answers

 @param id - the check's id

 @returns whether its record could not be read

 @example
 ```ts
 reportedFailed({ plan, id: 'logger-fuzz' });
 ```
 */
function reportedFailed({
  plan,
  id,
}: {
  readonly plan: Readonly<Record<string, string>>;
  readonly id: string;
},): boolean {
  return (plan[`${RUNS_KEY_LEAD}${id}${FAIL_KEY_TAIL}`] ?? '') === PLANNED;
}

/**
 Whether the plan selected one check at this head.

 @param plan - the plan's answers

 @param id - the check's id

 @returns whether the check must run

 @example
 ```ts
 planned({ plan, id: 'lint' });
 ```
 */
function planned({
  plan,
  id,
}: {
  readonly plan: Readonly<Record<string, string>>;
  readonly id: string;
},): boolean {
  return (plan[`${RUNS_KEY_LEAD}${id}${RUNS_KEY_TAIL}`] ?? '') === PLANNED;
}

/**
 The outcome one check's own step reported, from the job that ran it.

 @param input - the plan's answers and every job's own answer

 @param check - the check whose outcome is read

 @returns the outcome, or nothing when no job published one

 @example
 ```ts
 outcomeOf({ input, check }); // 'success'
 ```
 */
function outcomeOf({
  input,
  check,
}: {
  readonly input: StatusInput;
  readonly check: PushCheck;
},): string {
  if (check.job === QUICK_JOB) return input.plan[`${check.id}${OUTCOME_KEY_TAIL}`] ?? '';
  for (const job of input.jobs) {
    if (job.job !== check.job) continue;
    return job.outputs[`${check.id}${OUTCOME_KEY_TAIL}`] ?? '';
  }
  return '';
}

/**
 What one check's answer is, from the plan and the outcome its own step reported.

 @param input - the plan's answers and every job's own answer

 @param check - the check being judged

 @returns its answer and the words a reader acts on

 @example
 ```ts
 reportOf({ input, check: CHECK_CATALOGUE[0] });
 ```
 */
export function reportOf({
  input,
  check,
}: {
  readonly input: StatusInput;
  readonly check: PushCheck;
},): CheckReport {
  /**
   What the plan's own line for this check said.
   */
  const reason = input.plan[`${RUNS_KEY_LEAD}${check.id}${REASON_KEY_TAIL}`] ?? 'the plan gave no reason';
  if (reportedFailed({
    plan: input.plan,
    id: check.id,
  },)) {
    return {
      id: check.id,
      verdict: 'unreadable',
      detail: `${reason}. Nothing was run for it: a check whose last passed commit no read could settle must not run blind, and the Actions API read has to be fixed before its next run can tell anything.`,
    };
  }
  if (!planned({
    plan: input.plan,
    id: check.id,
  },)) {
    return {
      id: check.id,
      verdict: 'not-needed',
      detail: reason,
    };
  }
  /**
   The outcome the check's own step reported.
   */
  const outcome = outcomeOf({
    input,
    check,
  },);
  if (outcome === SUCCEEDED) {
    return {
      id: check.id,
      verdict: 'passed',
      detail: reason,
    };
  }
  return {
    id: check.id,
    verdict: 'failed',
    detail: `${reason}. Its own step ended "${outcome === '' ? 'unreported' : outcome}", so the job it belongs to did not carry it through; read that job's log.`,
  };
}

/**
 The whole run's answer: every check's verdict, the jobs that failed, and whether the commit is green.

 The plan itself must have been read: a run whose plan step wrote nothing has no list to compare, and calling that green
 would hide exactly the failure the last job exists to report.

 @param input - the plan's answers and every job's own answer

 @returns each check's verdict, the failed jobs and the run's own verdict

 @example
 ```ts
 verdictOf({ input: { plan, jobs } });
 ```
 */
export function verdictOf({ input, }: { readonly input: StatusInput; },): RunReport {
  /**
   The plan's own list of the checks it would run, which is the first thing every answer is compared with.
   */
  const planRead = (input.plan['checks-run'] ?? undefined) !== undefined;
  /**
   Each check's answer, in the catalogue's order.
   */
  const checks = CHECK_CATALOGUE.map(function report(check: PushCheck,): CheckReport {
    return reportOf({
      input,
      check,
    },);
  },);
  /**
   Every job the runner reports as a failure, which is a failure outside the check steps this program compares.
   */
  const failedJobs = input.jobs.filter(function isFailed(job: JobAnswer,): boolean {
    return (job.result !== SUCCEEDED) && (job.result !== SKIPPED);
  },)
    .map(function name(job: JobAnswer,): string {
      return `${job.job} ended "${job.result}"`;
    },);
  /**
   The checks whose answer is not a pass and not a decision the plan made on purpose.
   */
  const failed = checks.filter(function isFailedCheck(report: CheckReport,): boolean {
    return ((report.verdict === 'failed') || (report.verdict === 'unreadable'));
  },);
  return {
    checks,
    failedJobs,
    planned: checks.filter(function isPlanned(report: CheckReport,): boolean {
      return ((report.verdict === 'passed') || (report.verdict === 'failed'));
    },).length,
    notNeeded: checks.filter(function isNotNeeded(report: CheckReport,): boolean {
      return report.verdict === 'not-needed';
    },).length,
    passed: planRead && (failed.length === 0) && (failedJobs.length === 0),
    problem: planRead
      ? ''
      : 'The plan step wrote no checks-run line, so nothing says what this run had to prove. Read the quick job\'s log.',
  };
}

//endregion The comparison

//region The step

/**
 Reads the plan and the jobs from the variables the workflow gives this step.

 @returns the plan's answers and every job's own answer

 @example
 ```ts
 const input = inputOf();
 ```
 */
export function inputOf(): StatusInput {
  return {
    plan: recordOf({ text: process.env['PLAN'] ?? '', },),
    jobs: [
      // The quick job's own conclusion: every one of its checks reports through `PLAN`, so only its result tells the
      // comparison that a step of that job itself failed.
      {
        job: QUICK_JOB,
        result: process.env[jobVariableOf({
          job: QUICK_JOB,
          suffix: JOB_RESULT_SUFFIX,
        },)] ?? '',
        outputs: {},
      },
      ...allJobs().map(function read(job: string,): JobAnswer {
        return {
          job,
          result: process.env[jobVariableOf({
            job,
            suffix: JOB_RESULT_SUFFIX,
          },)] ?? '',
          outputs: recordOf({
            text: process.env[jobVariableOf({
              job,
              suffix: JOB_OUTPUTS_SUFFIX,
            },)] ?? '',
          },),
        };
      },),
    ],
  };
}

/**
 Every job the workflow hands this step an answer for: every job the catalogue's checks run in, except the quick job
 itself, which is the one that holds the plan, and this one.

 @returns each job's id, sorted so the summary reads in one order

 @example
 ```ts
 allJobs(); // ['env-local-json-container', 'env-local-json-host', ...]
 ```
 */
export function allJobs(): readonly string[] {
  /**
   Every job the catalogue names, without the quick job.
   */
  const jobs = new Set<string>();
  for (const check of CHECK_CATALOGUE) {
    if (check.job !== QUICK_JOB) jobs.add(check.job,);
  }
  return [...jobs,].toSorted(function byId(left: string, right: string,): number {
    return left.localeCompare(right,);
  },);
}
