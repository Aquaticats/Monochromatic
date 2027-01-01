import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  recordedCargoPublishRunPassed,
  recordedReleaseRunFailed,
  recordedReleaseRunPassed,
  recordedRunStillGoing,
  restJobsOf,
  restRunOf,
} from './fixture/recorded-run-answers.ts';
import realAnswers from './fixture/gh-api-answers-about-runs.json' with { type: 'json' };
import {
  describeRunFailures,
  describeRunOutcome,
  isRunCompleted,
  jobsStillGoing,
  parseJobsPage,
  parseRunOutcome,
  runPassed,
} from './run-outcome.ts';

/**
 Read a recorded run answer the way the wait reads it.

 @param recorded - the answer as the fixture holds it
 @returns the run's own account of itself, which must parse
 */
function parseRecorded(recorded: unknown) {
  const parsed = parseRunOutcome({
    run: restRunOf(recorded),
    jobs: restJobsOf(recorded),
  });
  if (!parsed.found)
    throw new Error(`the recorded answer did not parse: ${parsed.reason}`);
  return parsed.value;
}

await describe({
  name: '',
  children: [
    describe({
      name: parseRunOutcome.name,
      children: [
        it({
          name: 'reads a real release run that completed with success, with both of its jobs',
          fn: async () => {
            const outcome = parseRecorded(recordedReleaseRunPassed);
            expect(outcome.workflowName).toBe('crate-release');
            expect(outcome.status).toBe('completed');
            expect(outcome.conclusion).toBe('success');
            expect(outcome.createdAt).toBe('2026-11-11T00:55:54Z');
            expect(outcome.jobs.map(function nameOf(job) {
              return `${job.name} ${job.status} ${job.conclusion}`;
            })).toEqual(['release completed success', 'publish completed success']);
            expect(isRunCompleted(outcome)).toBe(true);
            expect(runPassed(outcome)).toBe(true);
            expect(jobsStillGoing(outcome)).toEqual([]);
            expect(describeRunFailures(outcome)).toEqual([]);
          },
        }),
        it({
          name: 'reads a real release run that failed, and names the step of the job that failed',
          fn: async () => {
            const outcome = parseRecorded(recordedReleaseRunFailed);
            expect(outcome.workflowName).toBe('crate-release');
            expect(outcome.conclusion).toBe('failure');
            expect(runPassed(outcome)).toBe(false);
            // The publish job was skipped because the release job never pushed, and a skipped job is no failure.
            expect(describeRunFailures(outcome)).toEqual([
              'job release concluded failure at step "Install Node, pnpm and the workspace dependencies"',
            ]);
          },
        }),
        it({
          name: 'reads the real cargo-publish run that built the archives, whose skipped jobs are no failures',
          fn: async () => {
            const outcome = parseRecorded(recordedCargoPublishRunPassed);
            expect(outcome.workflowName).toBe('cargo-publish');
            expect(outcome.conclusion).toBe('success');
            expect(runPassed(outcome)).toBe(true);
            expect(outcome.jobs.length).toBeGreaterThan(1);
            expect(outcome.jobs.some(function isSkipped(job) {
              return job.conclusion === 'skipped';
            })).toBe(true);
            expect(outcome.jobs.some(function builtArchives(job) {
              return job.name.startsWith('gpc-build-binary')
                && (job.conclusion === 'success');
            })).toBe(true);
            expect(describeRunFailures(outcome)).toEqual([]);
          },
        }),
        it({
          name: 'reads a real run that is still going and lists the jobs it has not ended',
          fn: async () => {
            const outcome = parseRecorded(recordedRunStillGoing);
            expect(outcome.workflowName).toBe('Test Linux');
            expect(isRunCompleted(outcome)).toBe(false);
            expect(runPassed(outcome)).toBe(false);
            expect(jobsStillGoing(outcome).length).toBeGreaterThan(0);
            expect(describeRunOutcome({
              workflow: 'forbidden-strings.yml',
              runId: '7',
              outcome
            })).toContain('is still going: ');
          },
        }),
        it({
          name: 'reports a run that ended in no conclusion as ended, without calling it a pass',
          fn: async () => {
            const parsed = parseRunOutcome({
              run: '{"name":"cargo-publish","created_at":"2026-11-11T00:00:00Z","status":"completed","conclusion":null}',
              jobs: [],
            });
            expect(parsed.found).toBe(true);
            if (!parsed.found)
              return;
            expect(parsed.value.conclusion).toBe('');
            expect(runPassed(parsed.value)).toBe(false);
            expect(describeRunOutcome({
              workflow: 'cargo-publish.yml',
              runId: '42',
              outcome: parsed.value
            })).toBe('cargo-publish.yml run 42: completed with no conclusion');
          },
        }),
        it({
          name: 'refuses an answer that is not JSON, and says so',
          fn: async () => {
            const parsed = parseRunOutcome({
              run: 'watch exit 1',
              jobs: [],
            });
            expect(parsed.found).toBe(false);
            if (parsed.found)
              return;
            expect(parsed.reason).toContain('not JSON');
          },
        }),
        it({
          name: 'refuses an answer without a workflow name, a status or a creation time',
          fn: async () => {
            [
              '{"created_at":"2026-11-11T00:00:00Z","status":"completed"}',
              '{"name":"","created_at":"2026-11-11T00:00:00Z","status":"completed"}',
              '{"name":"cargo-publish","created_at":"2026-11-11T00:00:00Z"}',
              '{"name":"cargo-publish","status":"completed"}',
              '[]',
              'null',
            ].forEach(function isRefused(run) {
              expect(parseRunOutcome({
                run,
                jobs: [],
              }).found).toBe(false);
            });
          },
        }),
        it({
          name: 'keeps the jobs of an answer that reports none, so a run without jobs is still read',
          fn: async () => {
            const parsed = parseRunOutcome({
              run: '{"name":"cargo-publish","created_at":"2026-11-11T00:00:00Z","status":"in_progress","conclusion":null}',
              jobs: [],
            });
            expect(parsed.found).toBe(true);
            if (!parsed.found)
              return;
            expect(parsed.value.jobs).toEqual([]);
            expect(describeRunOutcome({
              workflow: 'cargo-publish.yml',
              runId: '42',
              outcome: parsed.value
            })).toBe('cargo-publish.yml run 42 is still going: in_progress');
          },
        }),
      ],
    }),
    describe({
      name: parseJobsPage.name,
      children: [
        it({
          name: 'reads how many jobs the run has and the jobs of the page, from a real answer',
          fn: async () => {
            const page = parseJobsPage(JSON.stringify(realAnswers.jobs));
            expect(page.found ? page.value.total : -1).toBe(realAnswers.jobs.total_count);
            expect(page.found ? page.value.jobs.length : -1).toBe(realAnswers.jobs.jobs.length);
          },
        }),
        ...[
          '',
          'not json',
          '[]',
          '{"jobs":[]}',
          '{"total_count":1}',
        ].map(function refusedCase(body) {
          return it({
            name: `reports no page for ${JSON.stringify(body)}`,
            fn: async () => {
              expect(parseJobsPage(body).found).toBe(false);
            },
          });
        }),
      ],
    }),
    describe({
      name: 'a real answer of GitHub',
      children: [
        it({
          name: 'is read with the names its jobs, their steps and their identifiers have there',
          fn: async () => {
            const parsed = parseRunOutcome({
              run: JSON.stringify(realAnswers.run),
              jobs: realAnswers.jobs.jobs,
            });
            expect(parsed.found).toBe(true);
            if (!parsed.found)
              return;
            expect(parsed.value.workflowName).toBe(realAnswers.run.name);
            expect(parsed.value.createdAt).toBe(realAnswers.run.created_at);
            expect(parsed.value.attempt).toBe(realAnswers.run.run_attempt);
            expect(runPassed(parsed.value)).toBe(true);
            expect(parsed.value.jobs.map(function idOf(job) {
              return job.databaseId;
            })).toEqual(realAnswers.jobs.jobs.map(function idOf(job) {
              return job.id;
            }));
            expect(parsed.value.jobs[0]?.steps[0]?.name).toBe('Set up job');
          },
        }),
      ],
    }),
    describe({
      name: describeRunOutcome.name,
      children: [
        it({
          name: 'names the workflow, the run and what the run concluded',
          fn: async () => {
            expect(describeRunOutcome({
              workflow: 'cargo-publish.yml',
              runId: '42935721432',
              outcome: parseRecorded(recordedCargoPublishRunPassed)
            })).toBe('cargo-publish.yml run 42935721432: completed with success');
          },
        }),
      ],
    }),
    describe({
      name: describeRunFailures.name,
      children: [
        it({
          name: 'names each job that did not pass, with the step that did not pass when it reports one',
          fn: async () => {
            const parsed = parseRunOutcome({
              run: '{"name":"crate-release","created_at":"2026-11-11T00:00:00Z","status":"completed","conclusion":"failure"}',
              jobs: [
                {
                  name: 'release',
                  status: 'completed',
                  conclusion: 'cancelled',
                  steps: []
                },
                {
                  name: 'publish',
                  status: 'completed',
                  conclusion: 'failure',
                  steps: [
                    {
                      name: 'Start cargo-publish for the crate on main',
                      number: 2,
                      status: 'completed',
                      conclusion: 'timed_out'
                    },
                  ]
                },
                {
                  name: 'detect',
                  status: 'completed',
                  conclusion: 'skipped',
                  steps: []
                },
              ],
            });
            expect(parsed.found).toBe(true);
            if (!parsed.found)
              return;
            expect(describeRunFailures(parsed.value)).toEqual([
              'job release concluded cancelled',
              'job publish concluded failure at step "Start cargo-publish for the crate on main"',
            ]);
          },
        }),
      ],
    }),
  ],
});
