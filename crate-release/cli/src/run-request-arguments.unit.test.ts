import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CrateReleaseError } from './error.ts';
import {
  buildDispatchedRunListArguments,
  buildRerunFailedArguments,
  buildRerunFailedRequestArguments,
  buildRunArguments,
  buildRunJobsArguments,
  buildRunListArguments,
  jobsAskedPerRequest,
} from './run-request-arguments.ts';

/**
 Run a builder that must throw and return what it threw.

 @param action - builder call under test

 @returns the thrown value
 */
function thrownBy(action: () => unknown): unknown {
  try {
    action();
  }
  catch (error) {
    return error;
  }
  throw new Error('The builder did not throw.');
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the requests about one run',
      children: [
        it({
          name: 'read the run, each page of its jobs, and ask for its failed jobs again',
          fn: async () => {
            expect(buildRunArguments({ runId: '123' })).toEqual([
              'api',
              'repos/{owner}/{repo}/actions/runs/123',
            ]);
            expect(buildRunJobsArguments({
              runId: '123',
              page: 2,
              repo: 'o/r',
            })).toEqual([
              'api',
              `repos/o/r/actions/runs/123/jobs?per_page=${String(jobsAskedPerRequest)}&page=2`,
            ]);
            expect(buildRerunFailedRequestArguments({
              runId: '123',
              repo: 'o/r',
            })).toEqual([
              'api',
              '--method=POST',
              'repos/o/r/actions/runs/123/rerun-failed-jobs',
            ]);
          },
        }),
        it({
          name: 'print the line a person runs to start failed jobs again',
          fn: async () => {
            expect(buildRerunFailedArguments({ runId: '123' })).toEqual([
              'run',
              'rerun',
              '123',
              '--failed',
            ]);
            expect(buildRerunFailedArguments({
              runId: '123',
              repo: 'o/r',
            })).toContain('--repo=o/r');
          },
        }),
        ...[
          '',
          '12a',
          '1/../2',
          '-1',
        ].map(function refusedIdentifier(runId) {
          return it({
            name: `refuse the run identifier ${JSON.stringify(runId)} everywhere`,
            fn: async () => {
              [
                () => buildRunArguments({ runId }),
                () => buildRunJobsArguments({
                  runId,
                  page: 1,
                }),
                () => buildRerunFailedArguments({ runId }),
                () => buildRerunFailedRequestArguments({ runId }),
              ].forEach(function refuses(action) {
                expect(thrownBy(action)).toBeInstanceOf(CrateReleaseError);
              });
            },
          });
        }),
      ],
    }),
    describe({
      name: 'the listings of runs',
      children: [
        it({
          name: 'list the latest runs of a workflow, and those a person started on a branch, with the branch written for a query',
          fn: async () => {
            expect(buildRunListArguments({
              workflow: 'cargo-publish.yml',
              limit: 10,
            })).toEqual([
              'api',
              'repos/{owner}/{repo}/actions/workflows/cargo-publish.yml/runs?per_page=10',
            ]);
            expect(buildDispatchedRunListArguments({
              workflow: 'cargo-publish.yml',
              branch: 'release/a-1.0.0',
              limit: 10,
              repo: 'o/r',
            })).toEqual([
              'api',
              'repos/o/r/actions/workflows/cargo-publish.yml/runs?branch=release%2Fa-1.0.0&event=workflow_dispatch&per_page=10',
            ]);
          },
        }),
        it({
          name: 'keep a workflow that looks like a path or a query inside its own part of the request',
          fn: async () => {
            expect(buildRunListArguments({
              workflow: '../a?b#c',
              limit: 1,
            })[1]).toBe('repos/{owner}/{repo}/actions/workflows/..%2Fa%3Fb%23c/runs?per_page=1');
          },
        }),
        it({
          name: 'refuse a repository that is not owner/name',
          fn: async () => {
            expect(thrownBy(() => buildRunListArguments({
              workflow: 'w.yml',
              limit: 1,
              repo: 'a/b/c',
            }))).toBeInstanceOf(CrateReleaseError);
          },
        }),
      ],
    }),
  ],
});
