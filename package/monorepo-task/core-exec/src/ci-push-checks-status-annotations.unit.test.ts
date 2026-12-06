/**
 The last job's annotation reads: this run's own job list once, then one check run's annotations per cancelled job.

 The last job cannot see a replaced job's own answer, because the replaced job never ran a step; the only thing GitHub
 leaves behind is the annotation on that job's check run. This suite drives those reads with a scripted program, so every
 path it takes is checked without a network, and the id it addresses an annotation read with comes from a listing this
 suite wrote.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  allJobs,
  JOB_NAMES,
  withAnnotations,
  type JobAnswer,
  type ProgramRun,
  type ProgramRunner,
  type StatusInput,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The words the fixtures use

/**
 A cancelled job of the workflow: the heavy Linux job, whose name the fixture's listing answers.
 */
const CANCELLED_JOB = 'heavy-linux';

/**
 The job id and name the fixture's listing answers for the cancelled job above, which is what the annotation read is
 addressed by.
 */
const CANCELLED_CHECK_RUN = 146_172_162_060;

/**
 The second cancelled job, the same size as the first, so a case can prove one annotation read is made per cancelled job.
 */
const OTHER_CANCELLED_JOB = 'semantic-bridge-macos';

/**
 The job result GitHub reports for a job a higher-priority waiting request took the runner of.
 */
const CANCELLED = 'cancelled';

/**
 The job result a job reports when nothing of it ran.
 */
const SKIPPED = 'skipped';

/**
 The run's own names, as the last job reads them from GitHub's variables.
 */
const RUN = {
  workflow: 'push-checks',
  event: 'push',
  ref: 'refs/heads/main',
  repository: 'Example/Repository',
  runId: '47677572586',
} as const;

/**
 One annotation's own message, copied from a real capture: run 47677572586's heavy Linux check run 146172162060 answers
 exactly this one (`gh api repos/Aquaticats/Monochromatic/check-runs/146172162060/annotations`, read 2026-12-06).
 */
const REPLACEMENT_MESSAGE = 'Canceling since a higher priority waiting request for push-checks-heavy-linux-push-refs/heads/main exists';

/**
 The path the fixture's listing answers at.
 */
const JOBS_PATH = `repos/${RUN.repository}/actions/runs/${RUN.runId}/jobs?filter=latest&per_page=100`;

/**
 The path one check run's annotations are read at.
 */
function annotationsPathOf({ checkRun, }: { readonly checkRun: number; },): string {
  return `repos/${RUN.repository}/check-runs/${String(checkRun,)}/annotations?per_page=100`;
}

//endregion The words the fixtures use

//region The program and the input every case starts from

/**
 One job's answer, as the workflow hands it over.

 @param options - the job's id, its result, and the outcomes it published

 @returns the job's answer

 @example
 ```ts
 jobOf({ job: 'heavy-linux', result: 'cancelled' });
 ```
 */
function jobOf({
  job,
  result,
  outcomes = {},
}: {
  readonly job: string;
  readonly result: string;
  readonly outcomes?: Readonly<Record<string, string>>;
},): JobAnswer {
  /**
   The outcomes as a job publishes them, under `<id>-outcome`.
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
 The comparison's input, with the plan read and the jobs the case names.

 @param jobs - every job's answer, in any order

 @param run - the run's own names, which a case may break

 @returns the input, with no annotation read in it

 @example
 ```ts
 inputOf({ jobs: [jobOf({ job: 'heavy-linux', result: 'cancelled' })] });
 ```
 */
function inputOf({
  jobs,
  run = RUN,
}: {
  readonly jobs: readonly JobAnswer[];
  readonly run?: StatusInput['run'];
},): StatusInput {
  return {
    plan: { 'checks-run': '', },
    jobs,
    run,
    annotations: {},
  };
}

/**
 A scripted `gh`: one answer per path, and a record of every path asked for, in order.

 @param answers - what the program answers, by path

 @returns the runner and the paths it was asked for

 @example
 ```ts
 const scripted = scriptedRun({ answers: { [JOBS_PATH]: { code: 0, stdout: '{"jobs":[]}', stderr: '' } } });
 ```
 */
function scriptedRun({ answers, }: {
  readonly answers: Readonly<Record<string, ProgramRun>>;
},): {
  readonly runner: ProgramRunner;
  readonly asked: readonly string[];
} {
  /**
   The paths the runner was asked for, in the order it was asked.
   */
  const asked: string[] = [];
  return {
    asked,
    runner: async function runner(request: Parameters<ProgramRunner>[0],): Promise<ProgramRun> {
      /**
       The path the request names, which is always the last argument.
       */
      const path = request.args.at(-1,) ?? '';
      asked.push(path,);
      return answers[path] ?? {
        code: 1,
        stdout: '',
        stderr: `this case answers no read of ${path}`,
      };
    },
  };
}

/**
 The answer the fixture's job listing gives for one job.

 @param options - the job's name and its check run's id

 @returns the listing entry, reduced to the fields this program reads

 @example
 ```ts
 listedJobOf({ name: 'heavy Linux checks', checkRun: 7 });
 ```
 */
function listedJobOf({
  name,
  checkRun,
}: {
  readonly name: string;
  readonly checkRun: number;
},): Readonly<Record<string, unknown>> {
  return {
    id: checkRun,
    name,
    status: 'completed',
    conclusion: CANCELLED,
  };
}

/**
 One listing answer, in the shape the API's own `jobs` array holds and reduced to the fields this program reads.

 @param jobs - the entries the listing answers

 @returns the answer as `gh api` writes it

 @example
 ```ts
 listingOf({ jobs: [listedJobOf({ name: 'heavy Linux checks', checkRun: 7 })] });
 ```
 */
function listingOf({ jobs, }: { readonly jobs: readonly Readonly<Record<string, unknown>>[]; },): string {
  return JSON.stringify({
    total_count: jobs.length,
    jobs,
  },);
}

/**
 The answer one check run's annotations give, in the shape the API's own array holds.

 @param messages - each annotation's message

 @returns the answer as `gh api` writes it

 @example
 ```ts
 annotationsAnswerOf({ messages: ['Canceling since ... exists'] });
 ```
 */
function annotationsAnswerOf({ messages, }: { readonly messages: readonly string[]; },): string {
  return JSON.stringify(messages.map(function annotationOf(message: string,) {
    return {
      path: '.github/workflows/push-checks.yml',
      start_line: 1,
      end_line: 1,
      annotation_level: 'failure',
      message,
      title: '',
      raw_details: '',
    };
  },),);
}

/**
 What the fixture's listing answers for the two cancelled jobs.

 @returns the listing's text

 @example
 ```ts
 listingOfBothCancelledJobs();
 ```
 */
function listingOfBothCancelledJobs(): string {
  return listingOf({
    jobs: [
      listedJobOf({
        name: JOB_NAMES[CANCELLED_JOB] ?? '',
        checkRun: CANCELLED_CHECK_RUN,
      },),
      listedJobOf({
        name: JOB_NAMES[OTHER_CANCELLED_JOB] ?? '',
        checkRun: CANCELLED_CHECK_RUN + 1,
      },),
    ],
  },);
}

//endregion The program and the input every case starts from

await describe({
  name: withAnnotations.name,
  children: [
    it({
      name: 'reads this run\'s jobs once, then one check run\'s annotations per cancelled job, and leaves a job that was not cancelled alone',
      fn: async () => {
        /**
         The scripted `gh`, answering a listing for both cancelled jobs and one annotation each.
         */
        const scripted = scriptedRun({
          answers: {
            [JOBS_PATH]: {
              code: 0,
              stdout: listingOfBothCancelledJobs(),
              stderr: '',
            },
            [annotationsPathOf({ checkRun: CANCELLED_CHECK_RUN, },)]: {
              code: 0,
              stdout: annotationsAnswerOf({ messages: [REPLACEMENT_MESSAGE,], },),
              stderr: '',
            },
            [annotationsPathOf({ checkRun: CANCELLED_CHECK_RUN + 1, },)]: {
              code: 0,
              stdout: annotationsAnswerOf({ messages: [REPLACEMENT_MESSAGE,], },),
              stderr: '',
            },
          },
        },);
        /**
         The input, with both cancelled jobs and one job that concluded without running.
         */
        const input = inputOf({
          jobs: [
            jobOf({
              job: CANCELLED_JOB,
              result: CANCELLED,
            },),
            jobOf({
              job: OTHER_CANCELLED_JOB,
              result: CANCELLED,
            },),
            jobOf({
              job: 'fs-id-windows',
              result: SKIPPED,
            },),
          ],
        },);
        /**
         The input with its annotation reads filled in.
         */
        const read = await withAnnotations({
          input,
          runner: scripted.runner,
        },);
        expect(read.annotations,).toStrictEqual({
          [CANCELLED_JOB]: {
            kind: 'read',
            messages: [REPLACEMENT_MESSAGE,],
          },
          [OTHER_CANCELLED_JOB]: {
            kind: 'read',
            messages: [REPLACEMENT_MESSAGE,],
          },
        },);
        // The listing was read once and each cancelled job's own annotations once; the job that never ran was not read.
        expect(scripted.asked,).toStrictEqual([
          JOBS_PATH,
          annotationsPathOf({ checkRun: CANCELLED_CHECK_RUN, },),
          annotationsPathOf({ checkRun: CANCELLED_CHECK_RUN + 1, },),
        ],);
      },
    },),
    it({
      name: 'reads one annotation per cancelled job for every job that takes a concurrency group, and nothing for the quick job',
      fn: async () => {
        /**
         Every job of the workflow that takes a concurrency group, which is every one but the quick job.
         */
        const grouped = allJobs();
        /**
         The listing and the annotations the scripted `gh` answers, one check run per grouped job.
         */
        const answers: Record<string, ProgramRun> = {
          [JOBS_PATH]: {
            code: 0,
            stdout: listingOf({
              jobs: grouped.map(function jobAt(job: string, at: number,) {
                return listedJobOf({
                  name: JOB_NAMES[job] ?? '',
                  checkRun: CANCELLED_CHECK_RUN + at,
                },);
              },),
            },),
            stderr: '',
          },
        };
        for (const [at, job,] of grouped.entries()) {
          expect(job,).not.toBe('quick',);
          answers[annotationsPathOf({ checkRun: CANCELLED_CHECK_RUN + at, },)] = {
            code: 0,
            stdout: annotationsAnswerOf({ messages: [REPLACEMENT_MESSAGE,], },),
            stderr: '',
          };
        }
        /**
         The scripted `gh`.
         */
        const scripted = scriptedRun({ answers, },);
        /**
         The input, where every job of the workflow was cancelled, the quick job included.
         */
        const jobs = [
          ...grouped.map(function cancelled(job: string,): JobAnswer {
            return jobOf({
              job,
              result: CANCELLED,
            },);
          },),
          jobOf({
            job: 'quick',
            result: CANCELLED,
          },),
        ];
        /**
         The input with its annotation reads filled in.
         */
        const read = await withAnnotations({
          input: inputOf({ jobs, },),
          runner: scripted.runner,
        },);
        expect(Object.keys(read.annotations,).toSorted(),).toStrictEqual(grouped.toSorted(),);
        // The quick job takes no group, so its cancel is never something an annotation could explain.
        expect(read.annotations['quick'],).toBeUndefined();
        expect(scripted.asked.length,).toBe(1 + grouped.length,);
      },
    },),
    it({
      name: 'answers an unread job, naming the job name it looked for, when this run lists no job by that name',
      fn: async () => {
        /**
         The scripted `gh`, answering a listing that holds no cancelled job.
         */
        const scripted = scriptedRun({
          answers: {
            [JOBS_PATH]: {
              code: 0,
              stdout: listingOf({ jobs: [], },),
              stderr: '',
            },
          },
        },);
        /**
         The input with its annotation reads filled in.
         */
        const read = await withAnnotations({
          input: inputOf({ jobs: [jobOf({
            job: CANCELLED_JOB,
            result: CANCELLED,
          },),], },),
          runner: scripted.runner,
        },);
        /**
         What the read answered for the cancelled job.
         */
        const answer = read.annotations[CANCELLED_JOB];
        expect(answer?.kind,).toBe('unread',);
        if (answer?.kind !== 'unread') throw new Error('the read answered a replaced job for a listing that names none',);
        expect(answer.message,).toContain(JOB_NAMES[CANCELLED_JOB] ?? '',);
        expect(scripted.asked,).toStrictEqual([JOBS_PATH,],);
      },
    },),
    it({
      name: 'answers an unread job, with the refusal, when the annotation read fails, and tries more than once',
      fn: async () => {
        /**
         The scripted `gh`, refusing every annotation read.
         */
        const scripted = scriptedRun({
          answers: {
            [JOBS_PATH]: {
              code: 0,
              stdout: listingOfBothCancelledJobs(),
              stderr: '',
            },
          },
        },);
        /**
         The input with its annotation reads filled in.
         */
        const read = await withAnnotations({
          input: inputOf({ jobs: [jobOf({
            job: CANCELLED_JOB,
            result: CANCELLED,
          },),], },),
          runner: scripted.runner,
        },);
        /**
         What the read answered for the cancelled job.
         */
        const answer = read.annotations[CANCELLED_JOB];
        expect(answer?.kind,).toBe('unread',);
        if (answer?.kind !== 'unread') throw new Error('the read answered a replaced job for a refused annotation read',);
        expect(answer.message,).toContain('could not be read',);
        expect(answer.message,).toContain(annotationsPathOf({ checkRun: CANCELLED_CHECK_RUN, },),);
        // One refused attempt is not the last word: the read is tried again before it is reported as unread.
        expect(scripted.asked.filter(function isAnnotationRead(path: string,): boolean {
          return path === annotationsPathOf({ checkRun: CANCELLED_CHECK_RUN, },);
        },).length,).toBeGreaterThan(1,);
      },
    },),
    it({
      name: 'answers an unread job when this run\'s job list cannot be read at all, and makes no annotation read',
      fn: async () => {
        /**
         The scripted `gh`, answering nothing.
         */
        const scripted = scriptedRun({ answers: {}, },);
        /**
         The input with its annotation reads filled in.
         */
        const read = await withAnnotations({
          input: inputOf({ jobs: [jobOf({
            job: CANCELLED_JOB,
            result: CANCELLED,
          },),], },),
          runner: scripted.runner,
        },);
        /**
         What the read answered for the cancelled job.
         */
        const answer = read.annotations[CANCELLED_JOB];
        expect(answer?.kind,).toBe('unread',);
        if (answer?.kind !== 'unread') throw new Error('the read answered a replaced job for an unread job list',);
        expect(answer.message,).toContain('this run\'s jobs could not be read',);
        // The job list is tried more than once, and no annotation is asked for while it is unread.
        expect(scripted.asked.filter(function isAnnotationRead(path: string,): boolean {
          return path !== JOBS_PATH;
        },),).toStrictEqual([],);
        expect(scripted.asked.length,).toBeGreaterThan(1,);
      },
    },),
    it({
      name: 'answers an unread job, naming the missing variable, when the run\'s own names are not set, and reads nothing',
      fn: async () => {
        /**
         The scripted `gh`, which must never be asked.
         */
        const scripted = scriptedRun({ answers: {}, },);
        /**
         The input with its job list's own names missing, one arm each, with the variable that is then missing.
         */
        const unnamed = [
          {
            run: {
              ...RUN,
              repository: '',
            },
            missing: 'GITHUB_REPOSITORY',
          },
          {
            run: {
              ...RUN,
              runId: '',
            },
            missing: 'GITHUB_RUN_ID',
          },
        ];
        /**
         What each arm's read answered for the cancelled job.
         */
        const answers = await Promise.all(unnamed.map(async function answerFor(arm) {
          /**
           The input with its annotation reads filled in.
           */
          const read = await withAnnotations({
            input: inputOf({
              jobs: [jobOf({
                job: CANCELLED_JOB,
                result: CANCELLED,
              },),],
              run: arm.run,
            },),
            runner: scripted.runner,
          },);
          return {
            arm,
            answer: read.annotations[CANCELLED_JOB],
          };
        },),);
        for (const { arm, answer, } of answers) {
          expect(answer?.kind,).toBe('unread',);
          if (answer?.kind !== 'unread') throw new Error('the read answered a replaced job for a run it could not address',);
          expect(answer.message,).toContain(arm.missing,);
        }
        expect(scripted.asked,).toStrictEqual([],);
      },
    },),
    it({
      name: 'reads nothing at all when no job was cancelled, and answers the input unchanged',
      fn: async () => {
        /**
         The scripted `gh`, which must never be asked.
         */
        const scripted = scriptedRun({ answers: {}, },);
        /**
         The input, where every job concluded without running.
         */
        const input = inputOf({
          jobs: [jobOf({
            job: CANCELLED_JOB,
            result: SKIPPED,
          },),],
        },);
        /**
         What the step answered.
         */
        const read = await withAnnotations({
          input,
          runner: scripted.runner,
        },);
        expect(read,).toStrictEqual(input,);
        expect(scripted.asked,).toStrictEqual([],);
      },
    },),
  ],
},);
