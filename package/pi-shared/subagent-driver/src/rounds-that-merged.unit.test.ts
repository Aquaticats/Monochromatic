/**
 The rounds a session waits on: the branch a prompt names, the merge a log gives, the kinds of item, the lines each prints, and
 the wait itself with stand-ins for every read.

 What the two controls of the issue hold is here: a hold releases only when every round it names has merged, and a round that ended
 unmerged does not release it; and a wait that names several rounds says which one fired. Nothing here reads a repository, asks a
 manager or starts a run.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  RoundBranchError,
  WAITED_KINDS,
  branchInPrompt,
  endedLineOf,
  itemsOf,
  mergeAfterLogCallOf,
  mergeLogCallOf,
  mergeOfBranch,
  mergedAgainLineOf,
  mergedLineOf,
  nothingCameTrueLineOf,
  waitForTheRounds,
} from '../dist/final/node/index.mjs';

/**
 A wait's clock that moves only when the wait asks to pass time, so a test's wait costs nothing but the reads it makes.

 @returns the clock and the wait function that moves it

 @example
 ```ts
 const clock = makeClock();
 const ending = await waitForTheRounds({ ..., now: clock.now, wait: clock.wait });
 ```
 */
function makeClock(): {
  readonly now: () => number;
  readonly wait: (milliseconds: number) => Promise<void>;
  readonly looks: () => number;
} {
  /**
   The clock's state, which this reads and moves: its reading in milliseconds and how many times the wait was asked to pass time.
   */
  const clock = {
    milliseconds: 0,
    waits: 0,
  };
  return {
    now: function now() {
      return clock.milliseconds;
    },
    wait: async function wait(forMilliseconds,) {
      clock.waits += 1;
      clock.milliseconds += forMilliseconds;
    },
    looks: function looks() {
      return clock.waits;
    },
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: branchInPrompt.name,
      children: [
        it({
          name: 'reads the branch a prompt names between two backticks, and nothing from a prompt that names none',
          fn: async () => {
            expect(branchInPrompt({ prompt: 'Worktree `/w`, branch `feat/a-round`, made from `main`;', },),).toEqual({ branch: 'feat/a-round', },);
            expect(branchInPrompt({ prompt: 'a prompt that names no branch', },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: mergeOfBranch.name,
      children: [
        it({
          name: 'reads the hash of the merge a log printed first, and nothing from an empty log',
          fn: async () => {
            expect(mergeOfBranch({ logOutput: 'abc1234\n', },),).toEqual({ merge: 'abc1234', },);
            expect(mergeOfBranch({ logOutput: '\n', },),).toEqual({},);
            expect(mergeOfBranch({ logOutput: '', },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: mergeLogCallOf.name,
      children: [
        it({
          name: 'asks for the newest merge of one branch on origin/main, by the words a merge message begins with',
          fn: async () => {
            expect(mergeLogCallOf({ branch: 'feat/a-round', },),).toEqual({
              command: 'git',
              words: [
                'log',
                'origin/main',
                '--merges',
                '--max-count=1',
                '--format=%h',
                '--fixed-strings',
                '--grep=Merge branch \'feat/a-round\'',
              ],
            },);
          },
        },),
      ],
    },),
    describe({
      name: mergeAfterLogCallOf.name,
      children: [
        it({
          name: 'asks for the newest merge of one branch after a named commit, and gives its hash with when it was committed',
          fn: async () => {
            expect(mergeAfterLogCallOf({ branch: 'feat/a-round', earlier: 'abc1234', },),).toEqual({
              command: 'git',
              words: [
                'log',
                'abc1234..origin/main',
                '--merges',
                '--max-count=1',
                '--format=%h %cI',
                '--fixed-strings',
                '--grep=Merge branch \'feat/a-round\'',
              ],
            },);
          },
        },),
      ],
    },),
    describe({
      name: itemsOf.name,
      children: [
        it({
          name: 'reads each item with its kind, and refuses a kind this package does not read',
          fn: async () => {
            expect(itemsOf({ items: ['merged:a-round', 'ended-count:2:b-round',], },),).toEqual([
              { kind: 'merged', text: 'a-round', },
              { kind: 'ended-count', text: '2:b-round', },
            ],);
            expect(WAITED_KINDS,).toEqual(['merged', 'ended', 'ended-count', 'end-reason', 'merged-after',],);
            expect(() => itemsOf({ items: ['a-merge-that-nobody-reads:a-round',], },),).toThrow(RoundBranchError,);
            expect(() => itemsOf({ items: ['merged:a-round',], },),).not.toThrow();
          },
        },),
      ],
    },),
    describe({
      name: 'the lines a wait prints',
      children: [
        it({
          name: 'name the round each one fired for, and say how many runs ended',
          fn: async () => {
            expect(mergedLineOf({ name: 'a-round', merge: 'abc1234 2026-12-02T07:00:00-05:00', },),).toBe('MERGED: a-round as abc1234 2026-12-02T07:00:00-05:00',);
            expect(mergedAgainLineOf({ name: 'a-round', merge: 'abc1234 2026-12-02T07:00:00-05:00', },),).toBe('MERGED AGAIN: a-round as abc1234 2026-12-02T07:00:00-05:00',);
            expect(endedLineOf({ name: 'a-round', summaries: 1, again: false, },),).toBe('ENDED: a-round (1 run(s) with a summary)',);
            expect(endedLineOf({ name: 'a-round', summaries: 2, again: true, },),).toBe('ENDED AGAIN: a-round (2 run(s) with a summary)',);
            expect(nothingCameTrueLineOf({ items: 3, boundSeconds: 600, },),).toBe('none of 3 items came true before the bound of 600 seconds',);
          },
        },),
      ],
    },),
    describe({
      name: 'a wait on how a round\'s newest run ended',
      children: [
        it({
          name: 'names a round whose run finished and one whose run did not, and says nothing about a round the pool cut',
          fn: async () => {
            /**
             The clock this wait reads.
             */
            const clock = makeClock();
            /**
             What the wait ended with, when one round finished, one ended without finishing, and one was cut.
             */
            const ending = await waitForTheRounds({
              items: itemsOf({
                items: ['end-reason:finished-round', 'end-reason:unfinished-round', 'end-reason:cut-round',],
              },),
              reads: {
                branchOf: async function never() {
                  return {};
                },
                mergesOf: async function never() {
                  return {};
                },
                mergesAfterOf: async function never() {
                  return {};
                },
                summariesOf: async function one() {
                  return 1;
                },
                endingOf: async function endingOf(name,) {
                  if (name === 'finished-round') {
                    return { ending: { answer: 'finished', endReason: 'idle', }, };
                  }
                  if (name === 'unfinished-round') {
                    return { ending: { answer: 'did-not-finish', endReason: 'wall-clock', }, };
                  }
                  // The two answers a session acts on are named, and the third is the pool's cut, which the loop that starts cut
                  // rounds again owns.
                  return (name === 'cut-round') ? { ending: { answer: 'cut', }, } : {};
                },
              },
              boundSeconds: 5,
              periodMilliseconds: 1_000,
              untilAll: true,
              now: clock.now,
              wait: clock.wait,
            },);
            expect(ending.lines,).toEqual([
              'FINISHED: finished-round (its newest run ended idle)',
              'DID NOT FINISH: unfinished-round (its newest run ended wall-clock)',
            ],);
            expect(ending.fired,).toEqual(['end-reason:finished-round', 'end-reason:unfinished-round',],);
            // The cut round stays silent for the whole bound, so the wait keeps looking instead of ending on it.
            expect(ending.silent,).toEqual(['end-reason:cut-round',],);
            expect(clock.looks(),).toBe(5,);
          },
        },),
        it({
          name: 'names no round whose run has not ended, and ends at once once one answer is named',
          fn: async () => {
            /**
             The clock this wait reads.
             */
            const clock = makeClock();
            /**
             What the wait ended with, for a round still working and one that has just finished.
             */
            const ending = await waitForTheRounds({
              items: itemsOf({ items: ['end-reason:working-round', 'end-reason:finished-round',], },),
              reads: {
                branchOf: async function never() {
                  return {};
                },
                mergesOf: async function never() {
                  return {};
                },
                mergesAfterOf: async function never() {
                  return {};
                },
                summariesOf: async function none() {
                  return 0;
                },
                endingOf: async function endingOf(name,) {
                  return (name === 'finished-round') ? { ending: { answer: 'finished', endReason: 'stop-file', }, } : {};
                },
              },
              boundSeconds: 5,
              periodMilliseconds: 1_000,
              untilAll: false,
              now: clock.now,
              wait: clock.wait,
            },);
            expect(ending.lines,).toEqual(['FINISHED: finished-round (its newest run ended stop-file)',],);
            expect(ending.silent,).toEqual(['end-reason:working-round',],);
          },
        },),
      ],
    },),
    describe({
      name: waitForTheRounds.name,
      children: [
        it({
          name: 'a wait for several rounds names each one that fired, in the items\' order',
          fn: async () => {
            /**
             The clock this wait reads.
             */
            const clock = makeClock();
            /**
             What the wait ended with, when both rounds have merged.
             */
            const ending = await waitForTheRounds({
              items: itemsOf({ items: ['merged:a-round', 'merged:b-round', 'merged:c-round',], },),
              reads: {
                branchOf: async function branchOf(name,) {
                  return { branch: `feat/${name}`, };
                },
                mergesOf: async function mergesOf(branch,) {
                  return (branch === 'feat/c-round') ? {} : { merge: 'abc1234 2026-12-02T07:00:00-05:00', };
                },
                mergesAfterOf: async function never() {
                  return {};
                },
                summariesOf: async function none() {
                  return 0;
                },
                endingOf: async function never() {
                  return {};
                },
              },
              boundSeconds: 1,
              periodMilliseconds: 1_000,
              untilAll: false,
              now: clock.now,
              wait: clock.wait,
            },);
            expect(ending.lines,).toEqual([
              'MERGED: a-round as abc1234 2026-12-02T07:00:00-05:00',
              'MERGED: b-round as abc1234 2026-12-02T07:00:00-05:00',
            ],);
            expect(ending.fired,).toEqual(['merged:a-round', 'merged:b-round',],);
            expect(ending.silent,).toEqual(['merged:c-round',],);
            // The wait ended at the first pass in which something came true, which is what a session waiting on whichever round
            // ends first is asking for.
            expect(clock.looks(),).toBe(0,);
          },
        },),
        it({
          name: 'a hold releases only when every round it names has merged, and a round that ended unmerged does not release it',
          fn: async () => {
            /**
             The clock this wait reads.
             */
            const clock = makeClock();
            /**
             What the hold ended with, when one round merged, one ended without merging, and one is still working.
             */
            const ending = await waitForTheRounds({
              items: itemsOf({
                items: ['merged:merged-round', 'merged:ended-unmerged-round', 'merged:working-round',],
              },),
              reads: {
                branchOf: async function branchOf(name,) {
                  return { branch: `feat/${name}`, };
                },
                mergesOf: async function mergesOf(branch,) {
                  return (branch === 'feat/merged-round') ? { merge: 'abc1234 2026-12-02T07:00:00-05:00', } : {};
                },
                mergesAfterOf: async function never() {
                  return {};
                },
                // The round that ended unmerged has a summary and no merge, which is exactly the state that must not release a hold.
                summariesOf: async function summariesOf(name,) {
                  return (name === 'ended-unmerged-round') ? 1 : 0;
                },
                endingOf: async function never() {
                  return {};
                },
              },
              boundSeconds: 5,
              periodMilliseconds: 1_000,
              untilAll: true,
              now: clock.now,
              wait: clock.wait,
            },);
            expect(ending.fired,).toEqual(['merged:merged-round',],);
            expect(ending.silent,).toEqual(['merged:ended-unmerged-round', 'merged:working-round',],);
            expect(ending.lines,).toEqual(['MERGED: merged-round as abc1234 2026-12-02T07:00:00-05:00',],);
            // The hold looked until its bound passed, which is what a hold that never releases does.
            expect(clock.looks(),).toBe(5,);
          },
        },),
        it({
          name: 'a hold releases at once when every round it names has merged, and prints one line for each',
          fn: async () => {
            /**
             The clock this wait reads.
             */
            const clock = makeClock();
            /**
             What the hold ended with.
             */
            const ending = await waitForTheRounds({
              items: itemsOf({ items: ['merged:a-round', 'merged:b-round',], },),
              reads: {
                branchOf: async function branchOf(name,) {
                  return { branch: `feat/${name}`, };
                },
                mergesOf: async function mergesOf(branch,) {
                  return { merge: `abc1234 ${branch}`, };
                },
                mergesAfterOf: async function never() {
                  return {};
                },
                summariesOf: async function none() {
                  return 0;
                },
                endingOf: async function never() {
                  return {};
                },
              },
              boundSeconds: 5,
              periodMilliseconds: 1_000,
              untilAll: true,
              now: clock.now,
              wait: clock.wait,
            },);
            expect(ending.silent,).toEqual([],);
            expect(ending.lines,).toHaveLength(2,);
            expect(clock.looks(),).toBe(0,);
          },
        },),
        it({
          name: 'a wait for a round that ended says how many of its runs hold a summary, and one resumed after its first run says so again',
          fn: async () => {
            /**
             The clock this wait reads.
             */
            const clock = makeClock();
            /**
             What the wait ended with, for a round whose second run has ended.
             */
            const ending = await waitForTheRounds({
              items: itemsOf({ items: ['ended-count:2:a-round',], },),
              reads: {
                branchOf: async function branchOf(name,) {
                  return { branch: `feat/${name}`, };
                },
                mergesOf: async function never() {
                  return {};
                },
                mergesAfterOf: async function never() {
                  return {};
                },
                summariesOf: async function two() {
                  return 2;
                },
                endingOf: async function never() {
                  return {};
                },
              },
              boundSeconds: 5,
              periodMilliseconds: 1_000,
              untilAll: false,
              now: clock.now,
              wait: clock.wait,
            },);
            expect(ending.lines,).toEqual(['ENDED AGAIN: a-round (2 run(s) with a summary)',],);
          },
        },),
        it({
          name: 'a wait for a round merged again after a named merge reads the merge after it, and one whose prompt names no branch never fires',
          fn: async () => {
            /**
             The clock this wait reads.
             */
            const clock = makeClock();
            /**
             What the wait ended with.
             */
            const ending = await waitForTheRounds({
              items: itemsOf({
                items: ['merged-after:abc1234:resumed-round', 'merged:a-round-with-no-branch',],
              },),
              reads: {
                branchOf: async function branchOf(name,) {
                  return (name === 'resumed-round') ? { branch: 'feat/resumed-round', } : {};
                },
                mergesOf: async function never() {
                  return {};
                },
                mergesAfterOf: async function after(branch, earlier,) {
                  return { merge: `${earlier}..${branch}`, };
                },
                summariesOf: async function none() {
                  return 0;
                },
                endingOf: async function never() {
                  return {};
                },
              },
              boundSeconds: 1,
              periodMilliseconds: 1_000,
              untilAll: false,
              now: clock.now,
              wait: clock.wait,
            },);
            expect(ending.lines,).toEqual(['MERGED AGAIN: resumed-round as abc1234..feat/resumed-round',],);
            expect(ending.fired,).toEqual(['merged-after:abc1234:resumed-round',],);
          },
        },),
      ],
    },),
  ],
},);
