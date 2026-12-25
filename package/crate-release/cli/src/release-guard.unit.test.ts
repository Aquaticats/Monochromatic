import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CrateReleaseError } from './error.ts';
import {
  assertTagCanBeMade,
  prepareReleaseBranches,
} from './release-branches-prepare.ts';
import {
  assertReleasable,
  type ReleaseSubject,
} from './release-guard.ts';
import {
  answered,
  compared,
  deleteOfMissingRef,
  refAlreadyExists,
  refAt,
  refNotFound,
  standInRunner,
  type StandInRule,
  succeeded,
} from './stand-in-runner.ts';

/**
 Made-up object names: the commit a person named, the head of the branch it has to be on, and what a broken release left
 on the version branch.
 */
const named = 'a'.repeat(40);
const head = 'b'.repeat(40);
const leftover = 'c'.repeat(40);

/**
 A crate that goes to crates.io and ships a GitHub release.
 */
const subject: ReleaseSubject = {
  root: '/work',
  repo: 'o/r',
  crate: 'crate-a',
  version: '0.1.1',
  hasGithubRelease: true,
};

/**
 The comparison of the named commit with the head when the branch moved on in the crate's own files, which is the case
 a release was refused for while it built what the branch held.
 */
const movedInTheCrate: StandInRule = {
  when: `compare/${named}...${head}`,
  answers: [
    compared({
      status: 'ahead',
      files: [
        'package/a/Cargo.toml',
        'package/a/src/lib.rs',
      ],
    }),
  ],
};

/**
 The named commit carries the release steps of this generation.
 */
const sameGeneration: StandInRule = {
  when: 'release-machinery-generation.json',
  answers: [answered({ generation: 1 })],
};

/**
 crates.io holds no such version, in the shape of its error answer.
 */
const notOnCratesIo: StandInRule = {
  when: 'curl ',
  answers: [answered({ errors: [{ detail: 'crate `crate-a` does not have a version `0.1.1`' }] })],
};

/**
 No release tag of the version.
 */
const noTag: StandInRule = {
  when: 'git/ref/tags/crate-a-v0.1.1',
  answers: [refNotFound],
};

/**
 Ask the checks that write nothing.

 @param rules - stand-in rules, tried before the defaults

 @param over - what differs from the fixture subject

 @returns the calls the checks made
 */
async function releasable({
  rules = [],
  over = {},
}: {
  readonly rules?: readonly StandInRule[];
  readonly over?: { readonly version?: string };
} = {}): Promise<readonly string[]> {
  const stand = standInRunner([
    ...rules,
    movedInTheCrate,
    sameGeneration,
    notOnCratesIo,
    noTag,
  ]);
  await assertReleasable({
    subject: {
      ...subject,
      ...over,
    },
    commit: named,
    branch: {
      name: 'main',
      head,
    },
    generation: 1,
    run: stand.run,
  });
  return stand.calls;
}

/**
 Run something that must be refused and hand back the refusal.

 @param action - what has to throw

 @returns the message of the refusal
 */
async function refusalOf(action: () => Promise<unknown>): Promise<string> {
  try {
    await action();
  }
  catch (error) {
    expect(error).toBeInstanceOf(CrateReleaseError);
    return (error as Error).message;
  }
  throw new Error('nothing was refused');
}

/**
 Make the branches of a release.

 @param rules - stand-in rules

 @param rehearsal - whether the run is a dry run

 @returns the branch made, the calls and the printed lines
 */
async function prepared({
  rules,
  rehearsal = false,
}: {
  readonly rules: readonly StandInRule[];
  readonly rehearsal?: boolean;
}): Promise<{
  readonly branch: string;
  readonly calls: readonly string[];
  readonly lines: readonly string[];
}> {
  const stand = standInRunner(rules);
  const lines: string[] = [];
  const branch = await prepareReleaseBranches({
    subject,
    commit: named,
    headCommit: head,
    rehearsal,
    run: stand.run,
    print: function record(line) {
      lines.push(line);
    },
  });
  return {
    branch,
    calls: stand.calls,
    lines,
  };
}

/**
 No other release branch of the crate.
 */
const noOtherBranches: StandInRule = {
  when: 'git/matching-refs/heads/release/crate-a-',
  answers: [answered([])],
};

await describe({
  name: '',
  children: [
    describe({
      name: assertReleasable.name,
      children: [
        it({
          name: 'releases a commit the branch holds although the branch moved on in files of the crate since',
          fn: async () => {
            const calls = await releasable();
            expect(calls.some(function compares(call) {
              return call.includes(`compare/${named}...${head}`);
            })).toBe(true);
          },
        }),
        it({
          name: 'releases the head of the branch itself',
          fn: async () => {
            await releasable({
              rules: [{
                when: 'compare/',
                answers: [compared({ status: 'identical' })],
              }],
            });
          },
        }),
        ...['behind', 'diverged'].map(function refusesStatus(status) {
          return it({
            name: `refuses a commit that is not on the branch: the branch is ${status} of it`,
            fn: async () => {
              const message = await refusalOf(async function ask() {
                await releasable({
                  rules: [{
                    when: 'compare/',
                    answers: [compared({ status })],
                  }],
                });
              });
              expect(message).toContain(named);
              expect(message).toContain('is not on main');
            },
          });
        }),
        it({
          name: 'refuses when GitHub cannot compare the commit with the branch',
          fn: async () => {
            const message = await refusalOf(async function ask() {
              await releasable({
                rules: [{
                  when: 'compare/',
                  answers: [refNotFound],
                }],
              });
            });
            expect(message).toContain('HTTP 404');
          },
        }),
        it({
          name: 'refuses a commit that holds no generation of the release steps',
          fn: async () => {
            const message = await refusalOf(async function ask() {
              await releasable({
                rules: [{
                  when: 'release-machinery-generation.json',
                  answers: [refNotFound],
                }],
              });
            });
            expect(message).toContain('older than the release steps');
          },
        }),
        it({
          name: 'refuses a commit whose release steps are of an earlier generation',
          fn: async () => {
            const message = await refusalOf(async function ask() {
              await releasable({
                rules: [{
                  when: 'release-machinery-generation.json',
                  answers: [answered({ generation: 0 })],
                }],
              });
            });
            expect(message).toContain('older than the release steps');
          },
        }),
        it({
          name: 'refuses a version crates.io lists already',
          fn: async () => {
            const message = await refusalOf(async function ask() {
              await releasable({
                rules: [{
                  when: 'curl ',
                  answers: [answered({ version: { created_at: '2026-12-01T00:00:00Z' } })],
                }],
              });
            });
            expect(message).toContain('is on crates.io already');
          },
        }),
        it({
          name: 'refuses a version whose release tag exists already',
          fn: async () => {
            const message = await refusalOf(async function ask() {
              await releasable({
                rules: [{
                  when: 'git/ref/tags/',
                  answers: [refAt(leftover)],
                }],
              });
            });
            expect(message).toContain('crate-a-v0.1.1');
          },
        }),
        it({
          name: 'refuses when crates.io cannot be asked, instead of taking the version for free',
          fn: async () => {
            const message = await refusalOf(async function ask() {
              await releasable({
                rules: [{
                  when: 'curl ',
                  answers: [{
                    status: 6,
                    stdout: '',
                    stderr: 'curl: (6) Could not resolve host: crates.io',
                  }],
                }],
              });
            });
            expect(message).toContain('could not be checked');
          },
        }),
        it({
          name: 'asks crates.io nothing about a version that never goes there',
          fn: async () => {
            const calls = await releasable({
              rules: [{
                when: 'git/ref/tags/',
                answers: [refNotFound],
              }],
              over: { version: '0.1.1-alpha.1' },
            });
            expect(calls.filter(function asksCratesIo(call) {
              return call.startsWith('curl ');
            })).toEqual([]);
          },
        }),
      ],
    }),
    describe({
      name: prepareReleaseBranches.name,
      children: [
        it({
          name: 'makes release/<crate>-<version> at the named commit',
          fn: async () => {
            const { branch, calls } = await prepared({
              rules: [
                noOtherBranches,
                {
                  when: 'git/ref/heads/release/crate-a-0.1.1',
                  answers: [refNotFound],
                },
                {
                  when: 'git/refs --method=POST',
                  answers: [succeeded()],
                },
              ],
            });
            expect(branch).toBe('release/crate-a-0.1.1');
            expect(calls).toContain(
              `gh api repos/o/r/git/refs --method=POST --raw-field=ref=refs/heads/release/crate-a-0.1.1 --raw-field=sha=${named}`,
            );
          },
        }),
        it({
          name: 'leaves a branch that is at the named commit already',
          fn: async () => {
            const { calls } = await prepared({
              rules: [
                noOtherBranches,
                {
                  when: 'git/ref/heads/release/crate-a-0.1.1',
                  answers: [refAt(named)],
                },
              ],
            });
            expect(calls.filter(function writes(call) {
              return call.includes('--method=');
            })).toEqual([]);
          },
        }),
        it({
          name: 'makes anew the branch a broken release left, and says which commit it held',
          fn: async () => {
            const { calls, lines } = await prepared({
              rules: [
                noOtherBranches,
                {
                  when: 'git/ref/heads/release/crate-a-0.1.1',
                  answers: [refAt(leftover)],
                },
                {
                  when: 'run list',
                  answers: [answered([{
                    databaseId: 7,
                    status: 'completed',
                  }])],
                },
                {
                  when: '--method=DELETE',
                  answers: [succeeded()],
                },
                {
                  when: '--method=POST',
                  answers: [succeeded()],
                },
              ],
            });
            expect(calls.filter(function writes(call) {
              return call.includes('--method=');
            })).toEqual([
              'gh api repos/o/r/git/refs/heads/release/crate-a-0.1.1 --method=DELETE',
              `gh api repos/o/r/git/refs --method=POST --raw-field=ref=refs/heads/release/crate-a-0.1.1 --raw-field=sha=${named}`,
            ]);
            expect(lines.join('\n')).toContain(leftover);
          },
        }),
        it({
          name: 'touches no branch while a publish run on it has not ended',
          fn: async () => {
            const stand = standInRunner([
              noOtherBranches,
              {
                when: 'git/ref/heads/release/crate-a-0.1.1',
                answers: [refAt(leftover)],
              },
              {
                when: 'run list',
                answers: [answered([{
                  databaseId: 7,
                  status: 'queued',
                }])],
              },
            ]);
            const message = await refusalOf(async function ask() {
              await prepareReleaseBranches({
                subject,
                commit: named,
                headCommit: head,
                rehearsal: false,
                run: stand.run,
                print: function ignore() {},
              });
            });
            expect(message).toContain('7');
            expect(stand.calls.filter(function writes(call) {
              return call.includes('--method=');
            })).toEqual([]);
          },
        }),
        it({
          name: 'says who can make the branch when GitHub refuses the token of a job',
          fn: async () => {
            // A stand-in: the refusal as reports of it give it (HTTP 403 "Resource not accessible by integration").
            const message = await refusalOf(async function ask() {
              await prepared({
                rules: [
                  noOtherBranches,
                  {
                    when: 'git/ref/heads/',
                    answers: [refNotFound],
                  },
                  {
                    when: '--method=POST',
                    answers: [{
                      status: 1,
                      stdout: '',
                      stderr: 'gh: Resource not accessible by integration (HTTP 403)',
                    }],
                  },
                ],
              });
            });
            expect(message).toContain('.github/workflows');
            expect(message).toContain('dispatch');
          },
        }),
        it({
          name: 'takes a branch another caller made at the same commit meanwhile as made',
          fn: async () => {
            const { branch } = await prepared({
              rules: [
                noOtherBranches,
                {
                  when: 'git/ref/heads/release/crate-a-0.1.1',
                  answers: [
                    refNotFound,
                    refAt(named),
                  ],
                },
                {
                  when: '--method=POST',
                  answers: [refAlreadyExists],
                },
              ],
            });
            expect(branch).toBe('release/crate-a-0.1.1');
          },
        }),
        it({
          name: 'gives a dry run a branch of its own and one to merge into, and no release branch',
          fn: async () => {
            const { branch, calls } = await prepared({
              rehearsal: true,
              rules: [
                noOtherBranches,
                {
                  when: 'git/ref/heads/release/dry-run-',
                  answers: [refNotFound],
                },
                {
                  when: '--method=POST',
                  answers: [succeeded()],
                },
              ],
            });
            expect(branch).toBe('release/dry-run-crate-a-0.1.1');
            expect(calls.filter(function writes(call) {
              return call.includes('--method=');
            })).toEqual([
              `gh api repos/o/r/git/refs --method=POST --raw-field=ref=refs/heads/release/dry-run-crate-a-0.1.1 --raw-field=sha=${named}`,
              `gh api repos/o/r/git/refs --method=POST --raw-field=ref=refs/heads/release/dry-run-target-crate-a-0.1.1 --raw-field=sha=${head}`,
            ]);
          },
        }),
        it({
          name: 'names a release branch of the crate that main does not hold, and goes on',
          fn: async () => {
            const { branch, lines } = await prepared({
              rules: [
                {
                  when: 'git/matching-refs/heads/release/crate-a-',
                  answers: [answered([
                    {
                      ref: 'refs/heads/release/crate-a-0.1.0',
                      object: { sha: leftover },
                    },
                    {
                      ref: 'refs/heads/release/crate-a-cli-9.0.0',
                      object: { sha: leftover },
                    },
                  ])],
                },
                {
                  when: `compare/${leftover}...${head}`,
                  answers: [compared({ status: 'diverged' })],
                },
                {
                  when: 'git/ref/heads/release/crate-a-0.1.1',
                  answers: [refAt(named)],
                },
              ],
            });
            expect(branch).toBe('release/crate-a-0.1.1');
            expect(lines.join('\n')).toContain('release/crate-a-0.1.0');
            expect(lines.join('\n')).not.toContain('release/crate-a-cli-9.0.0');
          },
        }),
      ],
    }),
    describe({
      name: assertTagCanBeMade.name,
      children: [
        it({
          name: 'makes a reference at the named commit with the job token and removes it, so a refused tag is learned before the publish',
          fn: async () => {
            const stand = standInRunner([
              {
                when: '--method=DELETE',
                answers: [deleteOfMissingRef, succeeded()],
              },
              {
                when: 'git/refs --method=POST',
                answers: [succeeded()],
              },
            ]);
            const lines: string[] = [];
            await assertTagCanBeMade({
              subject,
              commit: named,
              run: stand.run,
              print: function record(line) {
                lines.push(line);
              },
            });
            expect(lines.join('\n')).toContain('the release tag can be made');
            expect(stand.calls).toEqual([
              'gh api repos/o/r/git/refs/heads/release/tag-check-crate-a-0.1.1 --method=DELETE',
              `gh api repos/o/r/git/refs --method=POST --raw-field=ref=refs/heads/release/tag-check-crate-a-0.1.1 --raw-field=sha=${named}`,
              'gh api repos/o/r/git/refs/heads/release/tag-check-crate-a-0.1.1 --method=DELETE',
            ]);
          },
        }),
        it({
          name: 'asks nothing for a crate without a GitHub release, which gets no tag',
          fn: async () => {
            const stand = standInRunner([]);
            await assertTagCanBeMade({
              subject: {
                ...subject,
                hasGithubRelease: false,
              },
              commit: named,
              run: stand.run,
              print: function ignore() {
                throw new Error('nothing is asked, so nothing is printed');
              },
            });
            expect(stand.calls).toEqual([]);
          },
        }),
        it({
          name: 'refuses a commit where GitHub refuses the job a new reference, and says to release a newer one',
          fn: async () => {
            const stand = standInRunner([
              {
                when: '--method=DELETE',
                answers: [deleteOfMissingRef],
              },
              {
                when: 'git/refs --method=POST',
                answers: [{
                  status: 1,
                  stdout: '',
                  stderr: 'gh: Resource not accessible by integration (HTTP 403)',
                }],
              },
            ]);
            let caught: unknown;
            try {
              await assertTagCanBeMade({
                subject,
                commit: named,
                run: stand.run,
                print: function ignore() {
                  throw new Error('a refused reference prints no success');
                },
              });
            }
            catch (error) {
              caught = error;
            }
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect(String(caught)).toContain('release tag');
            expect(String(caught)).toContain('Release a newer commit');
            expect(String(caught)).not.toContain('dispatch command');
          },
        }),
      ],
    }),
  ],
});
