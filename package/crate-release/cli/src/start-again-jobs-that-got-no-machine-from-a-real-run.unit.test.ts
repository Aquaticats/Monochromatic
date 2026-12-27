import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  recordedReleaseFailedOnMissingArchiveAnnotations,
  recordedRunReleaseFailedOnMissingArchive,
} from './fixture/recorded-run-answers.ts';
import { runRequestsFrom } from './fixture/github-stand-in.ts';
import { followRunOutcome } from './follow-run.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 Run, build job and release job of the recording.
 */
const runId = '52088047303';
const buildJobId = 161_065_395_169;
const releaseJobId = 161_070_762_581;
const buildJobName = 'build-binary (monochromatic-chromapm, aarch64-apple-darwin)';

/**
 The line that starts the failed jobs by hand.
 */
const rerunLine = `gh run rerun ${runId} --failed`;

/**
 Looks and interval of the fixture wait.
 */
const options = {
  root: '/repo',
  pollIntervalSeconds: 20,
  followAttempts: 5,
};

/**
 The recorded run as a mutable record, with its jobs list.
 */
const recorded = recordedRunReleaseFailedOnMissingArchive as {
  readonly jobs: readonly Readonly<Record<string, unknown>>[];
};

/**
 The recorded annotations, by job identifier.
 */
type AnnotationsByJob = Readonly<Record<string, unknown>>;
const recordedAnnotations = recordedReleaseFailedOnMissingArchiveAnnotations as AnnotationsByJob;

/**
 Read the numeric job identifier out of an annotations request path.

 @param path - path of the request

 @returns the identifier, or the empty text for a path of another request
 */
function jobIdFromAnnotationPath(path: string): string {
  const marker = '/check-runs/';
  const suffix = '/annotations';
  if ((!path.includes(marker)) || (!path.endsWith(suffix)))
    return '';
  return path.slice(
    path.indexOf(marker) + marker.length,
    path.length - suffix.length,
  );
}

/**
 A successful call that printed the value as JSON.

 @param value - what it printed

 @returns the finished call
 */
function json(value: unknown): ProgramResult {
  return {
    status: 0,
    stdout: JSON.stringify(value),
    stderr: ''
  };
}

/**
 Stand-in for the recorded run with some fields replaced. No claim about GitHub rests on the replaced fields.

 @param fields - fields to replace

 @returns an answer of `gh run view`
 */
function runWith(fields: Readonly<Record<string, unknown>> = {}): ProgramResult {
  return json({
    ...recorded,
    ...fields
  });
}

/**
 Stand-in for the recorded run whose job of one identifier has some fields replaced. No claim about GitHub rests on the
 replaced fields.

 @param databaseId - identifier of the job to replace

 @param fields - fields of that job to replace

 @returns an answer of `gh run view`
 */
function runWithJob({
  databaseId,
  fields,
}: {
  readonly databaseId: number;
  readonly fields: Readonly<Record<string, unknown>>;
}): ProgramResult {
  return runWith({
    jobs: recorded.jobs
      .map(function replace(job) {
        return job.databaseId === databaseId
          ? {
            ...job,
            ...fields
          }
          : job;
      }),
  });
}

/**
 Follow the fixture run against the recorded annotations and scripted answers about the run.

 @param views - answers about the run, in order; the last one repeats

 @param annotations - recorded annotations by job identifier

 @returns the outcome, the printed lines, the annotation reads and the rerun calls
 */
async function follow({
  views,
  annotations = recordedAnnotations,
}: {
  readonly views: readonly ProgramResult[];
  readonly annotations?: Readonly<Record<string, unknown>>;
}) {
  const calls: ProgramCall[] = [];
  const printed: string[] = [];
  const annotationReads: string[] = [];
  const viewQueue = [...views];
  const aboutRun = runRequestsFrom(function viewOf() {
    return viewQueue.length > 1 ? viewQueue.shift() ?? json({}) : viewQueue[0] ?? json({});
  });
  const outcome = await followRunOutcome({
    options,
    run: async function run(call) {
      calls.push(call);
      if (call.args.includes('--method=POST'))
        return json('');
      /**
       Identifier of the job whose annotations are asked for, or the empty text for another call.
       */
      const jobId = jobIdFromAnnotationPath(call.args[1] ?? '');
      if (jobId !== '') {
        annotationReads.push(jobId);
        return json(annotations[jobId] ?? []);
      }
      const about = aboutRun(call);
      if (about !== undefined)
        return about;
      throw new Error(`The fixture answers no call: ${JSON.stringify(call)}`);
    },
    sleep: async function sleep() {},
    print: function print(line) {
      printed.push(line);
    },
    workflow: 'cargo-publish.yml',
    runId,
    startAgain: true
  });
  return {
    outcome,
    printed,
    annotationReads,
    reruns: calls.filter(function isRerun(call) {
      return call.args.includes('--method=POST');
    }),
  };
}

/**
 Conclusion of the run a wait returned.

 @param result - what the follow returned

 @returns the conclusion, or an empty text for a miss
 */
function conclusionOf(result: Awaited<ReturnType<typeof follow>>): string {
  const { outcome } = result;
  return outcome.found ? outcome.value.conclusion : '';
}

/**
 Stand-in for the next attempt, which ended with success. No claim about GitHub rests on the replaced fields.
 */
const passed = runWith({
  attempt: 2,
  conclusion: 'success',
  jobs: []
});

await describe({
  name: '',
  children: [
    describe({
      name: 'a run whose release job failed because the archive of a job GitHub had no machine for is missing',
      children: [
        it({
          name: 'names the build job, starts the failed jobs again and follows the new attempt to its success',
          fn: async () => {
            const result = await follow({
              views: [
                runWith(),
                passed
              ]
            });
            expect(conclusionOf(result)).toBe('success');
            expect(result.printed).toContain(
              `cargo-publish.yml run ${runId}: GitHub had no machine for job ${buildJobName}; starting the failed jobs again: ${rerunLine}`,
            );
            expect(result.reruns
              .map(function argumentsOf(call) {
                return call.args;
              })).toEqual([['api', '--method=POST', `repos/{owner}/{repo}/actions/runs/${runId}/rerun-failed-jobs`]]);
            expect(result.annotationReads.toSorted()).toEqual([
              String(buildJobId),
              String(releaseJobId),
            ].toSorted());
          },
        }),
        it({
          name: 'keeps the release of another crate whose jobs passed, and names only the build job without a machine',
          fn: async () => {
            const result = await follow({
              views: [
                runWith({
                  jobs: [
                    ...recorded.jobs,
                    {
                      databaseId: 43,
                      name: 'build-binary (other-crate, x86_64-unknown-linux-gnu)',
                      status: 'completed',
                      conclusion: 'success',
                      steps: [{ name: 'Build binary', number: 4, status: 'completed', conclusion: 'success' }]
                    },
                    {
                      databaseId: 44,
                      name: 'create-release-alpha (other-crate)',
                      status: 'completed',
                      conclusion: 'success',
                      steps: [{ name: 'Create the release', number: 3, status: 'completed', conclusion: 'success' }]
                    },
                  ],
                }),
                passed
              ]
            });
            expect(conclusionOf(result)).toBe('success');
            expect(result.printed).toContain(
              `cargo-publish.yml run ${runId}: GitHub had no machine for job ${buildJobName}; starting the failed jobs again: ${rerunLine}`,
            );
            expect(result.printed.join('\n')).not.toContain('other-crate');
            expect(result.annotationReads).not.toContain('44');
            expect(result.reruns).toHaveLength(1);
          },
        }),
      ],
    }),
    describe({
      name: 'a run that is not started again',
      children: [
        it({
          name: 'when the build job ran and failed, leaving the archive missing',
          fn: async () => {
            const result = await follow({
              views: [
                runWithJob({
                  databaseId: buildJobId,
                  fields: {
                    conclusion: 'failure',
                    steps: [{ name: 'Build binary', number: 4, status: 'completed', conclusion: 'failure' }]
                  },
                }),
              ],
              annotations: {
                ...recordedAnnotations,
                [String(buildJobId)]: []
              }
            });
            expect(conclusionOf(result)).toBe('failure');
            expect(result.reruns).toHaveLength(0);
            expect(result.printed).toEqual([]);
          },
        }),
        it({
          name: 'when the release job failed for another reason',
          fn: async () => {
            const result = await follow({
              views: [runWith()],
              annotations: {
                ...recordedAnnotations,
                // The refusal of the release action's `refuse-unready` step:
                // package/monorepo-task/core-exec/src/crate-github-release-step.ts:123.
                [String(releaseJobId)]: [{
                  message: 'monochromatic-chromapm is released only after its publish job passed, and this run holds no record of that, so no immutable release is made for a version that may not be on crates.io. Run the failed jobs again.'
                }]
              }
            });
            expect(conclusionOf(result)).toBe('failure');
            expect(result.reruns).toHaveLength(0);
            expect(result.printed).toEqual([]);
          },
        }),
        it({
          name: 'when the missing archive belongs to a target that did not miss its machine',
          fn: async () => {
            const result = await follow({
              views: [runWith()],
              annotations: {
                ...recordedAnnotations,
                [String(releaseJobId)]: [{
                  message: 'The archive monochromatic-chromapm-0.3.0-alpha.17-x86_64-unknown-linux-gnu.tar.gz is missing from /home/runner/work/_temp/assets, so the release is not made. Its build job failed or uploaded nothing; run the failed jobs again.'
                }]
              }
            });
            expect(conclusionOf(result)).toBe('failure');
            expect(result.reruns).toHaveLength(0);
            expect(result.printed).toEqual([]);
          },
        }),
        it({
          name: 'when a person cancelled the run',
          fn: async () => {
            const result = await follow({
              views: [runWith({ conclusion: 'cancelled' })]
            });
            expect(conclusionOf(result)).toBe('cancelled');
            expect(result.reruns).toHaveLength(0);
            expect(result.printed).toEqual([]);
            expect(result.annotationReads).toEqual([]);
          },
        }),
      ],
    }),
  ],
});
