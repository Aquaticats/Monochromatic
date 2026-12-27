import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  mergeJobName,
  noMachineAnnotation,
} from './constants.ts';
import {
  recordedJobWithoutMachineAnnotations,
  recordedRunJobWithoutMachine,
} from './fixture/recorded-run-answers.ts';
import { runRequestsFrom } from './fixture/github-stand-in.ts';
import { followRunOutcome } from './follow-run.ts';
import { describeDuration } from './publish-results.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import { waitForPublish } from './wait-run.ts';

/**
 Looks and interval of the fixture wait.
 */
const options = {
  root: '/repo',
  pollIntervalSeconds: 20,
  followAttempts: 5,
};

/**
 How long the fixture wait follows one run, in the words its lines use.
 */
const bound = describeDuration(options.followAttempts * options.pollIntervalSeconds);

/**
 Run and job of the recording.
 */
const runId = '51442259610';
const jobId = 158_963_612_852;
const jobName = 'chromapm-build-binary (aarch64-apple-darwin, macos-latest)';

/**
 The line that starts the failed jobs by hand.
 */
const rerunLine = `gh run rerun ${runId} --failed`;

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
 A failed call.

 @param stderr - what it printed

 @returns the finished call
 */
function refused(stderr: string): ProgramResult {
  return {
    status: 1,
    stdout: '',
    stderr
  };
}

/**
 Recorded run that failed for want of a machine, and its parts.
 */
const recorded = recordedRunJobWithoutMachine as {
  readonly jobs: readonly Record<string, unknown>[];
};

/**
 The recorded job that got no machine.
 */
const recordedJob = recorded.jobs
  .find(function isTheJob(job) {
    return job.databaseId === jobId;
  }) ?? {};

/**
 Stand-in for the merge job of a run in which another job was cancelled: it ran and ended red.
 */
const failedMergeJob = {
  ...recordedJob,
  databaseId: 1,
  name: mergeJobName,
  conclusion: 'failure',
  steps: [{ name: 'Merge the version bump into the default branch', status: 'completed', conclusion: 'failure' }]
};

/**
 Stand-in for the recorded run with some fields replaced. No claim about GitHub rests on the replaced fields.

 @param fields - fields to replace

 @returns an answer of `gh run view`
 */
function view(fields: Readonly<Record<string, unknown>> = {}): ProgramResult {
  return json({
    ...(recordedRunJobWithoutMachine as Record<string, unknown>),
    ...fields
  });
}

/**
 Stand-in for the recorded run whose one job that did not pass has some fields replaced.

 @param fields - fields of the job to replace

 @returns an answer of `gh run view`
 */
function viewOfJob(fields: Readonly<Record<string, unknown>>): ProgramResult {
  return view({
    jobs: [
      {
        ...recordedJob,
        ...fields
      },
    ],
  });
}

/**
 Stand-in for the next attempt while it runs, and for its end with success.
 */
const running = view({
  attempt: 2,
  status: 'queued',
  conclusion: '',
  jobs: []
});
const passed = view({
  attempt: 2,
  conclusion: 'success',
  jobs: []
});

/**
 Stand-in for the annotations of a job a person canceled: the message has the form GitHub printed on job 158746446609
 of run 51378725186, with a made-up login.
 */
const canceledByPerson = json([{ message: 'The run was canceled by @someone.' }]);

/**
 The recorded annotations of the job, as an answer.
 */
const recordedAnnotations = json(recordedJobWithoutMachineAnnotations);

/**
 Follow the fixture run against scripted answers.

 @param views - answers of `gh run view`, in order; the last one repeats

 @param annotations - answers of the annotation reads, in order; the last one repeats

 @param rerun - answer of `gh run rerun`

 @param startAgain - whether the wait may start failed jobs again

 @param repo - repository to name, when one is

 @returns the outcome, the calls, the sleeps and the printed lines
 */
async function follow({
  views,
  annotations = [json(recordedJobWithoutMachineAnnotations)],
  rerun = json(''),
  startAgain = true,
  repo,
}: {
  readonly views: readonly ProgramResult[];
  readonly annotations?: readonly ProgramResult[];
  readonly rerun?: ProgramResult;
  readonly startAgain?: boolean;
  readonly repo?: string;
}) {
  const calls: ProgramCall[] = [];
  const sleeps: number[] = [];
  const printed: string[] = [];
  const viewQueue = [...views];
  const annotationQueue = [...annotations];
  const aboutRun = runRequestsFrom(function viewOf() {
    return next(viewQueue);
  });
  /**
   Take the next answer of a queue, keeping the last one.
   */
  function next(queue: ProgramResult[]): ProgramResult {
    const answer = queue.length > 1 ? queue.shift() : queue[0];
    return answer ?? refused('no answer scripted');
  }
  const outcome = await followRunOutcome({
    options: repo === undefined ? options : {
      ...options,
      repo
    },
    run: async function run(call) {
      calls.push(call);
      if (call.args.includes('--method=POST'))
        return rerun;
      return aboutRun(call) ?? next(annotationQueue);
    },
    sleep: async function sleep(milliseconds) {
      sleeps.push(milliseconds);
    },
    print: function print(line) {
      printed.push(line);
    },
    workflow: 'cargo-publish.yml',
    runId,
    startAgain
  });
  return {
    outcome,
    calls,
    sleeps,
    printed,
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
  if (!outcome.found)
    return '';
  const { conclusion } = outcome.value;
  return conclusion;
}

/**
 Reason of a wait that left a run unfinished.

 @param result - what the follow returned

 @returns the reason, or an empty text for a run that ended
 */
function reasonOf(result: Awaited<ReturnType<typeof follow>>): string {
  const { outcome } = result;
  return outcome.found ? '' : outcome.reason;
}

await describe({
  name: followRunOutcome.name,
  children: [
    describe({
      name: 'a run whose only job that did not pass got no machine',
      children: [
        it({
          name: 'names the job, starts the failed jobs again and follows the new attempt to its end',
          fn: async () => {
            const result = await follow({
              views: [
                view(),
                running,
                passed
              ]
            });
            expect(conclusionOf(result)).toBe('success');
            expect(result.printed).toContain(
              `cargo-publish.yml run ${runId}: GitHub had no machine for job ${jobName}; starting the failed jobs again: ${rerunLine}`,
            );
            expect(result.reruns
              .map(function argumentsOf(call) {
                return call.args;
              })).toEqual([['api', '--method=POST', `repos/{owner}/{repo}/actions/runs/${runId}/rerun-failed-jobs`]]);
            expect(result.calls).toContainEqual({
              program: 'gh',
              args: ['api', `repos/{owner}/{repo}/check-runs/${String(jobId)}/annotations`],
              cwd: '/repo',
            });
          },
        }),
        it({
          name: 'starts the failed jobs again also when the merge job ended red because of it',
          fn: async () => {
            const result = await follow({
              views: [
                view({ jobs: [recordedJob, failedMergeJob] }),
                running,
                passed
              ]
            });
            expect(conclusionOf(result)).toBe('success');
            expect(result.reruns).toHaveLength(1);
          },
        }),
        it({
          name: 'does not take the old attempt for the new one while GitHub still answers with it',
          fn: async () => {
            const result = await follow({
              views: [
                view(),
                view(),
                passed
              ]
            });
            expect(conclusionOf(result)).toBe('success');
            expect(result.reruns).toHaveLength(1);
            expect(result.printed).toContain(`cargo-publish.yml run ${runId} still shows attempt 1; waiting up to ${bound}`);
          },
        }),
        it({
          name: 'gives up at its bound when no new attempt ever shows, saying what it did and how to go on',
          fn: async () => {
            const result = await follow({ views: [view()] });
            expect(result.outcome).toEqual({
              found: false,
              reason: `No attempt after attempt 1 showed within ${bound}. GitHub had no machine for some of its jobs, so this wait started the failed jobs again 1 time. Look with gh run view ${runId}, then run this command again.`,
            });
            expect(result.reruns).toHaveLength(1);
            expect(result.sleeps).toHaveLength(options.followAttempts - 1);
          },
        }),
        it({
          name: 'says what it did when the new attempt is still going at the bound',
          fn: async () => {
            const result = await follow({
              views: [
                view(),
                running
              ]
            });
            const reason = reasonOf(result);
            expect(reason).toContain('The run was still going');
            expect(reason).toContain('started the failed jobs again 1 time.');
          },
        }),
        it({
          name: 'says what it did when the run cannot be read at the bound',
          fn: async () => {
            const result = await follow({
              views: [
                view(),
                refused('HTTP 502')
              ]
            });
            const reason = reasonOf(result);
            expect(reason).toContain('could not be read');
            expect(reason).toContain('started the failed jobs again 1 time.');
          },
        }),
        it({
          name: 'starts no job again at the last look and says how to by hand',
          fn: async () => {
            const result = await follow({
              views: [
                view(),
                view({ attempt: 2 }),
                view({ attempt: 3 }),
                view({ attempt: 4 }),
                view({ attempt: 5 })
              ]
            });
            expect(conclusionOf(result)).toBe('failure');
            expect(result.reruns).toHaveLength(options.followAttempts - 1);
            expect(result.printed).toContain(
              `cargo-publish.yml run ${runId}: GitHub had no machine for job ${jobName}; not started again, because the ${bound} this wait follows one run are used up. Run ${rerunLine}, then this command again.`,
            );
            expect(result.printed.at(-1)).toContain('started the failed jobs again 4 times.');
          },
        }),
        it({
          name: 'ends with the run failed when the new attempt fails for work that ran, and says it had started jobs again',
          fn: async () => {
            const result = await follow({
              views: [
                view(),
                view({
                  attempt: 2,
                  jobs: [{
                    ...recordedJob,
                    conclusion: 'failure',
                    steps: [{ name: 'Build', status: 'completed', conclusion: 'failure' }]
                  }]
                })
              ]
            });
            expect(conclusionOf(result)).toBe('failure');
            expect(result.reruns).toHaveLength(1);
            expect(result.printed.at(-1)).toContain('started the failed jobs again 1 time.');
          },
        }),
        it({
          name: 'ends when gh refuses to start the jobs again, with the reason and the line to try by hand',
          fn: async () => {
            const result = await follow({
              views: [view()],
              rerun: refused('run cannot be rerun')
            });
            expect(conclusionOf(result)).toBe('failure');
            expect(result.sleeps).toHaveLength(0);
            expect(result.printed.at(-1)).toBe(
              `cargo-publish.yml run ${runId}: could not start the failed jobs again (run cannot be rerun). Look with gh run view ${runId}; if they are not running, run ${rerunLine}, then this command again.`,
            );
          },
        }),
        it({
          name: 'names the repository in every call and in the line to paste',
          fn: async () => {
            const result = await follow({
              views: [
                view(),
                passed
              ],
              repo: 'o/r'
            });
            expect(result.reruns[0]?.args).toContain(`repos/o/r/actions/runs/${runId}/rerun-failed-jobs`);
            expect(result.printed.join('\n')).toContain(`${rerunLine} --repo=o/r`);
            expect(result.calls.some(function asksRepository(call) {
              return call.args[1] === `repos/o/r/check-runs/${String(jobId)}/annotations`;
            })).toBe(true);
          },
        }),
      ],
    }),
    describe({
      name: 'annotations that cannot be read',
      children: [
        ...[
          { label: 'gh fails', answer: refused('HTTP 502'), said: 'HTTP 502' },
          { label: 'gh fails silently', answer: refused(''), said: 'gh exited with status 1' },
          { label: 'the answer is not JSON', answer: { status: 0, stdout: '<html>', stderr: '' }, said: 'JSON' },
          { label: 'the answer is no list', answer: json({}), said: 'not a list' },
        ].map(function unreadable({ label, answer, said }) {
          return it({
            name: `asks again on the next look when ${label}`,
            fn: async () => {
              const result = await follow({
                views: [
                  view(),
                  view(),
                  passed
                ],
                annotations: [
                  answer,
                  json(recordedJobWithoutMachineAnnotations)
                ]
              });
              expect(result.printed[0]).toContain('could not read whether its cancelled jobs got a machine');
              expect(result.printed[0]).toContain(said);
              expect(result.reruns).toHaveLength(1);
              expect(conclusionOf(result)).toBe('success');
            },
          });
        }),
        it({
          name: 'starts nothing and says what to check when they are still unreadable at the last look',
          fn: async () => {
            const result = await follow({
              views: [view()],
              annotations: [refused('HTTP 502')]
            });
            expect(conclusionOf(result)).toBe('failure');
            expect(result.reruns).toHaveLength(0);
            expect(result.printed.at(-1)).toBe(
              `cargo-publish.yml run ${runId}: could not read whether its cancelled jobs got a machine (HTTP 502), so they were not started again. If GitHub says a job was not acquired by a runner, run ${rerunLine}, then this command again.`,
            );
          },
        }),
      ],
    }),
    describe({
      name: 'a run that is not started again',
      children: [
        ...[
          { label: 'a person canceled the run', answer: view({ conclusion: 'cancelled' }), annotations: recordedAnnotations },
          {
            label: 'the job reports a step, so it had a machine',
            answer: viewOfJob({ steps: [{ name: 'Set up job', status: 'completed', conclusion: 'success' }] }),
            annotations: recordedAnnotations
          },
          { label: 'the job failed instead of being cancelled', answer: viewOfJob({ conclusion: 'failure' }), annotations: recordedAnnotations },
          { label: 'the job has no identifier to ask about', answer: viewOfJob({ databaseId: 'none' }), annotations: recordedAnnotations },
          { label: 'the job says a person canceled it', answer: view(), annotations: canceledByPerson },
          { label: 'the job has no annotation', answer: view(), annotations: json([]) },
        ].map(function stands({ label, answer, annotations }) {
          return it({
            name: `because ${label}`,
            fn: async () => {
              const result = await follow({
                views: [answer],
                annotations: [annotations]
              });
              expect(result.outcome
                .found).toBe(true);
              expect(result.reruns).toHaveLength(0);
              expect(result.sleeps).toHaveLength(0);
              expect(result.printed).toEqual([]);
            },
          });
        }),
        ...[
          {
            label: 'ran and failed',
            other: {
              ...recordedJob,
              databaseId: 1,
              conclusion: 'failure',
              steps: [{ name: 'Build', status: 'completed', conclusion: 'failure' }]
            },
            annotations: [recordedAnnotations]
          },
          { label: 'a person canceled', other: { ...recordedJob, databaseId: 1 }, annotations: [recordedAnnotations, canceledByPerson] },
          {
            label: 'a person canceled, while another cannot be read',
            other: { ...recordedJob, databaseId: 1 },
            annotations: [refused('HTTP 502'), canceledByPerson]
          },
        ].map(function oneOfTwo({ label, other, annotations }) {
          return it({
            name: `because besides the job without a machine there is one that ${label}`,
            fn: async () => {
              const result = await follow({
                views: [view({ jobs: [recordedJob, other] })],
                annotations
              });
              expect(result.reruns).toHaveLength(0);
              expect(result.printed).toEqual([]);
            },
          });
        }),
        it({
          name: 'because the merge job alone failed, which is no missing machine',
          fn: async () => {
            const result = await follow({ views: [view({ jobs: [failedMergeJob] })] });
            expect(result.reruns).toHaveLength(0);
            expect(result.printed).toEqual([]);
          },
        }),
        it({
          name: 'because the run failed with no job that did not pass, so there is nothing to start',
          fn: async () => {
            const result = await follow({ views: [view({ jobs: [] })] });
            expect(result.reruns).toHaveLength(0);
            expect(result.printed).toEqual([]);
          },
        }),
        it({
          name: 'because the caller did not ask for jobs to be started again',
          fn: async () => {
            const result = await follow({
              views: [view()],
              startAgain: false
            });
            // The run and its jobs.
            expect(result.calls).toHaveLength(2);
            expect(result.printed).toEqual([]);
          },
        }),
      ],
    }),
    describe({
      name: waitForPublish.name,
      children: [
        it({
          name: 'starts no job again, since only the release wait does',
          fn: async () => {
            const calls: ProgramCall[] = [];
            const aboutRun = runRequestsFrom(function viewOf() {
              return view();
            });
            await waitForPublish({
              options: {
                ...options,
                crateName: 'c',
                sha: 'abcdef0',
                version: '1.0.0',
                workflow: 'cargo-publish.yml',
                attempts: 1,
                runLimit: 10,
                tagTemplate: '{crate}-v{version}',
                assetTemplates: [],
                userAgent: 'agent',
                maxTimeSeconds: 30,
                shipsReleaseArchives: false,
                olderVersions: { yanked: false, reason: 'the fixture keeps them' },
              },
              run: async function run(call) {
                calls.push(call);
                const about = aboutRun(call);
                if (about !== undefined)
                  return about;
                if (call.args[1]?.includes('/runs?') === true)
                  return json({ workflow_runs: [{ id: 42, head_sha: 'abcdef0' }] });
                return recordedAnnotations;
              },
              sleep: async function sleep() {},
              print: function print() {},
            });
            expect(calls.some(function isRerun(call) {
              return call.args.includes('--method=POST');
            })).toBe(false);
          },
        }),
      ],
    }),
    describe({
      name: 'the message that says no machine took a job',
      children: [
        it({
          name: 'is the one the recorded job carries',
          fn: async () => {
            expect((recordedJobWithoutMachineAnnotations as readonly { message: string }[])
              .map(function messageOf(annotation) {
                return annotation.message;
              })).toContain(noMachineAnnotation);
          },
        }),
      ],
    }),
  ],
});
