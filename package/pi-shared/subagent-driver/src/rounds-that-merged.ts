/**
 The rounds a session waits on, and the merges that end a wait: the branch a round's prompt names, the merge commit a branch's
 landing leaves on `origin/main`, and the lines a wait prints.

 A round's branch is read from its own prompt file, which is the file the launcher hands it, so a wait names the branch the run
 actually works on rather than a name the session remembers. A merge is read from the merge commits on `origin/main` whose message
 holds `Merge branch '<branch>'`, which is the shape this repository's merges have.

 @module
 */

import {
  type EndingOfARound,
  didNotFinishLineOf,
  finishedLineOf,
} from './ending-of-a-rounds-newest-run.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';

/**
 The words a merge commit's message begins with before a branch's name, which is the shape every merge of this repository has.
 */
const MERGE_MESSAGE_LEAD = 'Merge branch \'';

/**
 A wait that names no branch for a round.
 */
export class RoundBranchError extends Error {
  /**
   The name printed with the message.
   */
  override readonly name = 'RoundBranchError';
}

/**
 The words a prompt writes before the branch it names.
 */
const BRANCH_LEAD = 'branch `';

/**
 Reads the branch a round's prompt names.

 The reading is one pass over the prompt: the lead is found, and the branch is the text from there to the next backtick, which is
 how every prompt of this repository writes it.

 @param prompt - the prompt's text

 @returns the branch in the `branch` field, or an object naming none when the prompt names no branch

 @example
 ```ts
 const { branch } = branchInPrompt({ prompt: 'Worktree `/w`, branch `feat/a`, made from `main`;' },);
 ```
 */
export function branchInPrompt({ prompt, }: { readonly prompt: string },): { readonly branch?: string } {
  /**
   Where the lead begins, or minus one when the prompt does not hold it.
   */
  const lead = prompt.indexOf(BRANCH_LEAD,);
  if (lead === (-1)) {
    return {};
  }
  /**
   Where the branch's name begins.
   */
  const from = lead + BRANCH_LEAD.length;
  /**
   Where the backtick that closes it stands.
   */
  const close = prompt.indexOf(
    '`',
    from,
  );
  return (close === (-1)) ? {} : { branch: prompt.slice(
    from,
    close,
  ), };
}

/**
 Reads the hash of the newest merge of one branch on a log's output.

 @param logOutput - what `git log --merges --max-count=1 --format=%h --fixed-strings --grep="Merge branch '<branch>'"` printed

 @returns the merge commit's hash, or nothing when the log holds no such merge

 @example
 ```ts
 const merge = mergeOfBranch({ logOutput: 'abc1234\n' },);
 ```
 */
export function mergeOfBranch({ logOutput, }: { readonly logOutput: string },): { readonly merge?: string } {
  /**
   Where the first line of what the log printed ends.
   */
  const end = logOutput.indexOf('\n',);
  /**
   The first line, which is where a merge commit's hash stands.
   */
  const line = ((end === (-1)) ? logOutput : logOutput.slice(
    0,
    end,
  )).trim();
  return (line === '') ? {} : { merge: line, };
}

/**
 Reads the words a git log is asked for the newest merge of one branch with.

 @param branch - the branch

 @returns the program and its words, each kept whole

 @example
 ```ts
 const call = mergeLogCallOf({ branch: 'feat/a' },);
 ```
 */
export function mergeLogCallOf({ branch, }: { readonly branch: string },): {
  readonly command: string;
  readonly words: readonly string[];
} {
  return {
    command: 'git',
    words: [
      'log',
      'origin/main',
      '--merges',
      '--max-count=1',
      '--format=%h',
      '--fixed-strings',
      `--grep=${MERGE_MESSAGE_LEAD}${branch}'`,
    ],
  };
}

/**
 Reads the words a git log is asked for the newest merge of one branch after an earlier merge with.

 @param branch - the branch

 @param earlier - the commit the search starts after

 @returns the program and its words, each kept whole

 @example
 ```ts
 const call = mergeAfterLogCallOf({ branch: 'feat/a', earlier: 'abc1234' },);
 ```
 */
export function mergeAfterLogCallOf({
  branch,
  earlier,
}: {
  readonly branch: string;
  readonly earlier: string;
},): {
  readonly command: string;
  readonly words: readonly string[];
} {
  return {
    command: 'git',
    words: [
      'log',
      `${earlier}..origin/main`,
      '--merges',
      '--max-count=1',
      '--format=%h %cI',
      '--fixed-strings',
      `--grep=${MERGE_MESSAGE_LEAD}${branch}'`,
    ],
  };
}

/**
 What one item of a wait is waiting for.
 */
export type WaitedItem = {
  /**
   The item as the caller wrote it, without the kind it names.
   */
  readonly text: string;

  /**
   The kind the item begins with.
   */
  readonly kind: string;
};

/**
 The kinds of item a wait reads.
 */
export const WAITED_KINDS: readonly string[] = [
  'merged',
  'ended',
  'ended-count',
  'end-reason',
  'merged-after',
];

/**
 Reads the items a wait was given, each with its kind.

 An item is `<kind>:<the rest>`, and an item whose kind this package does not read is refused rather than read as `merged`, which
 is how the session's own script read every unknown kind.

 @param items - the items as the caller wrote them

 @returns each item with its kind

 @throws RoundBranchError when an item names no kind this package reads

 @example
 ```ts
 const read = itemsOf({ items: ['merged:a-round',] },);
 ```
 */
export function itemsOf({ items, }: { readonly items: readonly string[] },): readonly WaitedItem[] {
  return items.map(function asItem(item,) {
    /**
     Where the item's kind ends.
     */
    const separator = item.indexOf(':',);
    /**
     The kind the item begins with.
     */
    const kind = (separator === (-1)) ? '' : item.slice(
      0,
      separator,
    );
    if (!WAITED_KINDS.includes(kind,)) {
      throw new RoundBranchError(
        `a waited item names no kind this command reads: it reads ${WAITED_KINDS.join(', ')}, and one was given as "${item}".`,
      );
    }
    return {
      text: item.slice(separator + 1,),
      kind,
    };
  },);
}

/**
 Reads the key one item's line is kept under, which is its kind and the text it names without its own count or merge.

 @param item - the item

 @returns the key

 @example
 ```ts
 const key = keyOfItem({ kind: 'ended-count', text: '2:a-round' },);
 ```
 */
export function keyOfItem(item: WaitedItem,): string {
  if ((item.kind === 'ended-count') || (item.kind === 'merged-after')) {
    /**
     Where the kind's own part ends and the round's name begins.
     */
    const separator = item.text
      .indexOf(':',);
    return `${item.kind}:${item.text
      .slice(separator + 1,)}`;
  }
  return `${item.kind}:${item.text}`;
}

/**
 Reads the line a wait prints for a round whose branch has merged.

 @param name - the round's name

 @param merge - the merge commit's hash, and when it was committed

 @returns the line

 @example
 ```ts
 const line = mergedLineOf({ name: 'a-round', merge: 'abc1234 2026-12-02T07:00:00-05:00' },);
 ```
 */
export function mergedLineOf({
  name,
  merge,
}: {
  readonly name: string;
  readonly merge: string;
},): string {
  return `MERGED: ${name} as ${merge}`;
}

/**
 Reads the line a wait prints for a round whose branch has merged again after the merge it named.

 @param name - the round's name

 @param merge - the merge commit's hash, and when it was committed

 @returns the line

 @example
 ```ts
 const line = mergedAgainLineOf({ name: 'a-round', merge: 'abc1234 2026-12-02T07:00:00-05:00' },);
 ```
 */
export function mergedAgainLineOf({
  name,
  merge,
}: {
  readonly name: string;
  readonly merge: string;
},): string {
  return `MERGED AGAIN: ${name} as ${merge}`;
}

/**
 Reads the line a wait prints for a round that has ended, naming how many of its run folders hold a summary.

 @param name - the round's name

 @param summaries - how many run folders of the round hold a summary

 @param again - whether the wait named a count of runs, which is the wait on a round resumed after its first run ended

 @returns the line

 @example
 ```ts
 const line = endedLineOf({ name: 'a-round', summaries: 1, again: false },);
 ```
 */
export function endedLineOf({
  name,
  summaries,
  again,
}: {
  readonly name: string;
  readonly summaries: number;
  readonly again: boolean;
},): string {
  return `${again ? 'ENDED AGAIN' : 'ENDED'}: ${name} (${String(summaries,)} run(s) with a summary)`;
}

/**
 Reads the line a wait prints when none of its items came true before its bound.

 @param items - how many items the wait named

 @param boundSeconds - the wait's bound

 @returns the line

 @example
 ```ts
 const line = nothingCameTrueLineOf({ items: 2, boundSeconds: 600 },);
 ```
 */
export function nothingCameTrueLineOf({
  items,
  boundSeconds,
}: {
  readonly items: number;
  readonly boundSeconds: number;
},): string {
  return `none of ${String(items,)} items came true before the bound of ${String(Math.trunc(boundSeconds,),)} seconds`;
}

/**
 What a wait ended with: the lines it prints, and the items that came true.
 */
export type WaitEnding = {
  /**
   The lines to print, in the order they came true.
   */
  readonly lines: readonly string[];

  /**
   The items that came true, as the caller wrote them.
   */
  readonly fired: readonly string[];

  /**
   The items that never came true, as the caller wrote them.
   */
  readonly silent: readonly string[];
};

/**
 How the wait is told what a round's branch is, what has merged, what has merged after an earlier merge, and how many of a round's
 runs hold a summary. Each answers empty when it found nothing to read, which is the difference a wait acts on.
 */
export type RoundReads = {
  /**
   Reads the branch one round's prompt names.
   */
  readonly branchOf: (name: string) => Promise<{ readonly branch?: string }>;

  /**
   Reads the newest merge of one branch on `origin/main`.
   */
  readonly mergesOf: (branch: string) => Promise<{ readonly merge?: string }>;

  /**
   Reads the newest merge of one branch after the named merge.
   */
  readonly mergesAfterOf: (
    branch: string,
    earlier: string
  ) => Promise<{ readonly merge?: string }>;

  /**
   Counts the run folders of one round that hold a summary.
   */
  readonly summariesOf: (name: string) => Promise<number>;

  /**
   Reads how the newest run of one round ended, or nothing beside an ending when that round has a run going and no summary yet.
   */
  readonly endingOf: (name: string) => Promise<{ readonly ending?: EndingOfARound }>;
};

/**
 Waits for the rounds a session names, bounded, and says which of them came true.

 A wait that named several rounds prints one line for each that came true, each naming the round it fired for: a line that says
 only that something happened leaves a session asking which. `untilAll` makes the wait run until every item has come true, which is
 what a hold on a batch is; without it the wait ends at the first pass in which one item came true, which is what a session waiting
 on whichever round ends first is.

 @param items - the items to wait for

 @param reads - how each kind of item is read

 @param boundSeconds - how long the wait may take

 @param periodMilliseconds - how long to wait between two looks

 @param untilAll - whether the wait runs until every item has come true

 @param now - the clock the bound is read from

 @param wait - how the wait passes time

 @returns the lines that came true, and the items that did not

 @example
 ```ts
 const ending = await waitForTheRounds({ items: itemsOf({ items: ['merged:a'], },), reads: { branchOf, mergesOf, mergesAfterOf, summariesOf, endingOf, }, boundSeconds: 1, periodMilliseconds: 1, untilAll: true, now: Date.now, wait });
 ```
 */
export async function waitForTheRounds({
  items,
  reads,
  boundSeconds,
  periodMilliseconds,
  untilAll,
  now,
  wait,
}: {
  readonly items: readonly WaitedItem[];
  readonly reads: RoundReads;
  readonly boundSeconds: number;
  readonly periodMilliseconds: number;
  readonly untilAll: boolean;
  readonly now: () => number;
  readonly wait: (milliseconds: number) => Promise<void>;
}): Promise<WaitEnding> {
  /**
   The lines that have come true, by the item they came from.
   */
  const lines = new Map<string, string>();
  /**
   When this wait gives up, which is its bound read on the caller's clock.
   */
  const deadline = now() + (boundSeconds * MILLISECONDS_PER_SECOND);
  /**
   Reads every item that has not come true yet.
   */
  async function look(): Promise<void> {
    await Promise.all(items.map(async function readOne(item,) {
      /**
       The key this item's line is kept under.
       */
      const key = keyOfItem(item,);
      if (lines.has(key,)) {
        return;
      }
      if (item.kind === 'ended') {
        /**
         How many of the round's run folders hold a summary.
         */
        const summaries = await reads.summariesOf(item.text,);
        if (summaries > 0) {
          lines.set(
            key,
            endedLineOf({
              name: item.text,
              summaries,
              again: false,
            },),
          );
        }
        return;
      }
      if (item.kind === 'ended-count') {
        /**
         Where the kind's count ends and the round's name begins.
         */
        const separator = item.text
          .indexOf(':',);
        /**
         The count the caller named.
         */
        const need = Number(item.text
          .slice(
          0,
          separator,
          ),);
        /**
         The round's name.
         */
        const name = item.text
          .slice(separator + 1,);
        /**
         How many of the round's run folders hold a summary.
         */
        const summaries = await reads.summariesOf(name,);
        if (summaries >= need) {
          lines.set(
            keyOfItem(item,),
            endedLineOf({
              name,
              summaries,
              again: true,
            },),
          );
        }
        return;
      }
      if (item.kind === 'end-reason') {
        /**
         How the round's newest run ended, which is nothing beside an ending while the round has a run going.
         */
        const { ending } = await reads.endingOf(item.text,);
        // A round with a run that has not ended has nothing to say yet, and a run the pool cut belongs to the loop that starts cut
        // rounds again: the wait says nothing about either and keeps looking until its bound, because a line for a cut run would be
        // the line a round that finished prints.
        if ((ending === undefined) || (ending.answer === 'cut')) {
          return;
        }
        lines.set(
          key,
          (ending.answer === 'finished')
            ? finishedLineOf({
              name: item.text,
              endReason: ending.endReason,
            },)
            : didNotFinishLineOf({
              name: item.text,
              endReason: ending.endReason,
            },),
        );
        return;
      }
      if (item.kind === 'merged-after') {
        /**
         Where the earlier merge ends and the round's name begins.
         */
        const separator = item.text
          .indexOf(':',);
        /**
         The merge the search starts after.
         */
        const earlier = item.text
          .slice(
          0,
          separator,
          );
        /**
         The round's name.
         */
        const name = item.text
          .slice(separator + 1,);
        /**
         The branch the round's prompt names.
         */
        const { branch, } = await reads.branchOf(name,);
        if (branch === undefined) {
          return;
        }
        /**
         The merge of that branch after the named one.
         */
        const { merge, } = await reads.mergesAfterOf(
          branch,
          earlier,
        );
        if (merge !== undefined) {
          lines.set(
            keyOfItem(item,),
            mergedAgainLineOf({
              name,
              merge,
            },),
          );
        }
        return;
      }
      /**
       The branch the round's prompt names.
       */
      const { branch, } = await reads.branchOf(item.text,);
      if (branch === undefined) {
        return;
      }
      /**
       The newest merge of that branch on `origin/main`.
       */
      const { merge, } = await reads.mergesOf(branch,);
      if (merge !== undefined) {
        lines.set(
          key,
          mergedLineOf({
            name: item.text,
            merge,
          },),
        );
      }
    },));
  }

  await look();
  /**
   How many looks this wait makes at most, which is its bound divided by its period: a wait that named a period of zero would look
   for ever, and every command of this package requires a period above zero.
   */
  const mostLooks = Math.floor((boundSeconds * MILLISECONDS_PER_SECOND) / periodMilliseconds) + 1;
  /* oxlint-disable eslint/no-await-in-loop -- one look after another, which is what a wait is: every look reads the repository,
     and two at once would read the same merge twice. See doc/lint/sequential-awaits.md. */
  for (let lookNumber = 1; (lookNumber < mostLooks) && (now() < deadline); lookNumber += 1) {
    if ((lines.size >= items.length) || ((!untilAll) && (lines.size > 0))) {
      break;
    }
    /**
     How much of the wait's bound is left, which is all the sleep before the next look may take.
     */
    const remaining = deadline - now();
    if (remaining <= 0) {
      break;
    }
    await wait(
      Math.min(
        periodMilliseconds,
        remaining,
      ),
    );
    await look();
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return {
    // The lines come in the order the caller named their items, so a wait of several rounds reads the same every time.
    lines: items
      .flatMap(function lineOf(item,) {
        /**
         The line this item's own read left, when it left one.
         */
        const line = lines.get(keyOfItem(item,),);
        return (line === undefined) ? [] : [line,];
      },),
    fired: items
      .filter(function cameTrue(item,) {
        return lines.has(keyOfItem(item,),);
      },)
      .map(function asWritten(item,) {
        return `${item.kind}:${item.text}`;
      },),
    silent: items
      .filter(function neverCameTrue(item,) {
        return !lines.has(keyOfItem(item,),);
      },)
      .map(function asWritten(item,) {
        return `${item.kind}:${item.text}`;
      },),
  };
}
