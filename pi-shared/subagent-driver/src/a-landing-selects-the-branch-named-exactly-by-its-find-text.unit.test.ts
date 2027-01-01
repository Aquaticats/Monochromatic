/**
 The branch a landing selects from its `find` text: a local branch whose name equals the text is selected even while longer
 branch names also hold it, one holder is selected, and a text no branch equals that several branches hold is refused with both
 names and the missing exact match.

 The stand-in Git lists local branch names and touches no repository.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  BranchSelectionError,
  branchNamedBy,
  type GitRunner,
} from '../dist/final/node/index.mjs';

/**
 A Git runner whose `for-each-ref` lists the local branches the test names.

 @param branches - the local branches, in the order Git lists them

 @returns a runner answering the listing and refusing anything else

 @example
 ```ts
 const git = gitListingBranches(['main', 'feat/x',]);
 ```
 */
function gitListingBranches(branches: readonly string[]): GitRunner {
  return async function answered(request,) {
    if (request.words[0] !== 'for-each-ref') {
      return {
        status: 1,
        stdout: '',
        stderr: `a test's git answers no ${request.words.join(' ',)}`,
      };
    }
    return {
      status: 0,
      stdout: branches.map(function lineOf(branch,) {
        return `${branch}\n`;
      },).join(''),
      stderr: '',
    };
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: branchNamedBy.name,
      children: [
        it({
          name: 'selects the branch whose name equals find while longer branch names also hold it',
          fn: async () => {
            /**
             The branch the landing was meant to merge, which two trial branches also carry in their names.
             */
            const exact = 'docs/google-cloud-in-place-of-beam-studied';
            const branch = await branchNamedBy({
              git: gitListingBranches([
                exact,
                `${exact}-muse-trial`,
                `${exact}-vercel-ember-trial`,
              ],),
              checkoutFolder: '/repo',
              find: exact,
            },);
            expect(branch,).toBe(exact,);
          },
        },),
        it({
          name: 'refuses a text no branch equals when two longer names hold it, naming both and the missing exact name',
          fn: async () => {
            /**
             The text both trial branches hold.
             */
            const find = 'docs/google-cloud-in-place-of-beam-studied';
            const trialBranches = [
              `${find}-muse-trial`,
              `${find}-vercel-ember-trial`,
            ];
            let caught: unknown;
            try {
              await branchNamedBy({
                git: gitListingBranches(trialBranches,),
                checkoutFolder: '/repo',
                find,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(BranchSelectionError,);
            /**
             The refusal's message.
             */
            const { message, } = caught as Error;
            expect(message,).toContain(`none is named exactly "${find}"`,);
            expect(message,).toContain(trialBranches[0],);
            expect(message,).toContain(trialBranches[1],);
          },
        },),
        it({
          name: 'selects the one branch whose name holds find when no branch equals it',
          fn: async () => {
            const branch = await branchNamedBy({
              git: gitListingBranches(['main', 'fix/only-holder',],),
              checkoutFolder: '/repo',
              find: 'only-holder',
            },);
            expect(branch,).toBe('fix/only-holder',);
          },
        },),
        it({
          name: 'refuses a text no local branch holds',
          fn: async () => {
            let caught: unknown;
            try {
              await branchNamedBy({
                git: gitListingBranches(['main', 'feat/other',],),
                checkoutFolder: '/repo',
                find: 'missing-branch',
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(BranchSelectionError,);
            const { message, } = caught as Error;
            expect(message,).toContain('named 0 local branches',);
          },
        },),
      ],
    },),
  ],
},);
