import { mkdir } from 'node:fs/promises';
import { homedir } from 'node:os';
import { join } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  failureExitCode,
  scratchSegments,
} from './constants.ts';
import captured from './fixture/gh-answers-about-release-branches.json' with { type: 'json' };
import { CrateReleaseError } from './error.ts';
import {
  type JobResults,
  parseJobResults,
} from './release-job-results.ts';
import { mergeRelease } from './release-merge.ts';
import {
  answered,
  compared,
  mergingRules,
  refAt,
  refNotFound,
  standInRunner,
  type StandInRule,
  succeeded,
} from './stand-in-runner.ts';

/**
 Made-up object names: the bump the release published, the head of main and a later commit on the branch.
 */
const bump = 'b'.repeat(40);
const mainHead = 'c'.repeat(40);
const later = 'd'.repeat(40);
const mergedTree = 'e'.repeat(40);

/**
 Folder the requests of the merge are written to in a test.
 */
const scratchParent = join(
  homedir(),
  ...scratchSegments,
);
await mkdir(
  scratchParent,
  { recursive: true },
);

/**
 The job results of a run in which everything planned passed, in the shape of the `needs` context
 (https://docs.github.com/en/actions/reference/workflows-and-actions/contexts#needs-context). A job whose matrix is
 empty is skipped.
 */
const passed: JobResults = {
  detect: { result: 'success' },
  'detection-result': { result: 'skipped' },
  'test-crate': { result: 'success' },
  'publish-crate': { result: 'success' },
  'publish-crate-stage-2': { result: 'skipped' },
  'publish-crate-stage-3': { result: 'skipped' },
  'publish-crate-alpha': { result: 'skipped' },
  'build-binary': { result: 'success' },
  'create-release': { result: 'success' },
  'create-release-alpha': { result: 'skipped' },
  'create-release-alpha-tested': { result: 'skipped' },
};

/**
 crates.io lists the version.
 */
const onCratesIo: StandInRule = {
  when: 'curl ',
  answers: [answered({ version: { created_at: '2026-12-24T00:00:00Z' } })],
};

/**
 The release tag of the version exists.
 */
const tagged: StandInRule = {
  when: 'git/ref/tags/crate-a-v0.1.1',
  answers: [refAt(bump)],
};

/**
 The release branch is at the published bump.
 */
const branchAtBump: StandInRule = {
  when: 'git/ref/heads/release/crate-a-0.1.1',
  answers: [refAt(bump)],
};

/**
 Deleting a branch works.
 */
const deletes: StandInRule = {
  when: '--method=DELETE',
  answers: [succeeded()],
};

/**
 What a test changes about the run.
 */
type Run = {
  readonly rules?: readonly StandInRule[];
  readonly needs?: JobResults;
  readonly rehearsal?: boolean;
  readonly branch?: string;
  readonly version?: string;
};

/**
 Run the merge.

 @param over - what differs from a real release that passed

 @returns the exit status, the calls and the printed lines
 */
async function merge(over: Run = {}): Promise<{
  readonly status: number;
  readonly calls: readonly string[];
  readonly lines: string;
}> {
  const stand = standInRunner([
    ...(over.rules ?? []),
    onCratesIo,
    tagged,
    ...mergingRules({
      base: 'main',
      baseHead: mainHead,
    }),
    branchAtBump,
    deletes,
  ]);
  const lines: string[] = [];
  await using scratch = await usingTempDirectory({
    parent: scratchParent,
    prefix: 'crate-release-merge-',
    canonicalize: true,
  });
  const status = await mergeRelease({
    merge: {
      root: '/work',
      repo: 'o/r',
      branch: over.branch ?? 'release/crate-a-0.1.1',
      releaseCommit: bump,
      rehearsal: over.rehearsal ?? false,
      crate: 'crate-a',
      version: over.version ?? '0.1.1',
      hasGithubRelease: true,
      defaultBranch: 'main',
      scratchDirectory: scratch.path,
      needs: over.needs ?? passed,
    },
    run: stand.run,
    print: function record(line) {
      lines.push(line);
    },
  });
  return {
    status,
    calls: stand.calls,
    lines: lines.join('\n'),
  };
}

/**
 The calls that change something.

 @param calls - every call

 @returns the writes, in order
 */
function writes(calls: readonly string[]): readonly string[] {
  return calls.filter(function changes(call) {
    return call.includes('--method=');
  });
}

/**
 The call that moves a branch to the merge commit, which is what merges the bump into it.

 @param base - branch merged into

 @returns the call
 */
function mergeInto(base: string): string {
  return `gh api repos/o/r/git/refs/heads/${base} --method=PATCH --raw-field=sha=${captured.commitByJobToken.sha} --field=force=false`;
}

await describe({
  name: '',
  children: [
    describe({
      name: mergeRelease.name,
      children: [
        it({
          name: 'merges the published bump into the default branch and deletes the release branch',
          fn: async () => {
            const { status, calls, lines } = await merge();
            expect(status).toBe(0);
            expect(writes(calls)).toHaveLength(2);
            expect(writes(calls)[0]).toContain(mergeInto('main'));
            expect(writes(calls)[1]).toBe('gh api repos/o/r/git/refs/heads/release/crate-a-0.1.1 --method=DELETE');
            expect(lines).toContain(captured.commitByJobToken.sha);
            expect(lines).toContain('signed by GitHub: true');
          },
        }),
        it({
          name: 'takes a default branch that holds the bump already as merged',
          fn: async () => {
            const { status, calls, lines } = await merge({
              rules: [{
                when: '/compare/',
                answers: [compared({
                  status: 'ahead',
                  files: [],
                })],
              }],
            });
            expect(status).toBe(0);
            expect(lines).toContain('holds');
            expect(writes(calls)).toEqual(['gh api repos/o/r/git/refs/heads/release/crate-a-0.1.1 --method=DELETE']);
          },
        }),
        it({
          name: 'keeps the release branch and says how to merge by hand when the merge conflicts',
          fn: async () => {
            const { status, calls, lines } = await merge({
              rules: [{
                when: 'git merge-tree',
                answers: [{
                  status: 1,
                  stdout: `${mergedTree}\npackage/a/Cargo.toml\n`,
                  stderr: '',
                }],
              }],
            });
            expect(status).toBe(failureExitCode);
            expect(calls.filter(function removes(call) {
              return call.includes('--method=DELETE');
            })).toEqual([]);
            expect(lines).toContain('crate-a 0.1.1 is published');
            expect(lines).toContain('git merge origin/release/crate-a-0.1.1');
          },
        }),
        it({
          name: 'merges nothing and keeps the branch when a manifest of the merged tree requires another version, and names it with the commands',
          fn: async () => {
            const { status, calls, lines } = await merge({
              rules: [
                {
                  when: 'git grep',
                  answers: [succeeded(`${mergedTree}:package/new-dependent/Cargo.toml\0`)],
                },
                {
                  when: 'git cat-file',
                  answers: [succeeded('[dependencies]\ncrate-a = { path = "../a", version = "=0.1.0" }\n')],
                },
              ],
            });
            expect(status).toBe(failureExitCode);
            expect(writes(calls)).toEqual([]);
            expect(lines).toContain('package/new-dependent/Cargo.toml requires "=0.1.0"');
            expect(lines).toContain('git merge origin/release/crate-a-0.1.1');
          },
        }),
        it({
          name: 'reports any other refusal of the merge with what GitHub said, and keeps the branch',
          fn: async () => {
            const { status, lines } = await merge({
              rules: [{
                when: '--method=PATCH',
                answers: [{
                  status: 1,
                  stdout: '',
                  stderr: 'gh: Resource not accessible by integration (HTTP 403)',
                }],
              }],
            });
            expect(status).toBe(failureExitCode);
            expect(lines).toContain('HTTP 403');
          },
        }),
        ...['publish-crate', 'create-release', 'build-binary', 'test-crate', 'detect', 'detection-result'].map(function failedJob(job) {
          return it({
            name: `merges nothing and keeps the branch when ${job} failed, so the version can be tried again`,
            fn: async () => {
              const { status, calls, lines } = await merge({
                needs: {
                  ...passed,
                  [job]: { result: 'failure' },
                },
              });
              expect(status).toBe(0);
              expect(calls).toEqual([]);
              expect(lines).toContain(job);
            },
          });
        }),
        it({
          name: 'merges nothing and ends red when a job was cancelled and none failed, since GitHub calls no such run failed',
          fn: async () => {
            const { status, calls, lines } = await merge({
              needs: {
                ...passed,
                'create-release': { result: 'cancelled' },
              },
            });
            expect(status).toBe(failureExitCode);
            expect(calls).toEqual([]);
            expect(lines).toContain('::error::Nothing is merged: create-release ended cancelled');
          },
        }),
        it({
          name: 'merges nothing and passes when a job failed beside a cancelled one, since the failed one ends the run red',
          fn: async () => {
            const { status, calls, lines } = await merge({
              needs: {
                ...passed,
                'build-binary': { result: 'cancelled' },
                'create-release': { result: 'failure' },
              },
            });
            expect(status).toBe(0);
            expect(calls).toEqual([]);
            expect(lines).toContain('::notice::Nothing is merged');
          },
        }),
        it({
          name: 'fails, and merges nothing, when no publish job ran',
          fn: async () => {
            const { status, calls } = await merge({
              needs: {
                ...passed,
                'publish-crate': { result: 'skipped' },
              },
            });
            expect(status).toBe(failureExitCode);
            expect(calls).toEqual([]);
          },
        }),
        it({
          name: 'merges nothing when crates.io does not list the version',
          fn: async () => {
            const { status, calls, lines } = await merge({
              rules: [{
                when: 'curl ',
                answers: [answered({ errors: [{ detail: 'crate `crate-a` does not have a version `0.1.1`' }] })],
              }],
            });
            expect(status).toBe(failureExitCode);
            expect(writes(calls)).toEqual([]);
            expect(lines).toContain('not on crates.io');
          },
        }),
        it({
          name: 'merges nothing when the release tag stands at another commit than the bump this run published',
          fn: async () => {
            const { status, calls, lines } = await merge({
              rules: [{
                when: 'git/ref/tags/',
                answers: [refAt(later)],
              }],
            });
            expect(status).toBe(failureExitCode);
            expect(writes(calls)).toEqual([]);
            expect(lines).toContain(later);
            expect(lines).toContain('crate-a-v0.1.1');
          },
        }),
        it({
          name: 'merges nothing when the release tag does not exist',
          fn: async () => {
            const { status, calls, lines } = await merge({
              rules: [{
                when: 'git/ref/tags/',
                answers: [refNotFound],
              }],
            });
            expect(status).toBe(failureExitCode);
            expect(writes(calls)).toEqual([]);
            expect(lines).toContain('crate-a-v0.1.1');
          },
        }),
        it({
          name: 'keeps a release branch that moved on from the published bump',
          fn: async () => {
            const { status, calls } = await merge({
              rules: [{
                when: 'git/ref/heads/release/crate-a-0.1.1',
                answers: [refAt(later)],
              }],
            });
            expect(status).toBe(0);
            expect(calls.filter(function removes(call) {
              return call.includes('--method=DELETE');
            })).toEqual([]);
          },
        }),
      ],
    }),
    describe({
      name: 'the merge of a dry run',
      children: [
        it({
          name: 'merges into the throwaway branch, never the default branch, and deletes both trial branches',
          fn: async () => {
            const { status, calls, lines } = await merge({
              rehearsal: true,
              branch: 'release/dry-run-crate-a-0.1.1',
              rules: [
                {
                  when: 'git/ref/heads/release/dry-run-target-crate-a-0.1.1',
                  answers: [refAt(mainHead)],
                },
                {
                  when: 'git/ref/heads/release/dry-run-crate-a-0.1.1',
                  answers: [refAt(bump)],
                },
              ],
            });
            expect(status).toBe(0);
            expect(writes(calls)[0]).toContain(mergeInto('release/dry-run-target-crate-a-0.1.1'));
            expect(writes(calls).slice(1)).toEqual([
              'gh api repos/o/r/git/refs/heads/release/dry-run-target-crate-a-0.1.1 --method=DELETE',
              'gh api repos/o/r/git/refs/heads/release/dry-run-crate-a-0.1.1 --method=DELETE',
            ]);
            expect(lines).toContain('signed by GitHub: true');
          },
        }),
        it({
          name: 'makes the throwaway branch at the default branch when the dispatch made none',
          fn: async () => {
            const { calls } = await merge({
              rehearsal: true,
              rules: [
                {
                  when: 'git/ref/heads/release/dry-run-target-',
                  answers: [refNotFound],
                },
                {
                  when: 'git/ref/heads/main',
                  answers: [refAt(mainHead)],
                },
                {
                  when: 'git/refs --method=POST',
                  answers: [succeeded()],
                },
              ],
            });
            expect(writes(calls)[0]).toBe(
              `gh api repos/o/r/git/refs --method=POST --raw-field=ref=refs/heads/release/dry-run-target-crate-a-0.1.1 --raw-field=sha=${mainHead}`,
            );
          },
        }),
        it({
          name: 'keeps a real release branch a dry run was run on',
          fn: async () => {
            const { calls } = await merge({
              rehearsal: true,
              rules: [{
                when: 'git/ref/heads/release/dry-run-target-',
                answers: [refAt(mainHead)],
              }],
            });
            expect(writes(calls).filter(function removesTheRelease(call) {
              return call.includes('heads/release/crate-a-0.1.1 --method=DELETE');
            })).toEqual([]);
          },
        }),
        it({
          name: 'ends red, and rehearses no merge, when a job was cancelled and none failed',
          fn: async () => {
            const { status, calls } = await merge({
              rehearsal: true,
              branch: 'release/dry-run-crate-a-0.1.1',
              needs: {
                ...passed,
                'build-binary': { result: 'cancelled' },
              },
              rules: [{
                when: 'git/ref/heads/release/dry-run-target-',
                answers: [refAt(mainHead)],
              }],
            });
            expect(status).toBe(failureExitCode);
            expect(writes(calls)).toEqual([
              'gh api repos/o/r/git/refs/heads/release/dry-run-target-crate-a-0.1.1 --method=DELETE',
            ]);
          },
        }),
        it({
          name: 'deletes the throwaway branch and keeps the trial branch for a re-run when a job failed',
          fn: async () => {
            const { status, calls } = await merge({
              rehearsal: true,
              branch: 'release/dry-run-crate-a-0.1.1',
              needs: {
                ...passed,
                'publish-crate': { result: 'failure' },
              },
              rules: [{
                when: 'git/ref/heads/release/dry-run-target-',
                answers: [refAt(mainHead)],
              }],
            });
            expect(status).toBe(0);
            expect(writes(calls)).toEqual([
              'gh api repos/o/r/git/refs/heads/release/dry-run-target-crate-a-0.1.1 --method=DELETE',
            ]);
          },
        }),
      ],
    }),
    describe({
      name: parseJobResults.name,
      children: [
        it({
          name: 'reads the result of each job',
          fn: async () => {
            const context = JSON.stringify({
              detect: {
                result: 'success',
                outputs: { releases: '[]' },
              },
            });
            expect(parseJobResults(context)).toEqual({ detect: { result: 'success' } });
          },
        }),
        ...['', 'not json', '[]', '{"detect":{}}'].map(function refused(text) {
          return it({
            name: `refuses ${JSON.stringify(text)}, which would read as nothing failed`,
            fn: async () => {
              let caught: unknown;
              try {
                parseJobResults(text);
              }
              catch (error) {
                caught = error;
              }
              expect(caught).toBeInstanceOf(CrateReleaseError);
            },
          });
        }),
      ],
    }),
  ],
},);
