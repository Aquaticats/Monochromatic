/**
 Holds every workflow of this repository that checks out to the crawling-download limit of `push-checks.yml`, and every
 job whose checkout asks for its files late to a zero with its reason beside it. A workflow that publishes a Scorecard sets
 the limit on its checkout step alone, because the Scorecard API refuses results of a workflow with `env` at its top
 level or on that job (https://github.com/ossf/scorecard-action#workflow-restrictions).

 The rule, its measurements and the way out for a connection that is always slow stand in `.github/workflows/push-checks.yml`.
 This suite names each workflow and job that breaks the rule.

 @module
 */

import {
  glob,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { parse, } from 'yaml';

/**
 The repository root, which a test does not run from.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL(
  '../../../../',
  import.meta.url,
),);

/**
 The glob of every workflow file.
 */
const WORKFLOWS_GLOB = '.github/workflows/*.{yml,yaml}';

/**
 The workflow that holds the long reason and the hand-start input.
 */
const PUSH_CHECKS_WORKFLOW = '.github/workflows/push-checks.yml';

/**
 The limit every workflow but `push-checks.yml` uses.
 */
const LIMIT_WITHOUT_INPUT = `\${{ (vars.NO_ENFORCE_DOWNLOAD_SPEED == 'true') && '0' || '1000000' }}`;

/**
 The limit `push-checks.yml` uses, with its own input as well.
 */
const LIMIT_WITH_INPUT = `\${{ (inputs.no-enforce-download-speed || vars.NO_ENFORCE_DOWNLOAD_SPEED == 'true') && '0' || '1000000' }}`;

/**
 The low-speed time both workflows set.
 */
const LOW_SPEED_TIME = '60';

/**
 One checkout step, with the fields this rule reads.
 */
type CheckoutStep = {
  readonly uses?: unknown;
  readonly run?: unknown;
  readonly env?: Readonly<Record<string, unknown>>;
  readonly with?: Readonly<Record<string, unknown>>;
};

/**
 One job, with the fields this rule reads.
 */
type Job = {
  readonly env?: Readonly<Record<string, unknown>>;
  readonly steps?: readonly CheckoutStep[];
};

/**
 One workflow, with the fields this rule reads.
 */
type Workflow = {
  readonly env?: Readonly<Record<string, unknown>>;
  readonly jobs?: Readonly<Record<string, Job>>;
};

/**
 One workflow file as the rule reads it.
 */
type WorkflowSource = {
  readonly path: string;
  readonly text: string;
  readonly workflow: Workflow;
};

/**
 The top-level limit a workflow path must set.

 @param path - Workflow path from the repository root

 @returns the expected limit expression

 @example
 ```ts
 expectedLimitOf('.github/workflows/build.yml');
 ```
 */
function expectedLimitOf(path: string,): string {
  return path === PUSH_CHECKS_WORKFLOW ? LIMIT_WITH_INPUT : LIMIT_WITHOUT_INPUT;
}

/**
 The checkout steps of one job.

 @param job - Job to read

 @returns its checkout steps

 @example
 ```ts
 checkoutsOf(job);
 ```
 */
function checkoutsOf(job: Job,): readonly CheckoutStep[] {
  return (job.steps ?? [])
    .filter(function isCheckout(step: CheckoutStep,): boolean {
      return ((typeof step.uses) === 'string') && step.uses.startsWith('actions/checkout@',);
    },);
}

/**
 Whether a checkout asks for its files only after its fetch.

 @param checkout - Checkout step to read

 @returns true when it has a filter or a sparse list

 @example
 ```ts
 asksLate({ with: { 'sparse-checkout': 'package/a' } });
 ```
 */
function asksLate(checkout: CheckoutStep,): boolean {
  return (checkout.with?.filter !== undefined) || (checkout.with?.['sparse-checkout'] !== undefined);
}

/**
 Whether a step fetches commits without the contents of their files, which Git then asks for when one is read.

 @param step - Step to read

 @returns true when its command names a filter

 @example
 ```ts
 fetchesWithoutContents({ run: 'git fetch --filter=blob:none origin main' });
 ```
 */
function fetchesWithoutContents(step: CheckoutStep,): boolean {
  return ((typeof step.run) === 'string') && step.run.startsWith('git fetch ',) && step.run.includes(' --filter=',);
}

/**
 Whether a line starts a job under `jobs:`.

 @param line - One line of the workflow

 @returns true for a job key at two spaces

 @example
 ```ts
 isJobKeyLine('  build:');
 ```
 */
function isJobKeyLine(line: string,): boolean {
  return line.startsWith('  ',)
    && (!line.startsWith('   ',))
    && line.endsWith(':',)
    && (!line.slice(2,)
      .startsWith('#',));
}

/**
 The lines of one job in the workflow text.

 @param text - Whole workflow text

 @param jobId - Job identifier

 @returns the job's lines, or none when the job is not found

 @example
 ```ts
 linesOfJob(workflowText, 'build');
 ```
 */
function linesOfJob({
  text,
  jobId,
}: {
  readonly text: string;
  readonly jobId: string;
},): readonly string[] {
  /**
   Every line of the workflow.
   */
  const lines = text.split('\n',);
  /**
   Where the job starts.
   */
  const start = lines.indexOf(`  ${jobId}:`,);
  if (start === (-1))
    return [];
  /**
   How many lines after the job key lie before its next sibling job, or before the end of the file.
   */
  const nextJobOffset = lines.slice(start + 1,)
    .findIndex(isJobKeyLine,);
  /**
   Where the job ends.
   */
  const end = nextJobOffset === (-1) ? lines.length : start + 1 + nextJobOffset;
  return lines.slice(
    start,
    end,
  );
}

/**
 Whether the zero of a job has a comment line beside it.

 @param jobLines - Lines of one job

 @returns true when a comment stands one or two lines before the zero

 @example
 ```ts
 hasReasonBeside(jobLines);
 ```
 */
function hasReasonBeside(jobLines: readonly string[],): boolean {
  /**
   Where the zero stands in the job.
   */
  const index = jobLines.findIndex(function isZero(line: string,): boolean {
    return line.trim() === "GIT_HTTP_LOW_SPEED_LIMIT: '0'";
  },);
  if (index === (-1))
    return false;
  return jobLines.slice(
    Math.max(
      index - 2,
      0,
    ),
    index,
  )
    .some(function isComment(line: string,): boolean {
      return line.trimStart()
        .startsWith('#',);
    },);
}

/**
 Whether a workflow runs the Scorecard action.

 @param workflow - Workflow to read

 @returns true when a step of any job uses it

 @example
 ```ts
 publishesAScorecard(workflow);
 ```
 */
function publishesAScorecard(workflow: Workflow,): boolean {
  return Object.values(workflow.jobs ?? {},)
    .some(function runsScorecard(job: Job,): boolean {
      return (job.steps ?? [])
        .some(function isScorecard(step: CheckoutStep,): boolean {
          return ((typeof step.uses) === 'string') && step.uses.startsWith('ossf/scorecard-action@',);
        },);
    },);
}

/**
 Every rule problem of a workflow that runs the Scorecard action.

 @param source - Workflow path and parsed body

 @returns one line per problem, naming the workflow and job

 @example
 ```ts
 scorecardProblemsOf({ path, workflow });
 ```
 */
function scorecardProblemsOf({
  path,
  workflow,
}: Pick<WorkflowSource, 'path' | 'workflow'>,): readonly string[] {
  /**
   What the Scorecard API refuses at the top level.
   */
  const topLevel = workflow.env === undefined
    ? []
    : [`${path} runs the Scorecard action and sets a top-level env, so the Scorecard API refuses its results`,];
  return [
    ...topLevel,
    ...Object.entries(workflow.jobs ?? {},)
      .flatMap(function problemsOfJob([jobId, job,],): readonly string[] {
        /**
         What the Scorecard API refuses on the job.
         */
        const onJob = job.env === undefined
          ? []
          : [`${path} job ${jobId} runs beside the Scorecard action and sets an env, which the Scorecard API refuses`,];
        /**
         The steps with a command of their own, which the Scorecard API refuses too.
         */
        const commands = (job.steps ?? [])
          .filter(function hasNoAction(step: CheckoutStep,): boolean {
            return step.uses === undefined;
          },)
          .map(function problemOf(): string {
            return `${path} job ${jobId} has a step without uses, and the Scorecard API refuses the results of such a job`;
          },);
        /**
         The checkouts without the limit of their own.
         */
        const unlimited = checkoutsOf(job,)
          .filter(function hasNoLimit(checkout: CheckoutStep,): boolean {
            return (checkout.env?.GIT_HTTP_LOW_SPEED_LIMIT !== expectedLimitOf(path,))
              || (checkout.env?.GIT_HTTP_LOW_SPEED_TIME !== LOW_SPEED_TIME);
          },)
          .map(function problemOf(): string {
            return `${path} job ${jobId} has a checkout step without GIT_HTTP_LOW_SPEED_LIMIT and GIT_HTTP_LOW_SPEED_TIME`;
          },);
        return [
          ...onJob,
          ...commands,
          ...unlimited,
        ];
      },),
  ];
}

/**
 Every rule problem of one workflow.

 @param source - Workflow path, text and parsed body

 @returns one line per problem, naming the workflow and job

 @example
 ```ts
 limitProblemsOf({ path, text, workflow });
 ```
 */
function limitProblemsOf({
  path,
  text,
  workflow,
}: WorkflowSource,): readonly string[] {
  /**
   The jobs of the workflow with their identifiers.
   */
  const jobs = Object.entries(workflow.jobs ?? {},);
  /**
   The jobs that check out at all.
   */
  const checkoutJobs = jobs.filter(function checksOut([, job,],): boolean {
    return checkoutsOf(job,).length > 0;
  },);
  if (checkoutJobs.length === 0)
    return [];
  if (publishesAScorecard(workflow,))
    return scorecardProblemsOf({
      path,
      workflow,
    },);
  /**
   Each broken rule of this workflow.
   */
  const problems: string[] = [];
  if (workflow.env?.GIT_HTTP_LOW_SPEED_LIMIT !== expectedLimitOf(path,))
    problems.push(`${path} sets no top-level GIT_HTTP_LOW_SPEED_LIMIT with the slow-connection way out`,);
  if (workflow.env?.GIT_HTTP_LOW_SPEED_TIME !== LOW_SPEED_TIME)
    problems.push(`${path} sets no top-level GIT_HTTP_LOW_SPEED_TIME of ${LOW_SPEED_TIME}`,);
  if (path !== PUSH_CHECKS_WORKFLOW) {
    /**
     Every line of the workflow text.
     */
    const lines = text.split('\n',);
    /**
     Where the top-level limit stands.
     */
    const limitAt = lines.indexOf(`  GIT_HTTP_LOW_SPEED_LIMIT: ${expectedLimitOf(path,)}`,);
    /**
     The nearest non-empty line above the limit.
     */
    const comment = lines.slice(
      0,
      Math.max(
        limitAt,
        0,
      ),
    )
      .toReversed()
      .find(function notBlank(line: string,): boolean {
        return line.trim() !== '';
      },) ?? '';
    if ((!comment.trimStart()
      .startsWith('#',)) || (!comment.includes('push-checks.yml',)))
      problems.push(`${path} sets no short comment pointing to the reason in push-checks.yml beside its limit`,);
  }
  for (const [jobId, job,] of checkoutJobs) {
    /**
     Whether a checkout or a later fetch of this job asks for files only after its fetch.
     */
    const late = checkoutsOf(job,)
      .some(asksLate,)
      || (job.steps ?? []).some(fetchesWithoutContents,);
    if (late) {
      if (job.env?.GIT_HTTP_LOW_SPEED_LIMIT !== '0')
        problems.push(`${path} job ${jobId} checks out late and sets no GIT_HTTP_LOW_SPEED_LIMIT of '0'`,);
      else if (!hasReasonBeside(linesOfJob({
        text,
        jobId,
      },),))
        problems.push(`${path} job ${jobId} sets GIT_HTTP_LOW_SPEED_LIMIT to '0' without a reason beside it`,);
    }
    else if (job.env?.GIT_HTTP_LOW_SPEED_LIMIT === '0')
      problems.push(`${path} job ${jobId} sets GIT_HTTP_LOW_SPEED_LIMIT to '0' without a late checkout`,);
  }
  return problems;
}

/**
 The workflow texts and their parsed bodies.

 @returns each workflow file in path order

 @example
 ```ts
 const sources = await readSources();
 ```
 */
async function readSources(): Promise<readonly WorkflowSource[]> {
  /**
   Paths of every workflow file.
   */
  const paths = await Array.fromAsync(glob(
    WORKFLOWS_GLOB,
    { cwd: REPOSITORY_ROOT, },
  ),);
  return await Promise.all(paths.toSorted()
    .map(async function read(path,): Promise<WorkflowSource> {
      /**
       Text of one workflow.
       */
      const text = await readFile(
        join(
          REPOSITORY_ROOT,
          path,
        ),
        'utf8',
      );
      return {
        path,
        text,
        workflow: parse(text,) as Workflow,
      };
    },),);
}

/**
 What the rule reports for one synthetic workflow text.

 @param text - Workflow text

 @returns the problems at the synthetic path

 @example
 ```ts
 reportedFor(workflowText);
 ```
 */
function reportedFor(text: string,): readonly string[] {
  return limitProblemsOf({
    path: '.github/workflows/a.yml',
    text,
    workflow: parse(text,) as Workflow,
  },);
}

/**
 The header a synthetic workflow needs to pass the top-level rule.
 */
const CLEAN_HEADER = `env:\n  # Why a crawling download starts over, and the way out for a slow connection: .github/workflows/push-checks.yml.\n  GIT_HTTP_LOW_SPEED_LIMIT: ${LIMIT_WITHOUT_INPUT}\n  GIT_HTTP_LOW_SPEED_TIME: '60'\n`;

/**
 The jobs of a synthetic workflow that runs the Scorecard action after a checkout with the given step lines.

 @param checkoutLines - Lines of the checkout step after its `uses`

 @returns the text from `jobs:` on

 @example
 ```ts
 scorecardJobs('');
 ```
 */
function scorecardJobs(checkoutLines: string,): string {
  return `jobs:\n  analysis:\n    steps:\n      - uses: actions/checkout@abc\n${checkoutLines}      - uses: ossf/scorecard-action@abc\n`;
}

const sources = await readSources();

await describe({
  name: 'every workflow that checks out limits a crawling download',
  children: [
    it({
      name: 'finds workflows that check out, so the rule below cannot pass on nothing',
      fn: async () => {
        /**
         Workflows holding at least one checkout.
         */
        const checkoutPaths = sources
          .filter(function checksOut(source,): boolean {
            return Object.values(source.workflow.jobs ?? {},)
              .some(function jobChecksOut(job,): boolean {
                return checkoutsOf(job,).length > 0;
              },);
          },)
          .map(function pathOf(source,): string {
            return source.path;
          },);
        expect(checkoutPaths.length,).toBeGreaterThan(0,);
        expect(checkoutPaths,).toContain(PUSH_CHECKS_WORKFLOW,);
      },
    },),
    it({
      name: 'gives every workflow the two lines beside their reason, and every late checkout a zero with a reason',
      fn: async () => {
        expect(sources.flatMap(limitProblemsOf,),).toStrictEqual([],);
      },
    },),
    it({
      name: 'wants the limit of a Scorecard workflow on its checkout step, no env at its top level and no step without an action',
      fn: async () => {
        /**
         A Scorecard workflow with the two lines at its top level, as every other workflow has them.
         */
        const atTheTop = `${CLEAN_HEADER}${scorecardJobs('',)}`;
        expect(reportedFor(atTheTop,),).toStrictEqual([
          '.github/workflows/a.yml runs the Scorecard action and sets a top-level env, so the Scorecard API refuses its results',
          '.github/workflows/a.yml job analysis has a checkout step without GIT_HTTP_LOW_SPEED_LIMIT and GIT_HTTP_LOW_SPEED_TIME',
        ],);
        /**
         The two lines on the checkout step.
         */
        const linesOnTheStep = `        env:\n          GIT_HTTP_LOW_SPEED_LIMIT: ${LIMIT_WITHOUT_INPUT}\n          GIT_HTTP_LOW_SPEED_TIME: '60'\n`;
        /**
         The workflow the Scorecard API takes.
         */
        const onTheStep = scorecardJobs(linesOnTheStep,);
        expect(reportedFor(onTheStep,),).toStrictEqual([],);
        /**
         The same workflow with a command between its two actions.
         */
        const withACommand = scorecardJobs(`${linesOnTheStep}      - run: git sparse-checkout set package\n`,);
        expect(reportedFor(withACommand,),).toStrictEqual([
          '.github/workflows/a.yml job analysis has a step without uses, and the Scorecard API refuses the results of such a job',
        ],);
      },
    },),
    it({
      name: 'reports a workflow without the limit, a late job without its zero, and a zero without its reason or late checkout',
      fn: async () => {
        /**
         A workflow with no top-level environment at all.
         */
        const missing = 'jobs:\n  build:\n    steps:\n      - uses: actions/checkout@abc\n';
        expect(reportedFor(missing,)
          .some(function namesWorkflow(problem,): boolean {
            return problem.includes('.github/workflows/a.yml',) && problem.includes('GIT_HTTP_LOW_SPEED_LIMIT',);
          },),).toBe(true,);
        /**
         A late checkout in a job that sets no zero.
         */
        const lateWithoutZero = `${CLEAN_HEADER}jobs:\n  build:\n    steps:\n      - uses: actions/checkout@abc\n        with:\n          sparse-checkout: package/a\n`;
        expect(reportedFor(lateWithoutZero,)
          .some(function namesJob(problem,): boolean {
            return problem.includes('.github/workflows/a.yml job build',);
          },),).toBe(true,);
        /**
         A zero with no comment beside it.
         */
        const zeroWithoutReason = `${CLEAN_HEADER}jobs:\n  build:\n    env:\n      GIT_HTTP_LOW_SPEED_LIMIT: '0'\n    steps:\n      - uses: actions/checkout@abc\n        with:\n          sparse-checkout: package/a\n`;
        expect(reportedFor(zeroWithoutReason,)
          .some(function namesReason(problem,): boolean {
            return problem.includes('without a reason beside it',);
          },),).toBe(true,);
        /**
         A zero in a job whose checkout is not late.
         */
        const zeroWithoutLate = `${CLEAN_HEADER}jobs:\n  build:\n    env:\n      # Needless zero.\n      GIT_HTTP_LOW_SPEED_LIMIT: '0'\n    steps:\n      - uses: actions/checkout@abc\n`;
        expect(reportedFor(zeroWithoutLate,)
          .some(function namesLate(problem,): boolean {
            return problem.includes('without a late checkout',);
          },),).toBe(true,);
      },
    },),
  ],
},);
