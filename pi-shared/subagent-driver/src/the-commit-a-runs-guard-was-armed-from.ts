/**
 The commit a run's guard was copied from, and the folder git has to be asked about it from.

 A checkout is found by walking up to the folder a checkout marks, because this repository's Git wrapper refuses every command whose
 working folder is not the root of the checkout (`require-root`), and the guard's files sit in a package folder inside it
 (`checkout-of-a-command.ts` says the same of every command of this package). A worktree answers its own commit, which is the commit of
 the files that were copied.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  CheckoutNotFoundError,
  checkoutAndWorktreeOf,
} from './checkout-of-a-command.ts';
import { gitRunnerOf, } from './git-command.ts';
import { runCommandWithChildProcess, } from './run-command.ts';
import type { TheCommitAGuardsCopyWasMadeFrom, } from './copying-a-runs-own-guard.ts';

//region Types

/**
 Where git is asked for a commit, or why it cannot be asked.
 */
type AWhereGitIsAsked =
  | { readonly checkout: string; }
    | { readonly unknown: string; };

//endregion Types

//region The commit

/**
 Reads the commit of the checkout or worktree a folder is in.

 A checkout that has uncommitted changes is not the commit it names, and this says so rather than letting a reader believe the copy is
 that commit's code: what a run executes is the files as they were, which the digests beside this record name exactly.

 @param folder - the folder the guard's files were read from

 @returns the commit, or why git could not answer

 @example
 ```ts
 const madeFrom = await commitOfTheFolder({ folder: '/repo/package/pi-shared/subagent-driver/src' });
 ```
 */
export async function commitOfTheFolder({ folder, }: { readonly folder: string },): Promise<TheCommitAGuardsCopyWasMadeFrom> {
  /**
   The checkout or worktree the guard's files sit in, or why no commit can be named for them.
   */
  const inCheckout = await checkoutAbove({ folder, },);
  if ('unknown' in inCheckout) {
    return inCheckout;
  }
  /**
   How git answers a commit's id.
   */
  const answered = await gitRunnerOf({ run: runCommandWithChildProcess, },)({
    words: [
      'rev-parse',
      'HEAD',
    ],
    folder: inCheckout.checkout,
  },);
  if (answered.status !== 0) {
    return {
      unknown: `git rev-parse HEAD answered ${String(answered.status,)} in ${inCheckout.checkout}: ${whatGitSaid({ answered, })}`,
    };
  }
  /**
   The commit git named.
   */
  const commit = answered.stdout
    .trim();
  return { commit, };
}

/**
 Says what a git that did not answer cleanly said.

 @param answered - what the git runner answered

 @returns the first of its three channels that says anything, or the word that none does

 @example
 ```ts
 const said = whatGitSaid({ answered: { status: 128, stdout: '', stderr: 'fatal: not a repository', }, });
 ```
 */
export function whatGitSaid({ answered, }: {
  readonly answered: {
    readonly stdout: string;
    readonly stderr: string;
    readonly problem?: string;
  };
},): string {
  /**
   Every word git answered with, in the order a reader wants them, each with its edges trimmed.
   */
  const words = [
    answered.stderr
      .trim(),
    answered.stdout
      .trim(),
    answered.problem,
  ];
  /**
   The first of those words that says anything, or nothing when none does.
   */
  const said = words.find(function oneThatSaysSomething(one,) {
    return (one !== undefined) && (one !== '');
  },);
  return said ?? 'no words at all';
}

//endregion The commit

//region Finding the checkout

/**
 Finds the checkout or worktree a folder is in.

 The folder git has to be asked from is the one a checkout marks, and not the repository a worktree belongs to.

 @param folder - the folder the guard's files were read from

 @returns the folder to ask git from, or why no commit can be named

 @example
 ```ts
 const inCheckout = await checkoutAbove({ folder: '/repo/package/pi-shared/subagent-driver/src' });
 ```
 */
async function checkoutAbove({ folder, }: { readonly folder: string },): Promise<AWhereGitIsAsked> {
  try {
    /**
     The folder a checkout marks, and the worktree it marks when the folder is one.
     */
    const marked = await checkoutAndWorktreeOf({ from: folder, },);
    return { checkout: marked.worktree ?? marked.checkoutFolder, };
  }
  catch (error) {
    // A folder no checkout holds is a copy no commit can be named for, which is what the record says.
    if (error instanceof CheckoutNotFoundError) {
      return {
        unknown: `no checkout marks any folder above ${folder}, so no commit can be named for the guard copied from it (${caughtValueText(error,)})`,
      };
    }
    throw error;
  }
}

//endregion Finding the checkout
