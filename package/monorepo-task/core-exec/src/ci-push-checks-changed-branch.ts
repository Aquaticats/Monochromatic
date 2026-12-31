/**
 The word `changed` in a manual run's packages input: the changed paths between the merge base with `main` and the
 branch's head, which the plan then selects exactly as a push selects.

 The branch wants its own changes tested, so the check chooser reads no recorded pass for it: a push to `main` would
 skip what it already passed, and a record made on `main` anchors a range that holds `main`'s changes too, or none at
 all when the branch is behind the recorded commit. The merge base is the only anchor that covers this branch's changes
 alone.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { isCiPath, } from './ci-repository-paths.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import {
  changedPathsOf,
  commitOf,
  gitRead,
  isShallowRepository,
  mergeBaseOf,
} from './ci-push-checks-git.ts';
import type {
  ChangedPaths,
  ProgramRunner,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The one word that asks a manual run to select what a push of the branch would select.
 */
export const CHANGED_PACKAGES_WORD = 'changed';

/**
 The remote both the workflow's own fetch and this module's fetches read.
 */
const REMOTE = 'origin';

/**
 The ref of `main` in this checkout, which the merge base is read against.
 */
const MAIN_REF = 'origin/main';

/**
 The refspec that brings `main` into this checkout under {@link MAIN_REF}.
 */
const MAIN_REFSPEC = '+refs/heads/main:refs/remotes/origin/main';

//endregion Constants

//region The packages input

/**
 What a manual run's packages input names: the word `changed`, or the package folders it names.

 @param text - the workflow's packages input

 @returns whether it named `changed`, and the package folders otherwise

 @throws {@link SelectionError} when `changed` stands beside a package folder

 @example
 ```ts
 packagesInputOf({ text: 'changed' }); // { changed: true, packages: [] }
 ```
 */
export function packagesInputOf({
  text,
}: {
  readonly text: string;
},): {
  readonly changed: boolean;
  readonly packages: readonly string[];
} {
  /**
   The words of the input, in the order it gave them.
   */
  const words = text.split(' ',)
    .filter(function hasText(word: string,): boolean {
      return word !== '';
    },);
  /**
   Whether the input asks for the changed packages.
   */
  const changed = words.includes(CHANGED_PACKAGES_WORD,);
  // An empty list would start every check. Refuse an explicit game instead of silently dropping it.
  for (const word of words) {
    /**
     A task address has a leading double slash that a folder name omits.
     */
    const path = word.startsWith('//',) ? word.slice('//'.length,) : word;
    if (!isCiPath(path,)) throw new SelectionError(`${word} is a game. Run its Pants targets locally.`,);
  }
  if (changed && (words.length > 1)) {
    throw new SelectionError(`the packages input names ${CHANGED_PACKAGES_WORD} together with package folders; name ${CHANGED_PACKAGES_WORD} alone to select what a push of this branch would select, or name package folders alone`,);
  }
  return {
    changed,
    packages: changed ? [] : words,
  };
}

//endregion The packages input

//region The range from the merge base with main

/**
 Brings `main` into this checkout under {@link MAIN_REF}, for a checkout that does not hold it yet.

 @param runner - the program every read goes through

 @throws {@link SelectionError} when Git cannot fetch `main`

 @example
 ```ts
 await fetchMain({ runner });
 ```
 */
async function fetchMain({
  runner,
}: {
  readonly runner: ProgramRunner;
},): Promise<void> {
  /**
   What Git answered for the fetch of `main`.
   */
  const fetched = await gitRead({
    runner,
    args: [
      'fetch',
      '--no-tags',
      '--prune',
      REMOTE,
      MAIN_REFSPEC,
    ],
  },);
  if (fetched.code !== 0) {
    throw new SelectionError(`main could not be fetched to find the merge base of the branch: ${fetched.stderr
      .trim()}`,);
  }
}

/**
 The merge base of `main` and the branch's head, ensured present in this checkout and fetched or deepened when it is not.

 @param runner - the program every read goes through

 @param headCommit - the commit the branch's head names

 @returns the merge base's full commit identifier

 @throws {@link SelectionError} when `main` cannot be read or shares no history with the branch

 @example
 ```ts
 await mergeBaseWithMainOf({ runner, headCommit: head });
 ```
 */
export async function mergeBaseWithMainOf({
  runner,
  headCommit,
}: {
  readonly runner: ProgramRunner;
  readonly headCommit: string;
},): Promise<string> {
  if (!(await commitOf({
    runner,
    revision: MAIN_REF,
  },)).present) await fetchMain({ runner },);
  if (!(await commitOf({
    runner,
    revision: MAIN_REF,
  },)).present) {
    throw new SelectionError(`this checkout holds no ${MAIN_REF}, so ${CHANGED_PACKAGES_WORD} cannot compare the branch with main`,);
  }
  /**
   The merge base of `main` and the branch's head, or nothing when this checkout cannot reach it.
   */
  const base = await mergeBaseOf({
    runner,
    left: MAIN_REF,
    right: headCommit,
  },);
  if (base.present) return base.value;
  if (await isShallowRepository({ runner },)) {
    /**
     What Git answered for the deepening of this checkout.
     */
    const deepened = await gitRead({
      runner,
      args: [
        'fetch',
        '--no-tags',
        '--unshallow',
        REMOTE,
      ],
    },);
    if (deepened.code !== 0) {
      throw new SelectionError(`this checkout is shallow and its history could not be deepened to find the merge base with main: ${deepened.stderr
        .trim()}`,);
    }
    /**
     The merge base after the deepening.
     */
    const retried = await mergeBaseOf({
      runner,
      left: MAIN_REF,
      right: headCommit,
    },);
    if (retried.present) return retried.value;
  }
  throw new SelectionError(`the branch at ${headCommit} shares no commit with ${MAIN_REF}, so ${CHANGED_PACKAGES_WORD} names no packages a push of this branch would select`,);
}

/**
 The changed paths between the merge base with `main` and the branch's head, which are the range a push of this branch
 selects from.

 @param runner - the program every read goes through

 @param headCommit - the commit the branch's head names

 @returns the merge base as the range's start and every path that differs from it to the head

 @throws {@link SelectionError} when the merge base cannot be read or the two trees cannot be compared

 @example
 ```ts
 await changedRangeFromMainOf({ runner, headCommit: head });
 ```
 */
export async function changedRangeFromMainOf({
  runner,
  headCommit,
}: {
  readonly runner: ProgramRunner;
  readonly headCommit: string;
},): Promise<ChangedPaths> {
  /**
   The commit the branch's changes start from.
   */
  const start = await mergeBaseWithMainOf({
    runner,
    headCommit,
  },);
  return {
    start,
    paths: new Set(await changedPathsOf({
      runner,
      from: start,
      to: headCommit,
    },),),
  };
}

//endregion The range from the merge base with main
