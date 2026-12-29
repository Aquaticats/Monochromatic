/**
 The runs a `wait-for-a-github-run --commit` wait follows: checks in the local repository whether a run's commit is, or
 contains, the asked commit, and names each cancelled covering run that the next covering run replaced.

 @module
 */

import { cwd, } from 'node:process';
import { gitRunnerOf, } from './git-command.ts';
import {
  type GithubRunsList,
  githubRunFieldsOfLine,
  githubRunStateOfLine,
} from './github-runs-list.ts';
import { runCommandWithChildProcess, } from './run-command.ts';

/**
 The workflow a commit wait follows when the caller names another none.
 */
export const DEFAULT_COMMIT_WAIT_WORKFLOW = 'push-checks';

/**
 The branch a commit wait follows when the caller names another none.
 */
export const DEFAULT_COMMIT_WAIT_BRANCH = 'main';

/**
 The fewest characters a short commit hash has.
 */
const MINIMUM_COMMIT_HASH_CHARACTERS = 4;

/**
 The most characters a full commit hash has.
 */
const MAXIMUM_COMMIT_HASH_CHARACTERS = 64;

/**
 The characters a hexadecimal commit hash holds.
 */
const HEXADECIMAL_DIGITS = '0123456789abcdefABCDEF';

/**
 How this wait asks the standing Git about commits in the local repository.
 */
const localGit = gitRunnerOf({ run: runCommandWithChildProcess, },);

/**
 One covering run the local repository confirmed contains the asked commit.
 */
export type CoveringRun = {
  /**
   The run's number.
   */
  readonly id: number;

  /**
   The run's line from the shared list.
   */
  readonly line: string;
};

/**
 What one commit wait holds between its looks at the shared list.
 */
export type CommitWaitState = {
  /**
   The relation of each run commit to the asked commit, cached after the first git answer.
   */
  readonly coveringRelations: Map<string, 'contains' | 'doesNotContain'>;

  /**
   The run commits whose local absence was already named.
   */
  readonly notedUnknownRunCommits: Set<string>;

  /**
   The replacement pairs already named.
   */
  readonly notedReplacements: Set<string>;

  /**
   The last cancelled covering run seen, which the deadline names when no later run followed it.
   */
  lastCancelled?: CoveringRun;
};

/**
 What one look at the shared list found for a commit wait.
 */
export type CoveringLook = {
  /**
   The first covering run that is not cancelled, when one was found.
   */
  readonly chosen?: CoveringRun;

  /**
   The lines to print on standard error for replacements and run commits the local repository does not know.
   */
  readonly notices: readonly string[];
};

/**
 Makes the state a commit wait carries between its looks at the shared list.

 @returns empty caches and no cancelled run seen yet

 @example
 ```ts
 const state = commitWaitStateOf();
 ```
 */
export function commitWaitStateOf(): CommitWaitState {
  return {
    coveringRelations: new Map(),
    notedUnknownRunCommits: new Set(),
    notedReplacements: new Set(),
  };
}

/**
 Says whether text is a full or short hexadecimal commit hash.

 @param text - the commit text the caller wrote

 @returns whether the text has a commit hash's length and hexadecimal digits

 @example
 ```ts
 const valid = isCommitHashTextOf({ text: 'f7e48b83afb', });
 ```
 */
export function isCommitHashTextOf({ text, }: { readonly text: string },): boolean {
  if ((text.length < MINIMUM_COMMIT_HASH_CHARACTERS)
    || (text.length > MAXIMUM_COMMIT_HASH_CHARACTERS)) {
    return false;
  }
  for (const character of text) {
    if (!HEXADECIMAL_DIGITS.includes(character,)) return false;
  }
  return true;
}

/**
 Resolves the asked commit to its full hash in the local repository.

 @param commit - the commit as the caller wrote it, full or short

 @returns its full hash, or empty text when the local repository does not know it

 @example
 ```ts
 const hash = await resolvedCommitHashOf({ commit: 'f7e48b83afb', });
 ```
 */
export async function resolvedCommitHashOf({ commit, }: { readonly commit: string },): Promise<string> {
  /**
   What git answered for the commit's own object.
   */
  const answered = await localGit({
    words: [
      'rev-parse',
      '--verify',
      `${commit}^{commit}`,
    ],
    folder: cwd(),
  },);
  if (answered.status !== 0) return '';
  return answered.stdout
    .trim();
}

/**
 Says whether one commit contains another in the local repository.

 @param askedHash - the full hash of the asked commit

 @param runCommit - the run's commit as the shared list keeps it

 @returns whether the run commit contains the asked one, or that the local repository does not know the run commit

 @example
 ```ts
 const relation = await commitContainsRelationOf({ askedHash: 'f7e48b83afb000000000000000000000000000000', runCommit: 'f7e48b83afb', });
 ```
 */
async function commitContainsRelationOf({
  askedHash,
  runCommit,
}: {
  readonly askedHash: string;
  readonly runCommit: string;
},): Promise<'contains' | 'doesNotContain' | 'unknown'> {
  /**
   What git answered about the asked commit being an ancestor of the run commit.
   */
  const answered = await localGit({
    words: [
      'merge-base',
      '--is-ancestor',
      askedHash,
      runCommit,
    ],
    folder: cwd(),
  },);
  if (answered.status === 0) return 'contains';
  if (answered.status === 1) return 'doesNotContain';
  return 'unknown';
}

/**
 Reads the covering runs of a commit wait from the shared list, oldest first, and names each replacement of a cancelled
 covering run by the next covering run.

 @param list - the shared list as it stands

 @param askedHash - the full hash of the asked commit

 @param commitText - the asked commit as the caller wrote it, for the unknown commit notice

 @param workflow - the workflow whose runs the wait follows

 @param branch - the branch whose runs the wait follows

 @param state - the caches and last cancelled run carried between looks

 @returns the chosen covering run and the notices this look produced

 @example
 ```ts
 const look = await coveringRunsOfList({ list, askedHash, commitText: 'f7e48b83afb', workflow: 'push-checks', branch: 'main', state, });
 ```
 */
export async function coveringRunsOfList({
  list,
  askedHash,
  commitText,
  workflow,
  branch,
  state,
}: {
  readonly list: GithubRunsList;
  readonly askedHash: string;
  readonly commitText: string;
  readonly workflow: string;
  readonly branch: string;
  readonly state: CommitWaitState;
},): Promise<CoveringLook> {
  /**
   The runs of the asked workflow and branch whose commit is, or contains, the asked commit.
   */
  const covering: CoveringRun[] = [];
  /**
   The notices this look produced.
   */
  const notices: string[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- one git question at a time keeps a look with many listed runs from
     starting many git processes at once, and each answer is cached for the wait. See doc/lint/sequential-awaits.md. */
  for (const [id, line,] of list.runs) {
    /**
     The run's fields as its list line holds them.
     */
    const fields = githubRunFieldsOfLine({ line, },);
    if (fields.workflow !== workflow) continue;
    if (fields.branch !== branch) continue;
    // A run started by hand can hold a single check, so only the run of a push stands for its commit.
    if (fields.event !== 'push') continue;
    if (fields.commit === '') continue;
    /**
     Whether this run's commit is the asked commit itself.
     */
    const sameCommit = askedHash.startsWith(fields.commit,);
    /**
     This run commit's relation to the asked commit, read from the cache or from git.
     */
    const cachedRelation = sameCommit
      ? 'contains'
      : state.coveringRelations
        .get(fields.commit,);
    if (cachedRelation === undefined) {
      /**
       The git answer about this run's commit.
       */
      const answered = await commitContainsRelationOf({
        askedHash,
        runCommit: fields.commit,
      },);
      if (answered === 'unknown') {
        /**
         Whether the local absence of this run commit was already named.
         */
        const notedUnknown = state.notedUnknownRunCommits
          .has(fields.commit,);
        if (!notedUnknown) {
          state.notedUnknownRunCommits
            .add(fields.commit,);
          notices.push(`the local repository does not know commit ${fields.commit} of run ${String(id,)} yet, so this wait cannot tell whether it contains commit ${commitText}; \`git fetch\` brings it`,);
        }
        continue;
      }
      state.coveringRelations
        .set(
        fields.commit,
        answered,
        );
      if (answered === 'contains') {
        covering.push({
          id,
          line,
        },);
      }
      continue;
    }
    if (cachedRelation === 'contains') {
      covering.push({
        id,
        line,
      },);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  covering.sort(function oldestFirst(
    left,
    right,
  ) {
    return left.id - right.id;
  },);
  /**
   Where the first covering run that is not cancelled stands, or minus one when every covering run was cancelled.
   */
  const chosenIndex = covering.findIndex(function notCancelled(candidate,) {
    /**
     The candidate's own status and conclusion.
     */
    const runState = githubRunStateOfLine({ line: candidate.line, },);
    return !((runState.status === 'completed') && (runState.conclusion === 'cancelled'));
  },);
  /**
   The covering runs up to the chosen one, or every covering run when none was chosen.
   */
  const considered = (chosenIndex === (-1))
    ? covering
    : covering.slice(
      0,
      chosenIndex + 1,
    );
  for (const [index, candidate,] of considered.entries()) {
    /**
     The candidate's own status and conclusion.
     */
    const runState = githubRunStateOfLine({ line: candidate.line, },);
    if ((runState.status !== 'completed') || (runState.conclusion !== 'cancelled')) continue;
    state.lastCancelled = candidate;
    /**
     The next covering run, which a newer push started in place of this cancelled one.
     */
    const next = considered[index + 1];
    if (next === undefined) continue;
    /**
     This replacement pair's key, so it is said once.
     */
    const key = `${String(candidate.id,)}->${String(next.id,)}`;
    /**
     Whether this replacement pair was already named.
     */
    const notedReplacement = state.notedReplacements
      .has(key,);
    if (!notedReplacement) {
      state.notedReplacements
        .add(key,);
      notices.push(`run ${String(candidate.id,)} was replaced by run ${String(next.id,)}`,);
    }
  }
  /**
   The chosen covering run, when one was found.
   */
  const chosen = covering[chosenIndex];
  return {
    ...((chosen === undefined) ? {} : { chosen, }),
    notices,
  };
}
