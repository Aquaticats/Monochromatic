import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { CrateReleaseError } from './error.ts';
import {
  createBranch,
  deleteBranch,
} from './release-refs.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';

/**
 The branch the fixture makes and deletes.
 */
const branch = 'release/a-1.0.0';

/**
 The commit the fixture branch points at.
 */
const commit = 'a'.repeat(40);

/**
 A failed GitHub call whose answer was lost before an HTTP response arrived.
 */
const lostAnswer: ProgramResult = {
  status: 1,
  stdout: '',
  stderr: 'Post "https://api.github.com/graphql": dial tcp 140.82.121.4:443: i/o timeout',
};

/**
 Run one branch operation that must throw, handing back what it threw and every call it made.

 @param action - branch operation under test

 @returns the thrown error and the calls
 */
async function thrownByBranchCall(action: (run: (call: ProgramCall) => Promise<ProgramResult>) => Promise<void>): Promise<{
  readonly error: unknown;
  readonly calls: readonly ProgramCall[];
}> {
  const calls: ProgramCall[] = [];
  try {
    await action(async function run(call) {
      calls.push(call);
      return lostAnswer;
    });
  }
  catch (error) {
    return {
      error,
      calls,
    };
  }
  throw new Error('nothing was refused');
}

await describe({
  name: '',
  children: [
    describe({
      name: createBranch.name,
      children: [
        it({
          name: 'says the branch cannot be told when the POST answer is lost, and sends the POST once',
          fn: async () => {
            const {
              error,
              calls,
            } = await thrownByBranchCall(async function create(run) {
              await createBranch({
                access: {
                  root: '/repo',
                  repo: 'o/r',
                  run,
                },
                branch,
                commit,
              });
            });
            expect(error).toBeInstanceOf(CrateReleaseError);
            expect(String(error)).toContain('unknown');
            expect(String(error)).not.toContain('could not be made');
            expect(calls.filter(function isPost(call) {
              return call.args.includes('--method=POST');
            })).toHaveLength(1);
          },
        }),
      ],
    }),
    describe({
      name: deleteBranch.name,
      children: [
        it({
          name: 'says whether the branch was deleted is unknown when the DELETE answer is lost, and sends the DELETE once',
          fn: async () => {
            const {
              error,
              calls,
            } = await thrownByBranchCall(async function remove(run) {
              await deleteBranch({
                access: {
                  root: '/repo',
                  repo: 'o/r',
                  run,
                },
                branch,
              });
            });
            expect(error).toBeInstanceOf(CrateReleaseError);
            expect(String(error)).toContain('unknown');
            expect(String(error)).not.toContain('could not be deleted');
            expect(calls.filter(function isDelete(call) {
              return call.args.includes('--method=DELETE');
            })).toHaveLength(1);
          },
        }),
      ],
    }),
  ],
});
