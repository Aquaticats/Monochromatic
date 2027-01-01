/**
 The history the record store needs: how far back the checkout's `main` is deepened, what that deepening did, and what a
 recorded commit is to this head once it has run.

 The workflow checks out one commit in a depth-one, `blob:none` partial clone, so every commit behind that one is absent,
 and `git merge-base --is-ancestor` answers such a commit with the same quiet "no" it answers a commit on another line
 (measured on the fixture in `ci-push-checks-history.unit.test.ts`, and on every push-checks run before 2026-12-06, each of
 which printed "0 run(s) read"). Deepening the one ref the store reads, as far as the oldest run it may read and no
 further, is what makes those answers mean something.

 @module
 */

import { SelectionError, } from './ci-push-checks-error.ts';
import {
  committedAtOf,
  isAncestorOf,
  isShallowRepository,
} from './ci-push-checks-git.ts';
import {
  NOTHING_FOUND,
  type Absence,
  type Ancestry,
  type ProgramRunner,
} from './ci-push-checks-types.ts';

//region How far back the history is deepened

/**
 The remote the workflow's own and the check chooser's own fetch both read.
 */
const REMOTE = 'origin';

/**
 The one ref the record store reads, written as a fetch refspec.

 `main` alone: every run a record may come from is a push run of `main`, and the checkout's own head is on that line.
 */
const FETCHED_MAIN_REFSPEC = '+refs/heads/main:refs/remotes/origin/main';

/**
 How far before the oldest run it may read the check chooser deepens the checkout.

 A run's `created_at` is GitHub's moment and a commit's date is Git's, and a commit can be made some time before the push
 that carries it, so deepening to the run's own moment alone could miss the commit it names. Measured on 2026-12-06 over
 the twenty newest push-checks runs, each head commit was 4 to 8 seconds older than the run that pushed it, so a day is
 three orders of magnitude more slack than an ordinary push needs while adding about one day of commits to the fetch.
 */
export const HISTORY_MARGIN_MILLISECONDS = 86_400_000;

//endregion How far back the history is deepened

//region What one deepening did

/**
 What one deepening left behind: the line a run's log carries, the moment the history was cut at, and whether the
 checkout still holds less than the whole history.

 The cut and the depth are what a caller needs to tell a commit the fetched history cannot reach from a commit this head
 simply does not descend from.
 */
export type HistoryDeepening = {
  /**
   One sentence for the run's log, saying what the deepening did or why it did nothing.
   */
  readonly detail: string;
  /**
   The moment the fetched history reaches back to, which is the oldest run's moment less {@link
   HISTORY_MARGIN_MILLISECONDS}.
   */
  readonly cut: Date;
  /**
   Whether the checkout still holds less than the whole history after the deepening.
   */
  readonly shallow: boolean;
};

//endregion What one deepening did

//region Deepening the checkout

/**
 Deepens the checkout's `main` to every commit written since the cut, and says what it did.

 A checkout that already holds the whole history is left alone; a checkout that is shallow is deepened by one `git fetch`
 of the ref the workflow's own fetch step refreshes, so the history the store reads is the history Git answers ancestry
 from. Nothing here fails the run: a fetch that Git refuses leaves the checkout as it was, and the store then answers every
 run behind the boundary as unreadable rather than guessing.

 @param options - the runner and the moment the history must reach back to

 @returns what the deepening did, the cut it used, and whether the checkout is still shallow

 @example
 ```ts
 await deepenHistoryTo({ runner, moment: oldestRunCreatedAt });
 ```
 */
/**
 Deepens the checkout's `main` to every commit written since the cut, and says what it did.

 A checkout that already holds the whole history is left alone; a checkout that is shallow is deepened by one `git fetch`
 of the ref the workflow's own fetch step refreshes, so the history the store reads is the history Git answers ancestry
 from. Nothing here fails the run: a fetch that Git refuses leaves the checkout as it was, and the store then answers every
 run behind the boundary as unreadable rather than guessing.

 @param runner - the program every read goes through

 @param moment - the moment the history must reach back to, which is the oldest run the store may read

 @returns what the deepening did, the cut it used, and whether the checkout is still shallow

 @example
 ```ts
 await deepenHistoryTo({ runner, moment: oldestRunCreatedAt });
 ```
 */
export async function deepenHistoryTo({
  runner,
  moment,
}: {
  readonly runner: ProgramRunner;
  readonly moment: Date;
},): Promise<HistoryDeepening> {
  /**
   The moment the fetched history must reach back to, which is the oldest run's own moment less the margin.
   */
  const cut = new Date(moment.getTime() - HISTORY_MARGIN_MILLISECONDS,);
  /**
   Whether the checkout holds less than the whole history, which is the only state a deepening is needed in.
   */
  const shallow = await shallowOf({ runner },);
  if (!shallow) return {
    detail: 'the checkout holds the whole history',
    cut,
    shallow: false,
  };
  /**
   What Git answered for the fetch that deepens the one ref the store reads.
   */
  const answer = await runner({
    program: 'git',
    args: [
      'fetch',
      '--no-tags',
      '--prune',
      `--shallow-since=${cut.toISOString()}`,
      REMOTE,
      FETCHED_MAIN_REFSPEC,
    ],
  },);
  if (answer.code !== 0) {
    return {
      detail: `the history could not be deepened to commits since ${cut.toISOString()}: ${answer.stderr
        .trim()}`,
      cut,
      shallow: await shallowOf({ runner },),
    };
  }
  return {
    detail: `the checkout was deepened to commits since ${cut.toISOString()}`,
    cut,
    shallow: await shallowOf({ runner },),
  };
}

/**
 Whether the checkout holds less than the whole history, read without failing the run.

 A checkout whose depth cannot be read is taken as shallow, because the one this program runs in is cut by the workflow's
 own checkout, and answering "shallow" is the reading that names a run it cannot reach instead of passing it off as a run
 on another line.

 @param options - the runner

 @returns whether the checkout holds less than the whole history

 @example
 ```ts
 await shallowOf({ runner });
 ```
 */
/**
 Whether the checkout holds less than the whole history, read without failing the run.

 A checkout whose depth cannot be read is taken as shallow, because the one this program runs in is cut by the workflow's
 own checkout, and answering "shallow" is the reading that names a run it cannot reach instead of passing it off as a run
 on another line.

 @param runner - the program every read goes through

 @returns whether the checkout holds less than the whole history

 @example
 ```ts
 await shallowOf({ runner });
 ```
 */
async function shallowOf({
  runner,
}: {
  readonly runner: ProgramRunner;
},): Promise<boolean> {
  try {
    return await isShallowRepository({ runner },);
  }
  catch (error) {
    if (error instanceof SelectionError) return true;
    throw error;
  }
}

//endregion Deepening the checkout

//region What a recorded commit is to this head

/**
 What one recorded commit is to the commit this run validates, given the history the checkout now holds.

 A commit this head descends from is `ancestor`. A commit this checkout holds that this head does not descend from is
 `elsewhere`, which a replaced or reverted push leaves behind. A commit whose own date is older than the cut the deepening
 used is `missing`: the fetched history cannot reach it, because every commit a `--shallow-since` fetch brings carries a date
 at or after that cut. A commit whose date this checkout cannot read is `missing` too when the checkout is shallow, because
 nothing there can tell what it is.

 @param options - the runner, this head, the recorded commit and what the deepening did

 @returns what the commit is to this head

 @example
 ```ts
 await ancestryOf({ runner, head, candidate: record, deepening });
 ```
 */
/**
 What one recorded commit is to the commit this run validates, given the history the checkout now holds.

 A commit this head descends from is `ancestor`. A commit this checkout holds that this head does not descend from is
 `elsewhere`, which a replaced or reverted push leaves behind. A commit whose own date is older than the cut the deepening
 used is `missing`: the fetched history cannot reach it, because every commit a `--shallow-since` fetch brings carries a date
 at or after that cut. A commit whose date this checkout cannot read is `missing` too when the checkout is shallow, because
 nothing there can tell what it is.

 @param runner - the program every read goes through

 @param head - the commit this run validates

 @param candidate - the commit a past run recorded

 @param deepening - what the deepening did, or {@link NOTHING_FOUND} when the store read without deepening

 @returns what the commit is to this head

 @example
 ```ts
 await ancestryOf({ runner, head, candidate: record, deepening });
 ```
 */
export async function ancestryOf({
  runner,
  head,
  candidate,
  deepening,
}: {
  readonly runner: ProgramRunner;
  readonly head: string;
  readonly candidate: string;
  readonly deepening: Absence<HistoryDeepening>;
},): Promise<Ancestry> {
  if (candidate === head) return 'ancestor';
  /**
   Whether Git's own ancestor check reaches the recorded commit from this head.
   */
  const descends = await isAncestorOf({
    runner,
    candidate,
    head,
  },);
  if (descends) return 'ancestor';
  if (!deepening.present) return 'elsewhere';
  if (!deepening.value
    .shallow) return 'elsewhere';
  /**
   The moment the recorded commit was written, which a partial clone may fetch one commit to learn.
   */
  const committedAt = await committedAtOf({
    runner,
    commit: candidate,
  },);
  if (!committedAt.present) return 'missing';
  return committedAt.value
    .getTime()
    < deepening.value
      .cut
      .getTime() ? 'missing' : 'elsewhere';
}

//endregion What a recorded commit is to this head
