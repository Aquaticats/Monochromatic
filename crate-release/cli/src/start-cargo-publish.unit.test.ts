import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { readFile } from 'node:fs/promises';

import {
  failureExitCode,
  jobsNotDecidingRelease,
  mergeJobName,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import { startCargoPublish } from './start-cargo-publish.ts';
import {
  jobBlocks,
} from './workflow-text.ts';

/**
 A finished program call.

 @param stdout - standard output
 @param status - exit status
 @param stderr - standard error
 @returns the finished call
 */
function answer(stdout: string, status = 0, stderr = ''): ProgramResult {
  return {
    status,
    stdout,
    stderr,
  };
}

/**
 A run as GitHub's API prints it.

 @param status - run status
 @param conclusion - run conclusion, null until ended
 @param branch - head branch
 @param link - html address
 @returns the JSON text
 */
function runJson({
  status = 'in_progress',
  conclusion = null,
  branch = 'release/c-1.0.0',
  link = 'https://github.com/o/r/actions/runs/600',
}: {
  readonly status?: string;
  readonly conclusion?: unknown;
  readonly branch?: string;
  readonly link?: string;
} = {}): string {
  return JSON.stringify({
    name: 'cargo-publish',
    created_at: '2026-12-28T11:00:00Z',
    status,
    conclusion,
    run_attempt: 1,
    head_branch: branch,
    html_url: link,
  });
}

/**
 A job as GitHub's jobs endpoint prints it.

 @param name - job name
 @param status - job status
 @param conclusion - job conclusion
 @returns the job object
 */
function job(name: string, status: string, conclusion: unknown): unknown {
  return {
    id: 1,
    name,
    status,
    conclusion,
    steps: [],
  };
}

/**
 The workflow listing holding the given runs.

 @param runs - entries of `workflow_runs`
 @returns JSON text
 */
function listing(runs: readonly unknown[]): string {
  return JSON.stringify({ workflow_runs: runs });
}

/**
 One run entry of the workflow listing.

 @param id - run identifier
 @param branch - head branch
 @param status - run status
 @param link - html address
 @returns the entry
 */
function listedRun({
  id,
  branch,
  status = 'in_progress',
  link,
}: {
  readonly id: number;
  readonly branch: string;
  readonly status?: string;
  readonly link?: string;
}): unknown {
  return {
    id,
    status,
    head_branch: branch,
    html_url: link ?? `https://github.com/o/r/actions/runs/${String(id)}`,
  };
}

/**
 Run `startCargoPublish` against scripted answers.
 */
async function record({
  listAnswer = answer(listing([])),
  runAnswer = (): ProgramResult => answer(runJson()),
  jobsAnswer = (): ProgramResult => answer(JSON.stringify({
    total_count: 3,
    jobs: [
      job('publish-crate (c)', 'completed', 'success'),
      job(mergeJobName, 'completed', 'success'),
      job('git-wrapper-release-check / release gate stages', 'in_progress', null),
    ],
  })),
  cancelAnswer = answer(''),
  dispatchAnswer = answer('https://github.com/o/r/actions/runs/999\n'),
  crate = 'c',
  branch = 'release/c-1.0.0',
  dryRun = false,
  buildAndTestOnly = false,
}: {
  readonly listAnswer?: ProgramResult;
  readonly runAnswer?: (runId: string) => ProgramResult;
  readonly jobsAnswer?: (runId: string) => ProgramResult;
  readonly cancelAnswer?: ProgramResult;
  readonly dispatchAnswer?: ProgramResult;
  readonly crate?: string;
  readonly branch?: string;
  readonly dryRun?: boolean;
  readonly buildAndTestOnly?: boolean;
}) {
  /**
   Every call made.
   */
  const calls: ProgramCall[] = [];
  /**
   Every printed line.
   */
  const printed: string[] = [];
  const status = await startCargoPublish({
    root: '/repo',
    crate,
    branch,
    dryRun,
    buildAndTestOnly,
    releaseCommit: 'a'.repeat(40),
    repo: 'o/r',
    run: async function answerCall(call): Promise<ProgramResult> {
      calls.push(call);
      if (call.program !== 'gh')
        return answer('', 1, 'unexpected program');
      if (call.args[0] === 'workflow')
        return dispatchAnswer;
      if (call.args.includes('--method=POST') && call.args.some(function isCancel(arg) {
        return arg.endsWith('/cancel');
      }))
        return cancelAnswer;
      if (call.args[0] === 'api') {
        const path = call.args[1] ?? '';
        if (path.includes('/runs?per_page='))
          return listAnswer;
        const marker = '/actions/runs/';
        const at = path.indexOf(marker);
        if ((at !== (-1))) {
          const rest = path.slice(at + marker.length);
          const slash = rest.indexOf('/');
          if (slash === (-1))
            return runAnswer(rest);
          if (rest.slice(slash).startsWith('/jobs?'))
            return jobsAnswer(rest.slice(0, slash));
        }
      }
      return answer('', 1, 'unexpected call');
    },
    print: function print(line) {
      printed.push(line);
    },
  });
  return {
    status,
    calls,
    printed,
  };
}

/**
 The cancel calls of a recorded run.

 @param calls - every call
 @returns the cancel requests
 */
function cancelCalls(calls: readonly ProgramCall[]): readonly ProgramCall[] {
  return calls.filter(function isCancel(call) {
    return call.args.includes('--method=POST') && call.args.some(function isCancelPath(arg) {
      return arg.endsWith('/cancel');
    });
  });
}

/**
 Whether the workflow dispatch happened.

 @param calls - every call
 @returns true when `gh workflow run cargo-publish.yml` was called
 */
function dispatched(calls: readonly ProgramCall[]): boolean {
  return calls.some(function isDispatch(call) {
    return (call.program === 'gh') && (call.args[0] === 'workflow') && (call.args[1] === 'run');
  });
}

await describe({
  name: startCargoPublish.name,
  children: [
    it({
      name: 'cancels an unfinished run only after merge-release ended and passed with a check still open, rereads it, prints its link, then starts the new run',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0' })])),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(1);
        const cancelAt = result.calls.findIndex(function isCancel(call) {
          return call.args.includes('--method=POST');
        });
        const dispatchAt = result.calls.findIndex(function isDispatch(call) {
          return call.args[0] === 'workflow';
        });
        expect(cancelAt).toBeGreaterThan(-1);
        expect(cancelAt).toBeLessThan(dispatchAt);
        // The run is read once to decide and once more just before the cancel.
        expect(result.calls.filter(function readsRun(call) {
          return call.args[1]?.endsWith('/actions/runs/600') === true;
        })).toHaveLength(2);
        expect(result.printed.join('\n')).toContain('cancelled cargo-publish.yml run 600 of c');
        expect(result.printed.join('\n')).toContain('https://github.com/o/r/actions/runs/600');
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'leaves alone a run where only detect is listed and passed while a check is open',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0' })])),
          jobsAnswer: () => answer(JSON.stringify({
            total_count: 2,
            jobs: [
              job('detect', 'completed', 'success'),
              job('git-wrapper-release-check / release gate stages', 'in_progress', null),
            ],
          })),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(0);
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'leaves alone a run where the builds passed and no create-release or merge-release is listed yet',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0' })])),
          jobsAnswer: () => answer(JSON.stringify({
            total_count: 3,
            jobs: [
              job('detect', 'completed', 'success'),
              job('build-binary (c, x86_64-unknown-linux-gnu)', 'completed', 'success'),
              job('git-wrapper-release-check / release gate stages', 'in_progress', null),
            ],
          })),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(0);
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'leaves a run alone when merge-release failed and a check is open',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0' })])),
          jobsAnswer: () => answer(JSON.stringify({
            total_count: 3,
            jobs: [
              job('publish-crate (c)', 'completed', 'success'),
              job(mergeJobName, 'completed', 'failure'),
              job('git-wrapper-release-check / release gate stages', 'in_progress', null),
            ],
          })),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(0);
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'leaves a run alone when a deciding job is still open',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0' })])),
          jobsAnswer: () => answer(JSON.stringify({
            total_count: 3,
            jobs: [
              job('publish-crate (c)', 'in_progress', null),
              job(mergeJobName, 'completed', 'success'),
              job('git-wrapper-zfs-worktree-tests / share (0)', 'in_progress', null),
            ],
          })),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(0);
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'leaves a run alone when a deciding job failed even if merge-release passed',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0' })])),
          jobsAnswer: () => answer(JSON.stringify({
            total_count: 3,
            jobs: [
              job('create-release (c)', 'completed', 'failure'),
              job(mergeJobName, 'completed', 'success'),
              job('git-wrapper-release-check / release gate stages', 'in_progress', null),
            ],
          })),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(0);
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'never cancels a real run of the crate when a rehearsal is started beside it',
      fn: async () => {
        const result = await record({
          branch: 'release/dry-run-c-1.0.0',
          dryRun: true,
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0' })])),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(0);
        expect(result.calls.some(function readsJobs(call) {
          return call.args[1]?.includes('/jobs?') === true;
        })).toBe(false);
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'never cancels a rehearsal run of the crate when a real run is started beside it',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/dry-run-c-0.9.0' })])),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(0);
        expect(result.calls.some(function readsJobs(call) {
          return call.args[1]?.includes('/jobs?') === true;
        })).toBe(false);
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'never cancels a run of another crate, even when its branch starts the same way',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([
            listedRun({ id: 601, branch: 'release/other-1.0.0' }),
            listedRun({ id: 602, branch: 'release/c-extra-1.0.0' }),
          ])),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(0);
        expect(result.calls.some(function readsJobs(call) {
          return call.args[1]?.includes('/jobs?') === true;
        })).toBe(false);
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'starts the new run anyway when the unfinished runs cannot be asked about',
      fn: async () => {
        const result = await record({
          listAnswer: answer('', 1, 'HTTP 502'),
        });
        expect(result.status).toBe(0);
        expect(result.printed.join('\n')).toContain('could not look for an unfinished cargo-publish.yml run of c');
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'starts the new run anyway when cancelling the old one fails',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0' })])),
          cancelAnswer: answer('', 1, 'HTTP 500'),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(1);
        expect(result.printed.join('\n')).toContain('could not cancel cargo-publish.yml run 600 of c');
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'says the cancel is unknown when its answer is lost, not that the new run waits as before',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0' })])),
          cancelAnswer: answer('', 1, 'Post "https://api.github.com/repos/o/r/actions/runs/600/cancel": dial tcp 140.82.121.4:443: i/o timeout'),
        });
        const text = result.printed.join('\n');
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(1);
        expect(text).toContain('unknown');
        expect(text).not.toContain('the new run waits in the queue as before');
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'says the publish run is unknown when the dispatch answer is lost, not that it was not started',
      fn: async () => {
        const result = await record({
          dispatchAnswer: answer('', 1, 'Post "https://api.github.com/repos/o/r/actions/workflows/cargo-publish.yml/dispatches": dial tcp 140.82.121.4:443: i/o timeout'),
        });
        const text = result.printed.join('\n');
        expect(result.status).toBe(failureExitCode);
        expect(dispatched(result.calls)).toBe(true);
        expect(text).toContain('unknown');
        expect(text).not.toContain('cargo-publish.yml was not started');
      },
    }),
    it({
      name: 'ignores a completed run and starts the new run without reading its jobs',
      fn: async () => {
        const result = await record({
          listAnswer: answer(listing([listedRun({ id: 600, branch: 'release/c-0.9.0', status: 'completed' })])),
        });
        expect(result.status).toBe(0);
        expect(cancelCalls(result.calls)).toHaveLength(0);
        expect(result.calls.some(function readsJobs(call) {
          return call.args[1]?.includes('/jobs?') === true;
        })).toBe(false);
        expect(dispatched(result.calls)).toBe(true);
      },
    }),
    it({
      name: 'starts both Git wrapper release checks in a rehearsal through the cargo-publish run, once',
      fn: async () => {
        const result = await record({
          branch: 'release/dry-run-c-1.0.0',
          dryRun: true,
        });
        expect(result.status).toBe(0);
        /**
         The calls that start a workflow.
         */
        const dispatches = result.calls.filter(function isDispatch(call) {
          return (call.program === 'gh') && (call.args[0] === 'workflow') && (call.args[1] === 'run');
        });
        expect(dispatches).toHaveLength(1);
        expect(dispatches[0]?.args).toContain('--raw-field=run-git-wrapper-release-checks=true');
        expect(result.calls.some(function startsCheckDirectly(call) {
          return call.args.includes('git-wrapper-release-check.yml')
            || call.args.includes('git-wrapper-zfs-worktree-tests.yml');
        })).toBe(false);
      },
    }),
    it({
      name: 'starts a build-and-test-only rehearsal without asking for the two Git wrapper checks',
      fn: async () => {
        const result = await record({
          branch: 'release/dry-run-c-1.0.0',
          dryRun: true,
          buildAndTestOnly: true,
        });
        expect(result.status).toBe(0);
        /**
         The dispatch call.
         */
        const dispatch = result.calls.find(function isDispatch(call) {
          return (call.program === 'gh') && (call.args[0] === 'workflow') && (call.args[1] === 'run');
        });
        expect(dispatch?.args).toContain('--raw-field=build-and-test-only=true');
        expect(dispatch?.args.join(' ')).not.toContain('run-git-wrapper-release-checks');
      },
    }),
    it({
      name: 'refuses build-and-test-only for a real release, because a published version keeps all its checks',
      fn: async () => {
        let caught: unknown;
        try {
          await startCargoPublish({
            root: '/repo',
            crate: 'c',
            branch: 'release/c-1.0.0',
            dryRun: false,
            buildAndTestOnly: true,
            releaseCommit: 'a'.repeat(40),
            repo: 'o/r',
            run: async function refusesToRun() {
              throw new Error('no program may run');
            },
            print: function print() {},
          });
        }
        catch (error) {
          caught = error;
        }
        expect(caught).toBeInstanceOf(CrateReleaseError);
        expect((caught as Error).message).toContain('published version keeps all its checks');
      },
    }),
    it({
      name: 'leaves the optional check input off a real release, which runs both checks without it',
      fn: async () => {
        const result = await record({ dryRun: false });
        expect(result.status).toBe(0);
        /**
         The dispatch call.
         */
        const dispatch = result.calls.find(function isDispatch(call) {
          return (call.program === 'gh') && (call.args[0] === 'workflow') && (call.args[1] === 'run');
        });
        expect(dispatch?.args.join(' ')).not.toContain('run-git-wrapper-release-checks');
      },
    }),
    it({
      name: 'has merge-release need every other deciding job of cargo-publish.yml, so a newly added deciding job fails here',
      fn: async () => {
        /**
         The publish workflow's lines.
         */
        const lines = (await readFile(
          new URL('../../../../.github/workflows/cargo-publish.yml', import.meta.url),
          'utf8',
        )).split('\n');
        /**
         Every job of the workflow.
         */
        const jobs = jobBlocks(lines);
        /**
         The last job.
         */
        const merge = jobs.find(function isMerge(candidate) {
          return candidate.id === mergeJobName;
        });
        expect(merge).toBeDefined();
        /**
         The `needs` line of the last job.
         */
        const needsLine = merge?.lines.find(function isNeeds(line) {
          return line.trim()
            .startsWith('needs:');
        }) ?? '';
        /**
         Jobs the last job needs.
         */
        const needs = needsLine.trim()
          .slice('needs: ['.length, -1)
          .split(',')
          .map(function trimmed(entry) {
            return entry.trim();
          });
        /**
         Every deciding job other than the last.
         */
        const deciding = jobs.map(function idOf(candidate) {
          return candidate.id;
        })
          .filter(function isDeciding(id) {
            return (id !== mergeJobName) && (!jobsNotDecidingRelease.includes(id));
          });
        expect(deciding.length).toBeGreaterThan(0);
        for (const id of deciding)
          expect(needs).toContain(id);
      },
    }),
  ],
});
