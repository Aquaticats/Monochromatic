/**
 What a file of briefs becomes: the frame each kind of brief takes, the branch its round works on, the prompt, the batch list of one
 entry, and the order a brief that waits on nothing is held at.

 Every brief here is written as a stand-in of a test's own: the shape is the session's, and no record of this repository decides it.
 Nothing here writes a file or starts a run.

 @module
 */

import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type Brief,
  ROUND_FRAME_NAMES,
  RoundFrameError,
  WRAPPER_ROUND_FRAME,
  type WrittenBrief,
  entryOfARound,
  frameOfAKind,
  planOfABriefsFile,
} from '../dist/final/node/index.mjs';

/**
 The repository's folder, as a test names it: no test reads the real one.
 */
const CHECKOUT = '/a-checkout-of-the-test';

/**
 The account's home folder, as a test names it: no test reads the real one.
 */
const HOME = '/a-home-of-the-test';

/**
 The runs folder, as a test names it.
 */
const RUNS = '/a-runs-folder-of-the-test';

/**
 The day the batch lists of this test are named for.
 */
const DAY = '2026-12-04';

/**
 Reads one brief of a file, written as a stand-in of a test's own.

 @param name - the round's name

 @param kind - the kind of round it is written for

 @param waitsFor - the rounds it waits for

 @returns the brief

 @example
 ```ts
 const brief = briefOf({ name: 'a-round', kind: 'driver-host', waitsFor: [] });
 ```
 */
function briefOf({
  name,
  kind,
  waitsFor,
}: {
  readonly name: string;
  readonly kind: Brief['kind'];
  readonly waitsFor: readonly string[];
}): Brief {
  return {
    kind,
    name,
    branchType: 'feat',
    title: `The round ${name}`,
    body: '## What this is\n\nA round.\n\n## Your task\n\nOne thing: add the command.\n',
    report: 'what stood on main; and what you did not run, and why.',
    files: [`package/a/src/${name}.ts`,],
    waitsFor,
    sizedAs: 'cheapest safe change and one control',
  };
}

/**
 Reads what a file of briefs becomes, as the command reads it.

 @param briefs - the briefs of the file

 @param provider - the provider the caller names, when it names one

 @param model - the model the caller names, when it names one

 @returns what each brief became, and the next free order

 @example
 ```ts
 const plan = planOf({ briefs: [briefOf({ name: 'a-round', kind: 'driver-host', waitsFor: [] })], });
 ```
 */
function planOf({
  briefs,
  provider,
  model,
}: {
  readonly briefs: readonly Brief[];
  readonly provider?: string;
  readonly model?: string;
}): ReturnType<typeof planOfABriefsFile> {
  return planOfABriefsFile({
    briefs,
    firstOrder: 98,
    frameForADriverHost: 'read-only-round',
    alreadyHandled: [],
    runsFolder: RUNS,
    day: DAY,
    checkoutFolder: CHECKOUT,
    home: HOME,
    ...((provider === undefined) ? {} : { provider, }),
    ...((model === undefined) ? {} : { model, }),
  },);
}

/**
 Reads what one brief of a file became, which is a brief that was written.

 @param brief - the brief

 @returns what it became

 @example
 ```ts
 const written = writtenOf({ brief });
 ```
 */
function writtenOf({
  brief,
  provider,
  model,
}: {
  readonly brief: Brief;
  readonly provider?: string;
  readonly model?: string;
}): WrittenBrief {
  /**
   What the file became.
   */
  const plan = planOf({
    briefs: [brief,],
    ...((provider === undefined) ? {} : { provider, }),
    ...((model === undefined) ? {} : { model, }),
  },);
  /**
   What the brief became, which is a written brief because nothing handled it.
   */
  const [planned,] = plan.briefs;
  if ((planned === undefined) || planned.handled) {
    throw new Error(`the brief ${brief.name} was not written, so this test cannot read what it became.`,);
  }
  return planned;
}

await describe({
  name: '',
  children: [
    describe({
      name: frameOfAKind.name,
      children: [
        it({
          name: 'gives a wrapper-rented brief the frame of a round on a rented machine, whatever frame the caller names',
          fn: async () => {
            expect(WRAPPER_ROUND_FRAME,).toBe('wrapper-round-on-a-rented-machine',);
            expect(frameOfAKind({ kind: 'wrapper-rented', },),).toBe(WRAPPER_ROUND_FRAME,);
            expect(frameOfAKind({
              kind: 'wrapper-rented',
              frameForADriverHost: 'read-only-round',
            },),).toBe(WRAPPER_ROUND_FRAME,);
          },
        },),
        it({
          name: 'gives a driver-host brief the frame the caller names, on this workstation',
          fn: async () => {
            expect(frameOfAKind({
              kind: 'driver-host',
              frameForADriverHost: 'round-on-a-package-of-this-repository',
            },),).toBe('round-on-a-package-of-this-repository',);
            expect(frameOfAKind({
              kind: 'driver-host',
              frameForADriverHost: 'read-only-round',
            },),).toBe('read-only-round',);
          },
        },),
        it({
          name: 'refuses a driver-host brief when the caller named no frame, so a read-only round is never handed a frame that writes',
          fn: async () => {
            expect(() => frameOfAKind({ kind: 'driver-host', },),).toThrow(RoundFrameError,);
            expect(() => frameOfAKind({ kind: 'driver-host', },),).toThrow('a driver-host brief takes the frame the caller names',);
          },
        },),
      ],
    },),
    describe({
      name: planOfABriefsFile.name,
      children: [
        it({
          name: 'writes a prompt and a batch list of one entry named for the day the command runs on',
          fn: async () => {
            /**
             What one brief became.
             */
            const written = writtenOf({ brief: briefOf({
              name: 'a-round',
              kind: 'driver-host',
              waitsFor: [],
            }), },);
            expect(written.promptFile,).toBe(join(RUNS, 'a-round-prompt.md',),);
            expect(written.batchFile,).toBe(join(RUNS, `batch-of-${DAY}-a-round.json`,),);
            expect(written.branch,).toBe('feat/a-round',);
            expect(written.frame,).toBe('read-only-round',);
            expect(written.entry,).toEqual({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
              provider: 'rate-limit-fallback',
              model: 'writer',
            },);
            expect(written.prompt,).toContain('# The round a-round',);
            expect(written.prompt,).toContain('branch `feat/a-round`',);
            expect(written.prompt,).toContain('## Your task',);
            expect(written.prompt,).toContain(`the run's scratch folder is \`${HOME}/temp/agent/a-round-scratch/\``,);
          },
        },),
        it({
          name: 'holds every brief that waits on nothing at the next order, and gives a brief that waits no order at all',
          fn: async () => {
            /**
             What three briefs became.
             */
            const plan = planOf({
              briefs: [
                briefOf({
                  name: 'a-round',
                  kind: 'driver-host',
                  waitsFor: [],
                }),
                briefOf({
                  name: 'b-round',
                  kind: 'driver-host',
                  waitsFor: ['a-round',],
                }),
                briefOf({
                  name: 'c-round',
                  kind: 'driver-host',
                  waitsFor: [],
                }),
              ],
            },);
            expect(plan.briefs.map(function orderOf(brief,) {
              return brief.handled ? 'handled' : (brief.order ?? 'waiting');
            },),).toEqual([98, 'waiting', 99,],);
            expect(plan.nextFreeOrder,).toBe(100,);
          },
        },),
        it({
          name: 'writes a prompt for a brief that waits, and says which rounds it waits for',
          fn: async () => {
            /**
             What a waiting brief became.
             */
            const written = writtenOf({ brief: briefOf({
              name: 'b-round',
              kind: 'driver-host',
              waitsFor: ['a-round', 'z-round',],
            }), },);
            expect(written.waitsFor,).toEqual(['a-round', 'z-round',],);
            expect(written.line,).toBe(`b-round: prompt ${join(RUNS, 'b-round-prompt.md',)}, batch list ${join(RUNS, `batch-of-${DAY}-b-round.json`,)}, written and not held: it waits for a-round, z-round`,);
          },
        },),
        it({
          name: 'says where a held brief went, and the order it is held at',
          fn: async () => {
            expect(writtenOf({ brief: briefOf({
              name: 'a-round',
              kind: 'driver-host',
              waitsFor: [],
            }), },).line,).toBe(`a-round: prompt ${join(RUNS, 'a-round-prompt.md',)}, batch list ${join(RUNS, `batch-of-${DAY}-a-round.json`,)}, held at order 98 as 98-a-round`,);
          },
        },),
        it({
          name: 'writes nothing for a round the session has already handled, and takes no order for it',
          fn: async () => {
            /**
             What a file of two briefs became, the first of them already handled.
             */
            const plan = planOfABriefsFile({
              briefs: [
                briefOf({
                  name: 'a-round',
                  kind: 'driver-host',
                  waitsFor: [],
                }),
                briefOf({
                  name: 'b-round',
                  kind: 'driver-host',
                  waitsFor: [],
                }),
              ],
              firstOrder: 98,
              frameForADriverHost: 'read-only-round',
              alreadyHandled: ['a-round',],
              runsFolder: RUNS,
              day: DAY,
              checkoutFolder: CHECKOUT,
              home: HOME,
            },);
            expect(plan.briefs.map(function orderOrHandled(brief,) {
              return brief.handled ? 'handled' : (brief.order ?? 'waiting');
            },),).toEqual(['handled', 98,],);
            expect(plan.nextFreeOrder,).toBe(99,);
          },
        },),
        it({
          name: 'inserts no machine prefix into a wrapper round, because the prefix stands in the brief\'s own body',
          fn: async () => {
            /**
             A wrapper-rented brief whose body carries no prefix.
             */
            const brief = briefOf({
              name: 'w-round',
              kind: 'wrapper-rented',
              waitsFor: [],
            },);
            /**
             What it became.
             */
            const written = writtenOf({ brief, },);
            expect(written.frame,).toBe(WRAPPER_ROUND_FRAME,);
            expect(written.prompt,).toContain(brief.body.trim(),);
            expect(written.prompt,).not.toContain('--prefix',);
            expect(written.branch,).toBe('feat/w-round',);
          },
        },),
        it({
          name: 'names the provider and model the caller gives, when it gives any',
          fn: async () => {
            expect(writtenOf({
              brief: briefOf({
                name: 'a-round',
                kind: 'driver-host',
                waitsFor: [],
              }),
              provider: 'neuralwatt',
              model: 'nw-large',
            },).entry,).toEqual({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
              provider: 'neuralwatt',
              model: 'nw-large',
            },);
          },
        },),
        it({
          name: 'reads every frame this package ships as one a driver-host brief may take',
          fn: async () => {
            expect(ROUND_FRAME_NAMES.map(function frameFor(frame,) {
              return frameOfAKind({
                kind: 'driver-host',
                frameForADriverHost: frame,
              },);
            },),).toEqual([...ROUND_FRAME_NAMES,],);
          },
        },),
      ],
    },),
    describe({
      name: entryOfARound.name,
      children: [
        it({
          name: 'gives the entry the limits the caller names, and no limit it left out',
          fn: async () => {
            expect(entryOfARound({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
              cpuPercent: 200,
              tasks: 3_000,
              wall: 28_200,
              memory: '8G',
            },),).toEqual({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
              provider: 'rate-limit-fallback',
              model: 'writer',
              cpuPercent: 200,
              tasks: 3_000,
              wall: 28_200,
              memory: '8G',
            },);
            expect(entryOfARound({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
            },),).toEqual({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
              provider: 'rate-limit-fallback',
              model: 'writer',
            },);
          },
        },),
        it({
          name: 'names the provider the caller gives, and its model, and no provider of the package',
          fn: async () => {
            expect(entryOfARound({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
              provider: 'neuralwatt',
              model: 'nw-large',
            },),).toEqual({
              name: 'a-round',
              branch: 'feat/a-round',
              prompt: 'a-round-prompt.md',
              provider: 'neuralwatt',
              model: 'nw-large',
            },);
          },
        },),
      ],
    },),
  ],
},);
