/**
 The last job of `.github/workflows/push-checks.yml`: what the plan said would run compared with what the jobs concluded,
 and the one status the finishing run's commit gets.

 Every check step carries `continue-on-error`, so that the checks and record steps behind it still run, and the job's
 last step (`ci-push-checks-job-gate.ts`) turns the job red once they have. Every job publishes each of its checks' own
 step outcomes, and this program compares them with the plan's `check-<id>-runs` and `check-<id>-fail` answers: a planned
 check that did not pass is the run's failure, and so is a check whose record could not be read, which the plan refuses to
 run at all.

 A check's own step outcome is its answer. A job that carries several checks ends red when any of them fails, so its
 conclusion says nothing about one of them. A sharded check, for which the plan writes `check-<id>-matrix`, takes its
 job's conclusion too: a failed shard turns the job red on GitHub's machines and in every other sharded job, while the
 two Rust jobs keep their last step green on a Namespace machine so that Namespace keeps their cache volumes. Those two
 jobs publish each Namespace leg's outcome under `<id>-outcome-<shard>`, and this program asks for each Namespace leg the
 plan's matrix names, failing one that wrote none. A leg on a GitHub machine that is red turns the job red, and the job's
 conclusion answers for all of those legs together. The other sharded jobs publish one `<id>-outcome`, which says what
 one shard did, so the conclusion says what all of them did. A job conclusion the workflow did not hand over is never
 read as a pass.

 The workflow runs one whole run at a time per event and ref, and a newer pending run replaces only the waiting run
 before any of its jobs start. A run that starts therefore keeps every job it selected, and no job is replaced while it
 waits: a job whose result is anything other than `success` or `skipped` is the run's own failure, and no annotation read
 can turn it green.

 The entry beside this module, `ci-push-checks-status.ts`, reads `PLAN`, the plan job's own outputs as JSON, and, per
 job, `<JOB>_RESULT` and `<JOB>_OUTPUTS`, both as the workflow's `env` writes them from `needs`. The plan job and the
 quick job are compared like every other job: the plan's answers report through `PLAN`, and each job's own conclusion
 and outputs say whether its steps carried their checks through. `verdictOf` reads nothing from the environment, so a
 case drives the comparison with the plan and the jobs it writes down.

 @module
 */

import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';
import { MOST_NAMESPACE_LEGS, } from './ci-push-checks-where-the-rust-jobs-run.ts';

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
 The job results that let a sharded check keep the verdict its published step outcome reported.
 */
const THROUGH_JOB_RESULTS: ReadonlySet<string> = new Set([
  SUCCEEDED,
  SKIPPED,
],);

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
 The key the plan's answers name a sharded check's matrix under, as its last part.
 */
const MATRIX_KEY_TAIL = '-matrix';
/**
 The checks whose job keeps its last step green on a Namespace machine, so every matrix leg publishes its outcome under a
 name with its shard number instead of one name the last leg would override.
 */
const LEG_OUTCOME_CHECKS: ReadonlySet<string> = new Set([
  'rust-lint',
  'rust-tests',
],);

/**
 The job that holds the plan, as `jobs.<id>` spells it.

 Its own conclusion is the one part of a run no check's outcome carries: a step of that job that failed ends it red
 without any check step reporting a failure, so the comparison reads it like any other job's result.
 */
export const PLAN_JOB = 'plan';

/**
 The job that holds the quick checks, as `jobs.<id>` spells it.

 Its own conclusion is read like the plan job's: a step of that job that failed ends it red without any check step
 reporting a failure. Its outputs hold the quick checks' own step outcomes.
 */
export const QUICK_JOB = 'quick';

//endregion The words the answer is written in

//region Reading what the workflow hands over

/**
 One job's own answer, as the workflow hands it over.

 `result` is the job's conclusion and `outputs` holds the job's `outputs` block, in which every check of that job
 publishes its own step outcome under `<id>-outcome`, and the two Rust checks publish each Namespace leg's under
 `<id>-outcome-<shard>`.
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
   The plan job's outputs, which hold the plan's answers.
   */
  readonly plan: Readonly<Record<string, string>>;
  /**
   Every job except the plan one, the quick one and this one.
   */
  readonly jobs: readonly JobAnswer[];
};

//endregion Reading what the workflow hands over

//region The comparison

/**
 What one check's answer is.

 `passed` is a check that ran and did. `not-needed` is a check the plan did not select at this head. `failed` is one that
 ran and did not, or whose job never carried it through. `unreadable` is one whose last passed commit no run could be
 read for.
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
   The job that runs it, as `jobs.<id>` spells it, which is where a reader looks.
   */
  readonly job: string;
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
   One line per job that neither passed nor was skipped, whether a check in it failed or something around them did.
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
   Whether the run is green: the plan was read, every planned check passed, and no job concluded a failure outside its
   checks.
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
  for (const job of input.jobs) {
    if (job.job !== check.job) continue;
    return job.outputs[`${check.id}${OUTCOME_KEY_TAIL}`] ?? '';
  }
  return '';
}

/**
 The outcomes one check's job published for the legs its matrix names.

 @param input - the plan's answers and every job's own answer

 @param check - the check whose leg outcomes are read

 @returns each leg's outcome by shard number, or an empty map when no job published any

 @example
 ```ts
 legOutcomesOf({ input, check }); // Map { 1 => 'success', 2 => 'success' }
 ```
 */
function legOutcomesOf({
  input,
  check,
}: {
  readonly input: StatusInput;
  readonly check: PushCheck;
},): ReadonlyMap<number, string> {
  /**
   The outcomes found on the job's outputs.
   */
  const outcomes = new Map<number, string>();
  /**
   The prefix every Namespace leg's outcome name starts with.
   */
  const lead = `${check.id}${OUTCOME_KEY_TAIL}-`;
  for (const job of input.jobs) {
    if (job.job !== check.job) continue;
    for (const [key, outcome,] of Object.entries(job.outputs,)) {
      if (!key.startsWith(lead,)) continue;
      /**
       The shard number the rest of the name writes.
       */
      const shard = Number(key.slice(lead.length,),);
      if ((!Number.isSafeInteger(shard,)) || (shard < 1)) continue;
      outcomes.set(
        shard,
        outcome,
      );
    }
    return outcomes;
  }
  return outcomes;
}

/**
 What reading a check's matrix answered: the shard numbers of its Namespace legs, or what could not be read.
 */
type NamespaceLegsRead =
  | {
    readonly read: true;
    readonly shards: readonly number[];
  }
  | {
    readonly read: false;
    readonly problem: string;
  };

/**
 The shard numbers the plan's matrix marks as Namespace legs for a check.

 @param input - the plan's answers and every job's own answer

 @param id - the check's id

 @returns each Namespace leg's shard number, or what could not be read

 @example
 ```ts
 legShardsOf({ input, id: 'rust-tests' }); // { read: true, shards: [1, 2] }
 ```
 */
function legShardsOf({
  input,
  id,
}: {
  readonly input: StatusInput;
  readonly id: string;
},): NamespaceLegsRead {
  /**
   The plan's matrix text for this check.
   */
  const text = input.plan[`${RUNS_KEY_LEAD}${id}${MATRIX_KEY_TAIL}`];
  if (text === undefined) return {
    read: false,
    problem: `the plan wrote no check-${id}-matrix`,
  };
  try {
    /**
     The matrix as the plan wrote it.
     */
    const parsed: unknown = JSON.parse(text,);
    if (!Array.isArray(parsed,)) return {
      read: false,
      problem: `the plan's check-${id}-matrix is not a JSON list`,
    };
    /**
     The Namespace legs' shard numbers read so far.
     */
    const shards: number[] = [];
    for (const leg of parsed as readonly unknown[]) {
      if (((typeof leg) !== 'object')
        || (leg === null)
        || (!('namespace' in leg))
        || (!('shard' in leg))) continue;
      /**
       Whether this leg runs on a Namespace machine, as the matrix wrote it.
       */
      const namespace: unknown = leg.namespace;
      if (namespace !== true) continue;
      /**
       The shard number this leg names, as the matrix wrote it.
       */
      const shard: unknown = leg.shard;
      if (((typeof shard) !== 'number')
        || (!Number.isSafeInteger(shard,))
        || (shard < 1)) return {
        read: false,
        problem: `a Namespace leg of check-${id}-matrix names no shard number`,
      };
      shards.push(shard,);
    }
    if (shards.length > MOST_NAMESPACE_LEGS) return {
      read: false,
      problem: `its matrix names ${String(shards.length,)} Namespace legs, more than the ${String(MOST_NAMESPACE_LEGS,)} the workflow publishes outcomes for`,
    };
    return {
      read: true,
      shards,
    };
  }
  catch (error) {
    return {
      read: false,
      problem: `the plan's check-${id}-matrix could not be read: ${String(error,)}`,
    };
  }
}

/**
 The conclusion the job that carries one check reported, or an empty string when the input names no such job.

 @param input - the plan's answers and every job's own answer

 @param check - the check whose job is read

 @returns the job's result, or an empty string when no job answer names it

 @example
 ```ts
 jobResultOf({ input, check }); // 'failure'
 ```
 */
function jobResultOf({
  input,
  check,
}: {
  readonly input: StatusInput;
  readonly check: PushCheck;
},): string {
  for (const job of input.jobs) {
    if (job.job !== check.job) continue;
    return job.result;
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
  /**
   What every answer about this check starts with.
   */
  const named = {
    id: check.id,
    job: check.job,
  };
  if (reportedFailed({
    plan: input.plan,
    id: check.id,
  },)) {
    return {
      ...named,
      verdict: 'unreadable',
      detail: `${reason}. Nothing was run for it: a check whose last passed commit no read could settle must not run blind, and the Actions API read has to be fixed before its next run can tell anything.`,
    };
  }
  if (!planned({
    plan: input.plan,
    id: check.id,
  },)) {
    return {
      ...named,
      verdict: 'not-needed',
      detail: reason,
    };
  }
  if (LEG_OUTCOME_CHECKS.has(check.id,)) {
    /**
     The plan's matrix read for this check's Namespace legs.
     */
    const legs = legShardsOf({
      input,
      id: check.id,
    },);
    if (!legs.read) {
      return {
        ...named,
        verdict: 'failed',
        detail: `${reason}. ${legs.problem}, so nothing says its Namespace legs carried the check through; read the plan's matrix.`,
      };
    }
    /**
     The outcomes the job published for its Namespace legs.
     */
    const legOutcomes = legOutcomesOf({
      input,
      check,
    },);
    for (const shard of legs.shards) {
      /**
       What this Namespace leg reported, or an empty string when it wrote none.
       */
      const outcome = legOutcomes.get(shard,)
        ?? '';
      if (outcome !== SUCCEEDED) {
        return {
          ...named,
          verdict: 'failed',
          detail: `${reason}. Its Namespace leg ${String(shard,)} ended "${outcome === '' ? 'unreported' : outcome}", so the job it belongs to did not carry that leg through; read that job's log.`,
        };
      }
    }
  }
  else {
    /**
     The outcome the check's own step reported.
     */
    const outcome = outcomeOf({
      input,
      check,
    },);
    if (outcome !== SUCCEEDED) {
      return {
        ...named,
        verdict: 'failed',
        detail: `${reason}. Its own step ended "${outcome === '' ? 'unreported' : outcome}", so the job it belongs to did not carry it through; read that job's log.`,
      };
    }
  }
  /**
   The conclusion the job that carries this check reported.
   */
  const jobResult = jobResultOf({
    input,
    check,
  },);
  if (jobResult === '') {
    return {
      ...named,
      verdict: 'failed',
      detail: `${reason}. The last job was handed no result for the job "${check.job}", so nothing says it carried the check through; list the job in the "needs" of the status job and hand its result over in the env of the status step.`,
    };
  }
  /**
   Whether the plan split this check into shards, whose one job conclusion covers all of them.
   */
  const sharded = `${RUNS_KEY_LEAD}${check.id}${MATRIX_KEY_TAIL}` in input.plan;
  if (sharded && (!THROUGH_JOB_RESULTS.has(jobResult,))) {
    return {
      ...named,
      verdict: 'failed',
      detail: `${reason}. The job that carries its shards ended "${jobResult}", so at least one shard did not carry it through; read that job's logs.`,
    };
  }
  return {
    ...named,
    verdict: 'passed',
    detail: reason,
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
   One line per job that did not pass and was not skipped, which is what the step prints to standard error.
   */
  const failedJobs: string[] = [];
  for (const job of input.jobs) {
    if ((job.result === SUCCEEDED) || (job.result === SKIPPED)) continue;
    failedJobs.push(job.result === '' ? `${job.job} reported no result` : `${job.job} ended "${job.result}"`,);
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
      return ((report.verdict === 'passed') || (report.verdict === 'failed'));
    },)
      .length,
    notNeeded: checks.filter(function isNotNeeded(report: CheckReport,): boolean {
      return report.verdict === 'not-needed';
    },)
      .length,
    passed: planRead && (failed.length === 0)
      && (failedJobs.length === 0),
    problem: planRead
      ? ''
      : 'The plan step wrote no checks-run line, so nothing says what this run had to prove. Read the plan job\'s log.',
  };
}

//endregion The comparison
