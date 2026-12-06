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
 step of that job failed.

 One result proves nothing on its own: GitHub reports `cancelled` for a job a waiting request replaced and for a job a
 timeout or a person ended, and the steps of a replaced job never ran, so it publishes no outcome at all. The last job
 reads the annotation GitHub wrote on each cancelled job's check run first, and a job counts as replaced only when one of
 those messages is exactly the replacement message for that job's own concurrency group (`replacementOf`). Its checks then
 print as `moved`, and the commit is green unless something else failed (owner, 2026-12-06T17:28Z, "Not red"). Only the
 entry and `ci-push-checks-status-annotations.ts` read anything: `verdictOf` reads nothing from the environment, so a case
 drives the comparison with the plan, the jobs and the annotations it writes down.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type PushCheck,
} from './ci-push-checks-types.ts';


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
 The job result GitHub reports for a job a higher-priority waiting request took the runner of.

 GitHub documents four results a needed job reports: `success`, `failure`, `cancelled` and `skipped`. A replacement and a
 cancel both end a job `cancelled`, so the result alone can never tell them apart; the job's own annotation is what does.
 */
export const CANCELLED_JOB_RESULT = 'cancelled';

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
 The run's own names, which are the GitHub variables the workflow's concurrency groups are built from.

 A job's group is `${{ github.workflow }}-<job>-${{ github.event_name }}-${{ github.ref }}`, and GitHub writes that group,
 filled in, into the annotation on the job a waiting request replaced; so the job that judges the run needs the same
 three names, plus the two the annotation read is addressed with.
 */
export type RunIdentity = {
  /**
   `GITHUB_WORKFLOW`, the workflow's `name:`.
   */
  readonly workflow: string;
  /**
   `GITHUB_EVENT_NAME`, the event this run was started by.
   */
  readonly event: string;
  /**
   `GITHUB_REF`, the ref this run was started for.
   */
  readonly ref: string;
  /**
   `GITHUB_REPOSITORY`, as `<owner>/<repository>`.
   */
  readonly repository: string;
  /**
   `GITHUB_RUN_ID`, this run's own identifier, whose jobs the annotation read is addressed through.
   */
  readonly runId: string;
};

/**
 What one cancelled job's annotations say, or why nobody could read them.

 `read` holds the message of every annotation GitHub wrote on the job's check run, word for word. `unread` is a read that
 failed or was refused, and it is never the same as `read` with no messages: one means nobody can tell whether the job was
 replaced, the other means the job carries no annotation at all.
 */
export type AnnotationRead =
  | {
    readonly kind: 'read';
    /**
     Every annotation's own message, in the order the API listed them.
     */
    readonly messages: readonly string[];
  }
    | {
      readonly kind: 'unread';
      /**
       What the read refused with, for the reason line.
       */
      readonly message: string;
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
  /**
   The run's own names, which every job's concurrency group is built from.
   */
  readonly run: RunIdentity;
  /**
   What each cancelled job's annotations say, by job id. A job that was not cancelled has no entry, because nothing
   happened to it that the message could explain.
   */
  readonly annotations: Readonly<Record<string, AnnotationRead>>;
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

//region A job GitHub replaced while it waited

/**
 One job's concurrency group, as the workflow's own expression builds it.

 @param names - the run's names and the job's id

 @returns the group, as `push-checks-heavy-linux-push-refs/heads/main`

 @example
 ```ts
 concurrencyGroupOf({ workflow: 'push-checks', job: 'heavy-linux', event: 'push', ref: 'refs/heads/main' });
 ```
 */
export function concurrencyGroupOf(names: RunIdentity & { readonly job: string; },): string {
  /**
   The four parts of the group, in the order the workflow's expression writes them.
   */
  const parts = [
    names.workflow,
    names.job,
    names.event,
    names.ref,
  ];
  return parts.join('-',);
}

/**
 The words GitHub puts in the annotation of the job a waiting request replaced, up to the job's own concurrency group.

 Copied from a real capture: run 47677572586's heavy Linux check run 146172162060 answers exactly one annotation, whose
 message is `Canceling since a higher priority waiting request for push-checks-heavy-linux-push-refs/heads/main exists`
 (`gh api repos/Aquaticats/Monochromatic/check-runs/146172162060/annotations`, read 2026-12-06).
 */
const REPLACEMENT_LEAD = 'Canceling since a higher priority waiting request for ';
/**
 The word the replacement annotation ends with, after the job's own concurrency group.
 */
const REPLACEMENT_TAIL = ' exists';

/**
 The words GitHub puts in the annotation of the job a waiting request replaced.

 @param group - the job's own concurrency group

 @returns the message, word for word

 @example
 ```ts
 replacementMessageOf({ group: 'push-checks-heavy-linux-push-refs/heads/main' });
 ```
 */
export function replacementMessageOf({ group, }: { readonly group: string; },): string {
  return `${REPLACEMENT_LEAD}${group}${REPLACEMENT_TAIL}`;
}

/**
 What one job's own answer says about a replacement.

 `replaced` is a job GitHub took off the queue because a higher-priority waiting request held the group; `why` is the
 sentence a reader gets for a cancelled job that is not one, so a timed-out or hand-cancelled job keeps its reason.
 */
export type JobReplacement =
  | {
    readonly replaced: true;
  }
    | {
      readonly replaced: false;
      /**
       Why this job is not a replaced one, in words a reader acts on.
       */
      readonly why: string;
    };

/**
 The jobs of the run whose result is `cancelled`, which are the only ones this program has a question to ask GitHub about.

 The quick job is left out: it takes no concurrency group, so no waiting request can replace it and there is no annotation
 to read.

 @param input - the plan's answers and every job's own answer

 @returns each cancelled job's id, in the order the input lists them

 @example
 ```ts
 cancelledJobsOf({ input }); // ['heavy-linux']
 ```
 */
export function cancelledJobsOf({ input, }: { readonly input: StatusInput; },): readonly string[] {
  /**
   The jobs GitHub reported as cancelled, in the order the input lists them.
   */
  const cancelled: string[] = [];
  for (const job of input.jobs) {
    if (job.result !== CANCELLED_JOB_RESULT) continue;
    // The quick job takes no concurrency group, so nothing can have replaced it and there is no annotation to read.
    if (job.job === QUICK_JOB) continue;
    cancelled.push(job.job,);
  }
  return cancelled;
}

/**
 One job's annotations as a reader sees them: the messages in one line, each quoted.

 @param messages - each annotation's own message

 @returns the messages, quoted and separated

 @example
 ```ts
 quotedOf({ messages: ['a', 'b'] }); // '"a"; "b"'
 ```
 */
function quotedOf({ messages, }: { readonly messages: readonly string[]; },): string {
  return messages.map(function quoted(message: string,): string {
    return `"${message}"`;
  },)
    .join('; ',);
}

/**
 One job's own answer, out of the plan's input.

 @param input - the comparison's input

 @param job - the job's id, as the workflow spells it

 @returns the answer, or `present: false` when the workflow handed none

 @example
 ```ts
 answerFor({ input, job: 'heavy-linux' });
 ```
 */
function answerFor({
  input,
  job,
}: {
  readonly input: StatusInput;
  readonly job: string;
},): Absence<JobAnswer> {
  for (const candidate of input.jobs) {
    if (candidate.job === job) return present(candidate,);
  }
  return NOTHING_FOUND;
}

/**
 Whether one job is a job GitHub replaced, and when it is not, why it stays red.

 GitHub ends a replaced job and a hand-cancelled job with the same result, so the result alone proves nothing: only the
 job's own annotation does, and only when it is exactly the replacement message for that job's own concurrency group.
 Anything else, including a read that failed, is a job nobody can call replaced, and it keeps the run red.

 @param input - the comparison's input, whose jobs and run's names decide the answer

 @param job - the job's id, as the workflow spells it

 @returns the answer for that job

 @example
 ```ts
 replacementOf({ input, job: 'heavy-linux' }); // { replaced: true }
 ```
 */
export function replacementOf({
  input,
  job,
}: {
  readonly input: StatusInput;
  readonly job: string;
},): JobReplacement {
  if (job === QUICK_JOB) {
    return {
      replaced: false,
      why: 'the quick job takes no concurrency group, so no waiting request can replace it',
    };
  }
  /**
   The job's own answer, which the workflow hands over for every job the catalogue names.
   */
  const found = answerFor({
    input,
    job,
  },);
  if (!found.present) {
    return {
      replaced: false,
      why: `the workflow handed no answer for the job ${job}`,
    };
  }
  /**
   What that job's own result is.
   */
  const { result, } = found.value;
  if (result !== CANCELLED_JOB_RESULT) {
    return {
      replaced: false,
      why: `its result is "${result === '' ? 'unreported' : result}", not "${CANCELLED_JOB_RESULT}"`,
    };
  }
  /**
   The group GitHub builds this job's own concurrency group from, which the replacement message names.
   */
  const group = concurrencyGroupOf({
    ...input.run,
    job,
  },);
  /**
   What the annotations of this job say, as the last job's own reads left them.
   */
  const annotation = input.annotations[job];
  if (annotation === undefined) {
    return {
      replaced: false,
      why: `nothing read its annotations, and GitHub's replacement message for the concurrency group ${group} is what would say a later run took its place`,
    };
  }
  if (annotation.kind === 'unread') {
    return {
      replaced: false,
      why: `its annotations could not be read (${annotation.message}), so nothing can say whether GitHub replaced it`,
    };
  }
  /**
   The messages GitHub wrote on this job's check run, which the replacement message is looked for among.
   */
  const { messages, } = annotation;
  /**
   The message GitHub writes for this job's own group when a higher-priority waiting request takes its place.
   */
  const expected = replacementMessageOf({ group, },);
  if (messages.includes(expected,)) return { replaced: true, };
  if (messages.length === 0) {
    return {
      replaced: false,
      why: `it carries no annotation at all, and GitHub's replacement message for the concurrency group ${group} is what would say a later run took its place`,
    };
  }
  return {
    replaced: false,
    why: `its annotations are not GitHub's replacement message for the concurrency group ${group}: ${quotedOf({ messages, },)}`,
  };
}


//endregion A job GitHub replaced while it waited

//region The comparison

/**
 What one check's answer is.

 `passed` is a check that ran and did. `not-needed` is a check the plan did not select at this head. `moved` is one whose
 job GitHub replaced while it waited, so a later run of the same workflow covers it. `failed` is one that ran and did not,
 and `unreadable` is one whose last passed commit no run could be read for.
 */
export type CheckVerdict = 'passed' | 'not-needed' | 'moved' | 'failed' | 'unreadable';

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
   The checks a later run covers, because GitHub replaced the waiting job that would have run them.
   */
  readonly moved: number;
  /**
   Whether the run is green: the plan was read, every planned check passed or moved to a later run, and no job concluded
   a failure outside its checks.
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
  /**
   Whether the job this check belongs to is a job GitHub took off the queue, which is the one case where a check nobody
   reported did not fail.
   */
  const replacement = replacementOf({
    input,
    job: check.job,
  },);
  if (replacement.replaced) {
    return {
      id: check.id,
      verdict: 'moved',
      detail: `${reason}. GitHub replaced the waiting job ${check.job} with a later run of this workflow, whose annotation says so word for word, so this check runs in a later run: a later run covers it, and nothing about it failed at this commit.`,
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
   Every job the runner reports as something other than a pass or a skip, which is a failure outside the check steps this
   program compares.

   A job GitHub replaced is left out, because the checks of that job are the later run's to answer; every other cancelled
   job is named with the reason it stays red, which is the sentence the annotation reader refused with or the messages it
   found.
   */
  /**
   One line per job that did not pass and was not replaced, which is what the step prints to standard error.
   */
  const failedJobs: string[] = [];
  for (const job of input.jobs) {
    if ((job.result === SUCCEEDED) || (job.result === SKIPPED)) continue;
    /**
     What this job's own answer says about a replacement, which decides whether it is a failure at all.
     */
    const replacement = replacementOf({
      input,
      job: job.job,
    },);
    if (replacement.replaced) continue;
    if (job.result !== CANCELLED_JOB_RESULT) {
      failedJobs.push(`${job.job} ended "${job.result}"`,);
      continue;
    }
    failedJobs.push(`${job.job} ended "${CANCELLED_JOB_RESULT}", and ${replacement.why}`,);
  }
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
      return ((report.verdict === 'passed') || (report.verdict === 'failed') || (report.verdict === 'moved'));
    },).length,
    notNeeded: checks.filter(function isNotNeeded(report: CheckReport,): boolean {
      return report.verdict === 'not-needed';
    },).length,
    moved: checks.filter(function isMoved(report: CheckReport,): boolean {
      return report.verdict === 'moved';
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
 The run's own names, read from the variables the workflow leaves to every step.

 A variable that is not set answers an empty string, and no replacement message then names the group built from it, so a
 cancelled job stays red instead of passing on a guess.

 @returns the five names

 @example
 ```ts
 runOf(); // { workflow: 'push-checks', event: 'push', ref: 'refs/heads/main', ... }
 ```
 */
export function runOf(): RunIdentity {
  /**
   The five names the workflow leaves to every step, each of which GitHub sets to nothing when it names nothing.
   */
  const {
    GITHUB_WORKFLOW,
    GITHUB_EVENT_NAME,
    GITHUB_REF,
    GITHUB_REPOSITORY,
    GITHUB_RUN_ID,
  } = process.env;
  return {
    workflow: GITHUB_WORKFLOW ?? '',
    event: GITHUB_EVENT_NAME ?? '',
    ref: GITHUB_REF ?? '',
    repository: GITHUB_REPOSITORY ?? '',
    runId: GITHUB_RUN_ID ?? '',
  };
}

/**
 Reads the plan and the jobs from the variables the workflow gives this step.

 `annotations` starts empty: the job's own reads of a cancelled job's annotations fill it before the comparison, and a case
 that never fills it sees every cancelled job as unexplained instead of as replaced.

 @returns the plan's answers, every job's own answer and the run's own names

 @example
 ```ts
 const input = inputOf();
 ```
 */
export function inputOf(): StatusInput {
  return {
    plan: recordOf({ text: process.env['PLAN'] ?? '', },),
    run: runOf(),
    annotations: {},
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
