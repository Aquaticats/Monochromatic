/**
 What became of a round's branch and of its worktree, asked of git: the merge that holds everything the round has, and the tip and the
 uncommitted paths a resume's prompt names.

 A round whose branch was merged and which holds nothing since is done, and starting it again spends a writer on nothing: on
 2026-12-01 a round merged at 11:55:56 whose last run had ended on a pool cut was started again after its merge. A worktree that was
 removed after its run ended is made again by the launcher from the round's branch, so the round is resumed all the same when its
 branch stands; what it had not committed is then gone, and the prompt says so.

 The merge is read by the same words and the same reading a hold on a batch uses (`mergeLogCallOf` and `mergeOfBranch`), so a listing
 and a hold never disagree about what "merged" means.

 @module
 */

import { worktreeOfARound, } from './frames-of-a-round.ts';
import { isThere, } from './newest-finished-run-of-a-name.ts';
import {
  mergeLogCallOf,
  mergeOfBranch,
} from './rounds-that-merged.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 The commit `origin/main` names, which a merged round's branch is counted against.
 */
const INTEGRATION = 'origin/main';

/**
 The words `git status --short` is asked a worktree with, which is how many paths it holds with changes nobody committed.
 */
const STATUS_WORDS: readonly string[] = [
  'status',
  '--short'
];

/**
 The words a worktree is asked for the tip of its branch with.
 */
const TIP_WORDS: readonly string[] = [
  'log',
  '--format=%h',
  '-n',
  '1'
];

/**
 The words a branch is asked for its tip with, when its worktree is gone.
 */
const BRANCH_TIP_WORDS: readonly string[] = [
  'rev-parse',
  '--short',
  '--verify',
  '--quiet',
];

/**
 The words a branch's name is read with, which is the reference git keeps it under.
 */
const BRANCH_REFERENCE_LEAD = 'refs/heads/';

/**
 One round whose branch and worktree are asked of git.
 */
export type RoundWorkRequest = {
  /**
   The repository the round belongs to.
   */
  readonly checkoutFolder: string;

  /**
   How one question of git is asked, which a test replaces.
   */
  readonly git: GitRunner;

  /**
   The round's name.
   */
  readonly name: string;

  /**
   The branch its work is on.
   */
  readonly branch: string;
};

/**
 Where a round's worktree stands and what its branch's tip is, in the words a resume's prompt reads.
 */
export type RoundWork = {
  /**
   How many paths the worktree holds with changes nobody committed, or zero for a worktree that is gone.
   */
  readonly uncommitted: number;

  /**
   What the prompt says of the worktree and the tip.
   */
  readonly said: string;
};

/**
 Keeps the lines of what git printed that hold anything, in the order it printed them.

 @param shown - what the command printed

 @returns its lines, without the empty ones

 @example
 ```ts
 const lines = writtenLinesOf({ shown: 'abc1234\n' },);
 ```
 */
function writtenLinesOf({ shown, }: { readonly shown: string },): readonly string[] {
  return shown.split('\n',)
    .filter(function isWritten(line,) {
      return line.trim() !== '';
    },);
}

/**
 Asks git one question about a round's branch, in the checkout the round belongs to or in the round's own worktree.

 @param request - the folders, the seam and the round

 @param words - the words the question is asked with

 @param folder - the folder the question is asked in, which is the round's checkout unless the round's own worktree is meant

 @returns what it printed

 @example
 ```ts
 const counted = await askedOf({ request, words: ['rev-list', '--count', 'origin/main..feat/a'], });
 ```
 */
async function askedOf({
  request,
  words,
  folder = request.checkoutFolder,
}: {
  readonly request: RoundWorkRequest;
  readonly words: readonly string[];
  readonly folder?: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
}> {
  /**
   What git answered.
   */
  const answered = await request.git({
    folder,
    words,
  },);
  return {
    status: answered.status,
    stdout: answered.stdout,
  };
}

/**
 Reads the merge of a round's branch, and says whether the round holds nothing since that merge.

 @param request - the folders, the seam and the round

 @returns the merge commit's hash when the round holds nothing since it, or nothing at all

 @example
 ```ts
 const { merge } = await mergedWithNothingSince({ checkoutFolder: '/repo', git, name: 'a-round', branch: 'feat/a-round' },);
 ```
 */
export async function mergedWithNothingSince(request: RoundWorkRequest,): Promise<{
  readonly merge?: string
}> {
  /**
   What the log answered about the newest merge of that branch.
   */
  const logged = await askedOf({
    request,
    words: mergeLogCallOf({ branch: request.branch, },)
      .words,
  },);
  if (logged.status !== 0) {
    return {};
  }
  /**
   The merge commit's hash, when a merge names that branch.
   */
  const { merge, } = mergeOfBranch({ logOutput: logged.stdout, },);
  if (merge === undefined) {
    return {};
  }
  /**
   How many commits the branch holds that the integration lacks.
   */
  const counted = await askedOf({
    request,
    words: [
      'rev-list',
      '--count',
      `${INTEGRATION}..${request.branch}`,
    ],
  },);
  if (counted.stdout
    .trim()
    !== '0') {
    return {};
  }
  /**
   Where the round's worktree stands.
   */
  const worktree = worktreeOfARound({
    checkoutFolder: request.checkoutFolder,
    name: request.name,
  },);
  if (!(await isThere(worktree,))) {
    return { merge, };
  }
  /**
   What its worktree holds that nobody committed.
   */
  const status = await askedOf({
    request,
    words: STATUS_WORDS,
    folder: worktree,
  },);
  return (writtenLinesOf({ shown: status.stdout, },)
    .length
    === 0) ? { merge, } : {};
}

/**
 Reads where a round's worktree stands and what its branch's tip is.

 A round whose worktree was removed still stands when its branch does, because the launcher makes the worktree again from the
 branch; a round left with neither is not resumed, since there is nowhere for its work to go.

 @param request - the folders, the seam and the round

 @returns how many paths its worktree holds with changes nobody committed and what the prompt says of both, or nothing when neither
 a worktree nor a branch is left

 @example
 ```ts
 const { work } = await whereTheWorkStands({ checkoutFolder: '/repo', git, name: 'a-round', branch: 'feat/a-round' },);
 ```
 */
export async function whereTheWorkStands(request: RoundWorkRequest,): Promise<{
  readonly work?: RoundWork
}> {
  /**
   Where the round's worktree stands.
   */
  const worktree = worktreeOfARound({
    checkoutFolder: request.checkoutFolder,
    name: request.name,
  },);
  if (!(await isThere(worktree,))) {
    /**
     What git answered about a branch of that name, whose last line is its tip.
     */
    const answered = await askedOf({
      request,
      words: [
        ...BRANCH_TIP_WORDS,
        `${BRANCH_REFERENCE_LEAD}${request.branch}`,
      ],
    },);
    /**
     The lines that answer holds, of which the last is the tip when the branch stands.
     */
    const tips = writtenLinesOf({ shown: answered.stdout, },);
    /**
     The tip, which is the last line a branch's name gives.
     */
    const tip = tips.at(-1,);
    if (tip === undefined) {
      return {};
    }
    return {
      work: {
        uncommitted: 0,
        said: `Your worktree was removed after your run ended, and this run makes it again from your branch, whose tip is the commit \`${tip.trim()}\`: everything you committed is there, and a file you had not committed is not.`,
      },
    };
  }
  /**
   What the worktree holds that nobody committed.
   */
  const status = await askedOf({
    request,
    words: STATUS_WORDS,
    folder: worktree,
  },);
  /**
   How many paths those are.
   */
  const uncommitted = writtenLinesOf({ shown: status.stdout, },)
    .length;
  /**
   What the worktree's own log answered about its tip.
   */
  const logged = await request.git({
    folder: worktree,
    words: TIP_WORDS,
  },);
  return {
    work: {
      uncommitted,
      said: `This session, your worktree and your branch are as you left them: the worktree holds ${String(uncommitted,)} paths with changes you had not committed, and its tip is the commit \`${logged.stdout
        .trim()}\`.`,
    },
  };
}
