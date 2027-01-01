import { spawnSync } from 'node:child_process';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  dispatchEventName,
  failureExitCode,
  manifestFileName,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import { findRepositoryRoot } from './repository-root.ts';
import { verifyReleaseRun } from './release-run-guard.ts';
import {
  answered,
  compared,
  refAt,
  standInRunner,
  type StandInRule,
  succeeded,
} from './stand-in-runner.ts';
import { createStubFixture } from './stub-tools-fixture.ts';

/**
 Made-up object names: the commit named for the release, the bump the release put on it, and the head of main.
 */
const named = 'a'.repeat(40);
const bump = 'b'.repeat(40);
const mainHead = 'c'.repeat(40);

/**
 The reference of the fixture crate's release branch.
 */
const releaseRef = 'refs/heads/release/crate-a-0.1.1';

/**
 The crate directory of the fixture whose bump writes its files.
 */
const entry = {
  crateDirectory: 'package/a',
};

/**
 The repository snapshot whose pin files and lock directories the fixture bump writes.
 */
const repositoryFiles = {
  filesOf: function filesOf() {
    return {
      pinFiles: ['package/pin/Cargo.toml'],
      lockDirectories: ['package/a.fuzz'],
    };
  },
};

/**
 What `git rev-list --parents` and `git diff --name-only -z` print for the run's commit, and what GitHub answers about
 main and the branch, when the run is on the named commit plus the bump and nothing else.
 */
const sound: readonly StandInRule[] = [
  {
    when: 'git rev-list',
    answers: [succeeded(`${bump} ${named}\n`)],
  },
  {
    when: 'git diff',
    answers: [succeeded('package/a/Cargo.toml\0package/a/Cargo.lock\0package/pin/Cargo.toml\0package/a.fuzz/Cargo.lock\0')],
  },
  {
    when: 'git/ref/heads/main',
    answers: [refAt(mainHead)],
  },
  {
    when: `compare/${named}...${mainHead}`,
    answers: [
      compared({
        status: 'ahead',
        files: [
          'package/a/src/lib.rs',
          'package/a/Cargo.toml',
        ],
      }),
    ],
  },
  {
    when: 'git/ref/heads/release/',
    answers: [refAt(bump)],
  },
];

/**
 What a test changes about the run.
 */
type Run = {
  readonly ref?: string;
  readonly releaseCommit?: string;
  readonly rehearsal?: boolean;
  readonly crate?: string;
  readonly version?: string;
  readonly rules?: readonly StandInRule[];
};

/**
 Run the guard.

 @param over - what differs from a sound run of the release branch

 @returns the calls and the printed lines
 */
async function guard(over: Run = {}): Promise<{
  readonly calls: readonly string[];
  readonly lines: readonly string[];
}> {
  const stand = standInRunner([
    ...(over.rules ?? []),
    ...sound,
  ]);
  const lines: string[] = [];
  await verifyReleaseRun({
    releaseRun: {
      root: '/work',
      repo: 'o/r',
      ref: over.ref ?? releaseRef,
      headCommit: bump,
      releaseCommit: over.releaseCommit ?? bump,
      rehearsal: over.rehearsal ?? false,
      crate: over.crate ?? 'crate-a',
      entry,
      repositoryFiles,
      readVersion: async () => over.version ?? '0.1.1',
      defaultBranch: 'main',
    },
    run: stand.run,
    print: function record(line) {
      lines.push(line);
    },
  });
  return {
    calls: stand.calls,
    lines,
  };
}

/**
 Run the guard and hand back its refusal.

 @param over - what differs from a sound run

 @returns the message of the refusal
 */
async function refusalOf(over: Run): Promise<string> {
  try {
    await guard(over);
  }
  catch (error) {
    expect(error).toBeInstanceOf(CrateReleaseError);
    return (error as Error).message;
  }
  throw new Error('nothing was refused');
}

/**
 Repository root, found from this package like the detect program's test does.
 */
const root = findRepositoryRoot({
  startDirectory: import.meta.dirname,
  exists: existsSync,
});

await describe({
  name: '',
  children: [
    describe({
      name: verifyReleaseRun.name,
      children: [
        it({
          name: 'passes a run on the default branch that names no release commit, and asks nothing',
          fn: async () => {
            const { calls } = await guard({
              ref: 'refs/heads/main',
              releaseCommit: '',
            });
            expect(calls).toEqual([]);
          },
        }),
        it({
          name: 'refuses a run that names another commit than the one it is built from, on any branch',
          fn: async () => {
            const message = await refusalOf({
              ref: 'refs/heads/main',
              releaseCommit: named,
            });
            expect(message).toContain(named);
          },
        }),
        it({
          name: 'passes a run on the release branch that is the named commit plus the bump, although main moved in the crate since',
          fn: async () => {
            const { lines } = await guard();
            expect(lines.join('\n')).toContain(`the named commit ${named} plus the bump ${bump}`);
          },
        }),
        it({
          name: 'refuses a run on a release branch that names no release commit',
          fn: async () => {
            expect(await refusalOf({ releaseCommit: '' })).toContain('release-commit');
          },
        }),
        it({
          name: 'refuses a run whose commit is not the release commit, such as one with a commit added to the branch',
          fn: async () => {
            expect(await refusalOf({ releaseCommit: named })).toContain(bump);
          },
        }),
        ...([
          ['of another version', { version: '0.1.2' }],
          ['of another crate', { crate: 'crate-b' }],
          ['of a dry run', { ref: 'refs/heads/release/dry-run-crate-a-0.1.1' }],
        ] as const).map(function otherBranch([what, over]) {
          return it({
            name: `refuses to publish from a branch ${what}`,
            fn: async () => {
              expect(await refusalOf(over)).toContain('release/');
            },
          });
        }),
        it({
          name: 'accepts the branch of a dry run in a dry run',
          fn: async () => {
            await guard({
              ref: 'refs/heads/release/dry-run-crate-a-0.1.1',
              rehearsal: true,
            });
          },
        }),
        it({
          name: 'refuses a commit with more than one parent',
          fn: async () => {
            const message = await refusalOf({
              rules: [{
                when: 'git rev-list',
                answers: [succeeded(`${bump} ${named} ${mainHead}\n`)],
              }],
            });
            expect(message).toContain('one parent');
          },
        }),
        ...['behind', 'diverged'].map(function parentNotOnMain(status) {
          return it({
            name: `refuses a bump whose parent main does not hold: main is ${status} of it`,
            fn: async () => {
              const message = await refusalOf({
                rules: [{
                  when: 'compare/',
                  answers: [compared({ status })],
                }],
              });
              expect(message).toContain(`${named} is not on main`);
            },
          });
        }),
        it({
          name: 'says of a dry run that main does not hold the parent, and goes on',
          fn: async () => {
            const { lines } = await guard({
              ref: 'refs/heads/release/dry-run-crate-a-0.1.1',
              rehearsal: true,
              rules: [{
                when: 'compare/',
                answers: [compared({ status: 'diverged' })],
              }],
            });
            expect(lines.join('\n')).toContain('main does not hold');
          },
        }),
        it({
          name: 'refuses a commit that changes a file a bump does not write, and names it',
          fn: async () => {
            const message = await refusalOf({
              rules: [{
                when: 'git diff',
                answers: [succeeded('package/a/Cargo.toml\0package/a/src/lib.rs\0')],
              }],
            });
            expect(message).toContain('package/a/src/lib.rs');
            expect(message).not.toContain('package/a/Cargo.toml,');
          },
        }),
        it({
          name: 'refuses when the release branch moved on from the commit this run is built from',
          fn: async () => {
            const message = await refusalOf({
              rules: [{
                when: 'git/ref/heads/release/',
                answers: [refAt(mainHead)],
              }],
            });
            expect(message).toContain(mainHead);
          },
        }),
      ],
    }),
    describe({
      name: 'the detect program',
      children: [
        it({
          name: 'refuses a run on a release branch without a release commit before it writes any output',
          fn: async () => {
            await using fixture = await createStubFixture();
            await fixture.write({
              path: 'detect-output',
              text: '',
            });
            await fixture.write({
              path: `package/cargo-shadow/cli/${manifestFileName}`,
              text: '[package]\nname = "x"\nversion = "0.1.0"\n',
            });
            const finished = spawnSync(process.execPath, [
              resolve(root, 'package/crate-release/cli/bin/detect-publish-state.ts'),
            ], {
              cwd: fixture.directory,
              env: {
                ...fixture.environment(),
                EVENT_NAME: dispatchEventName,
                BEFORE_SHA: '',
                INPUT_CRATE: 'monochromatic-cargo-shadow',
                GITHUB_OUTPUT: `${fixture.directory}/detect-output`,
                GITHUB_REF: 'refs/heads/release/monochromatic-cargo-shadow-0.1.0',
                GITHUB_SHA: bump,
                RELEASE_COMMIT: '',
                GITHUB_REPOSITORY: 'o/r',
                DEFAULT_BRANCH: 'main',
              },
              encoding: 'utf8',
              timeout: 60_000,
            });
            expect(finished.status).toBe(failureExitCode);
            expect(finished.stderr).toContain('release-commit');
            expect(await fixture.read('detect-output')).toBe('');
          },
        }),
      ],
    }),
  ],
},);
