import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  commitType,
  failureExitCode,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import captured from './fixture/gh-answers-about-release-branches.json' with { type: 'json' };
import type { PushOptions } from './push-options.ts';
import {
  headParentsArguments,
  headPathsArguments,
  headSubjectArguments,
  pushRelease,
  requestFileName,
} from './push-run.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import { succeeded } from './stand-in-runner.ts';

/**
 Options of the fixture push, to a release branch.
 */
const options: PushOptions = {
  root: '/work',
  repo: 'Aquaticats/Monochromatic',
  branch: 'release/crate-a-0.1.1',
  scratchDirectory: '/runner/temp',
};

/**
 Made-up object names: the commit named for the release, which was checked out, and the local release commit on it.
 */
const named = 'a'.repeat(40);
const bump = 'b'.repeat(40);

/**
 The subject the release commit carries, built the way a release builds it.
 */
const headline = `${commitType}(a): release 0.1.1: n`;

/**
 The files the release commit changes.
 */
const commitPaths = [
  'package/a/Cargo.toml',
  'package/a/Cargo.lock',
  'package/pin/Cargo.toml',
];

/**
 The answer of the commit mutation when the commit was created.
 */
const created = succeeded(JSON.stringify({
  data: {
    createCommitOnBranch: {
      commit: {
        oid: 'cccc',
        url: 'https://github.com/o/r/commit/cccc',
      },
    },
  },
}));

/**
 What `gh api graphql` left behind when the branch was not at the expected head, as GitHub answered it on a throwaway
 branch (`fixture/gh-answers-about-release-branches.json`).
 */
const stale: ProgramResult = {
  status: 1,
  stdout: JSON.stringify(captured.staleHead),
  stderr: 'gh: Expected branch to point to another commit',
};

/**
 What a run left behind, for assertions.
 */
type Recording = {
  readonly status: number;
  readonly calls: readonly ProgramCall[];
  readonly printed: readonly string[];
  readonly reads: readonly string[];
  readonly recorded: readonly string[];
  readonly sends: readonly {
    readonly branch: {
      readonly repositoryNameWithOwner: string;
      readonly branchName: string;
    };
    readonly expectedHeadOid: string;
    readonly message: { readonly headline: string };
    readonly fileChanges: { readonly additions: readonly { readonly path: string; readonly contents: string }[] };
  }[];
};

/**
 Canned answers of the fake world around the push.
 */
type World = {
  readonly commitAnswer?: ProgramResult;
  readonly parents?: ProgramResult;
  readonly changedFiles?: ProgramResult;
  readonly pushOptions?: PushOptions;
};

/**
 Run a push against a fake world.

 @param world - canned answers

 @returns the recorded calls, sends and printed lines
 */
async function record(world: World = {}): Promise<Recording> {
  const calls: ProgramCall[] = [];
  const written: { path: string; text: string }[] = [];
  const printed: string[] = [];
  const reads: string[] = [];
  const recorded: string[] = [];
  const status = await pushRelease({
    options: world.pushOptions ?? options,
    run: async function run(call) {
      calls.push(call);
      const [first = ''] = call.args;
      if (call.program === 'git') {
        if (first === headParentsArguments[0])
          return world.parents ?? succeeded(`${bump} ${named}\n`);
        if (first === headSubjectArguments[0])
          return succeeded(`${headline}\n`);
        if (first === headPathsArguments[0])
          return world.changedFiles ?? succeeded(`${commitPaths.join('\0')}\0`);
      }
      if ((call.program === 'gh') && (call.args[1] === 'graphql'))
        return world.commitAnswer ?? created;
      throw new Error(`the push started something it should not: ${call.program} ${call.args.join(' ')}`);
    },
    readBytes: async function readBytes(path) {
      reads.push(path);
      return new TextEncoder().encode(`contents of ${path}`);
    },
    writeText: async function writeText(file) {
      written.push(file);
    },
    print: function print(line) {
      printed.push(line);
    },
    recordCommit: async function recordCommit({ oid }) {
      recorded.push(oid);
    },
  });
  return {
    status,
    calls,
    printed,
    reads,
    recorded,
    sends: written
      .filter(function isRequest(file) {
        return file.path === `/runner/temp/${requestFileName}`;
      })
      .map(function inputOf(file) {
        return (JSON.parse(file.text) as { variables: { input: Recording['sends'][number] } }).variables.input;
      }),
  };
}

/**
 Run a push that must throw and return what it threw.

 @param world - canned answers

 @returns the thrown value
 */
async function thrownBy(world: World): Promise<unknown> {
  try {
    await record(world);
  }
  catch (error) {
    return error;
  }
  return undefined;
}

await describe({
  name: '',
  children: [
    describe({
      name: pushRelease.name,
      children: [
        it({
          name: 'sends the bump once to the release branch, on the commit that was checked out',
          fn: async () => {
            const result = await record();
            expect(result.status).toBe(0);
            expect(result.sends).toHaveLength(1);
            expect(result.sends[0]?.branch).toEqual({
              repositoryNameWithOwner: 'Aquaticats/Monochromatic',
              branchName: 'release/crate-a-0.1.1',
            });
            expect(result.sends[0]?.expectedHeadOid).toBe(named);
            expect(result.sends[0]?.message).toEqual({ headline });
            expect(result.printed.at(-1)).toBe('PUSHED cccc https://github.com/o/r/commit/cccc');
          },
        }),
        it({
          name: 'asks nothing about the default branch, so what it holds meanwhile changes nothing',
          fn: async () => {
            const result = await record();
            expect(result.calls.filter(function isGh(call) {
              return call.program === 'gh';
            })).toHaveLength(1);
            expect(result.calls.filter(function isCargo(call) {
              return call.program === 'cargo';
            })).toEqual([]);
          },
        }),
        it({
          name: 'sends the whole contents of the files the release commit changes, read once',
          fn: async () => {
            const result = await record();
            const additions = result.sends[0]?.fileChanges.additions ?? [];
            expect(additions.map(function pathOf(addition) {
              return addition.path;
            })).toEqual(commitPaths);
            expect(additions.map(function textOf(addition) {
              return Buffer.from(addition.contents, 'base64').toString('utf8');
            })).toEqual(commitPaths.map(function contentsOf(path) {
              return `contents of /work/${path}`;
            }));
            expect(result.reads).toHaveLength(commitPaths.length);
          },
        }),
        it({
          name: 'records the created commit, so the workflow can hand it to the publish run',
          fn: async () => {
            const result = await record();
            expect(result.recorded).toEqual(['cccc']);
          },
        }),
        it({
          name: 'sends nothing again when something else wrote to the release branch, and records nothing',
          fn: async () => {
            const result = await record({ commitAnswer: stale });
            expect(result.status).toBe(failureExitCode);
            expect(result.sends).toHaveLength(1);
            expect(result.recorded).toEqual([]);
            expect(result.printed.join('\n')).toContain(`release/crate-a-0.1.1 is no longer at ${named}`);
          },
        }),
        it({
          name: 'reports any other refusal with what GitHub said',
          fn: async () => {
            const result = await record({
              commitAnswer: {
                status: 1,
                stdout: JSON.stringify({ errors: [{ message: 'Resource not accessible by integration' }] }),
                stderr: 'gh: Resource not accessible',
              },
            });
            expect(result.status).toBe(failureExitCode);
            expect(result.printed.join('\n')).toContain('Resource not accessible by integration');
            expect(result.recorded).toEqual([]);
          },
        }),
        it({
          name: 'refuses a head commit that is not a single-parent commit',
          fn: async () => {
            const caught = await thrownBy({ parents: succeeded(`${bump} ${named} ${named}\n`) });
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect((caught as Error).message).toContain('exactly one parent');
          },
        }),
        it({
          name: 'refuses a head commit that changes no file',
          fn: async () => {
            const caught = await thrownBy({ changedFiles: succeeded('') });
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect((caught as Error).message).toContain('changes no file');
          },
        }),
        it({
          name: 'names the git call that failed',
          fn: async () => {
            const caught = await thrownBy({
              parents: {
                status: 128,
                stdout: '',
                stderr: 'fatal: bad revision',
              },
            });
            expect(caught).toBeInstanceOf(CrateReleaseError);
            expect((caught as Error).message).toContain('fatal: bad revision');
          },
        }),
      ],
    }),
  ],
},);
