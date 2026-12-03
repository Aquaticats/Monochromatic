/**
 The record of when a pass first saw a worktree at a run's name that no run folder claims: the folder the records live in, the
 record itself, the decision a later pass reads from it, the records a pass forgets, and the lines a pass prints about all of
 them.

 Every instant here is counted from the bound the owner set, read from the constant rather than typed, so a change to the bound
 moves the boundary these tests hold and breaks nothing else.

 @module
 */

import {
  mkdtemp,
  mkdir,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  UNCLAIMED_WORKTREE_BOUND_MILLISECONDS,
  decideSighting,
  dropSighting,
  lineOfDroppedSighting,
  lineOfSightingDecision,
  readSighting,
  sightingNamesIn,
  sightingRecordPathOf,
  sightingsFolderOf,
  sightingsToDrop,
  writeSighting,
} from '../dist/final/node/index.mjs';

/**
 The bound the owner set, which every instant in these tests is counted from.
 */
const THE_BOUND = UNCLAIMED_WORKTREE_BOUND_MILLISECONDS;

/**
 An instant a pass first saw a worktree in these tests. It is made up and stands for no program's output: only the relation
 between it and {@link THE_BOUND} is under test.
 */
const FIRST_SEEN = 1_700_000_000_000;

/**
 The instant the bound has run out when {@link FIRST_SEEN} is the first sighting.
 */
const AT_THE_BOUND = FIRST_SEEN + THE_BOUND;

/**
 A sentence a test hands the line as what git answered. It is made up and stands for no program's output: the line only carries
 whatever git said, which the probe of the removal is what reads in reality.
 */
const A_COMPLAINT = 'the folder holds work git will not delete';

/**
 The name a test gives the folder of a checkout.
 */
const CHECKOUT = '/repo';

/**
 Makes a disposable folder for one test.

 @returns the folder and the way to remove it
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-unclaimed-worktree-sightings-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 The record of one name inside a folder of a test's own.

 @param folder - the folder the records live in

 @param runName - the run name the record belongs to

 @returns where the record lies
 */
function recordIn({
  folder,
  runName,
}: {
  readonly folder: string;
  readonly runName: string;
},): string {
  return sightingRecordPathOf({
    sightingsFolder: folder,
    runName,
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: sightingsFolderOf.name,
      children: [
        it({
          name: 'puts the records below the checkout\'s own state folder, apart from the worktrees the launcher makes',
          fn: async () => {
            expect(sightingsFolderOf({ checkoutFolder: CHECKOUT, },),)
              .toBe('/repo/.claude/unclaimed-worktree-sightings',);
          },
        },),
      ],
    },),
    describe({
      name: sightingRecordPathOf.name,
      children: [
        it({
          name: 'names one record per run name inside that folder',
          fn: async () => {
            expect(sightingRecordPathOf({
              sightingsFolder: '/repo/.claude/unclaimed-worktree-sightings',
              runName: 'a-run',
            },),).toBe('/repo/.claude/unclaimed-worktree-sightings/a-run.json',);
          },
        },),
      ],
    },),
    describe({
      name: readSighting.name,
      children: [
        it({
          name: 'answers the instant a record holds',
          fn: async () => {
            await using folder = await makeFolder();
            await writeSighting({
              sightingsFolder: folder.path,
              runName: 'a-run',
              firstSeenAtMilliseconds: FIRST_SEEN,
            },);
            expect(await readSighting({ file: recordIn({ folder: folder.path, runName: 'a-run', },), },),)
              .toEqual({ firstSeenAtMilliseconds: FIRST_SEEN, },);
          },
        },),
        it({
          name: 'answers that no record is there when a pass has never seen the name',
          fn: async () => {
            await using folder = await makeFolder();
            expect(await readSighting({ file: recordIn({ folder: folder.path, runName: 'a-run', },), },),)
              .toEqual({ absent: true, },);
          },
        },),
        it({
          name: 'answers what it could not read, for a file that holds no record and for a path that is not an ordinary file',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The record of a name whose file was written by something else.
             */
            const written = recordIn({ folder: folder.path, runName: 'written-by-something-else', },);
            await writeFile(written, 'not the JSON a record holds\n',);
            expect(await readSighting({ file: written, },),)
              .toEqual({ problem: `${written} does not hold the JSON a record holds` },);
            /**
             The record of a name whose path holds a folder.
             */
            const heldByAFolder = recordIn({ folder: folder.path, runName: 'held-by-a-folder', },);
            await mkdir(heldByAFolder,);
            expect(await readSighting({ file: heldByAFolder, },),)
              .toEqual({ problem: `${heldByAFolder} is not an ordinary file, so reading it would wait for a writer that may never come.` },);
            /**
             The record of a name whose file holds JSON of another shape.
             */
            const anotherShape = recordIn({ folder: folder.path, runName: 'another-shape', },);
            await writeFile(anotherShape, '{"firstSeenAtMilliseconds":"yesterday"}\n',);
            expect(await readSighting({ file: anotherShape, },),)
              .toEqual({ problem: `${anotherShape} holds no firstSeenAtMilliseconds that is a number of milliseconds` },);
          },
        },),
      ],
    },),
    describe({
      name: writeSighting.name,
      children: [
        it({
          name: 'leaves one record and no temporary file, and a later pass replaces the record whole',
          fn: async () => {
            await using folder = await makeFolder();
            await writeSighting({
              sightingsFolder: folder.path,
              runName: 'a-run',
              firstSeenAtMilliseconds: FIRST_SEEN,
            },);
            await writeSighting({
              sightingsFolder: folder.path,
              runName: 'a-run',
              firstSeenAtMilliseconds: AT_THE_BOUND,
            },);
            expect(await readdir(folder.path,),).toEqual(['a-run.json',],);
            expect(await readSighting({ file: recordIn({ folder: folder.path, runName: 'a-run', },), },),)
              .toEqual({ firstSeenAtMilliseconds: AT_THE_BOUND, },);
          },
        },),
        it({
          name: 'makes the folder of the records when the checkout holds none yet',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             A folder of the records that is not there yet.
             */
            const sightingsFolder = join(folder.path, 'unclaimed-worktree-sightings',);
            await writeSighting({
              sightingsFolder,
              runName: 'a-run',
              firstSeenAtMilliseconds: FIRST_SEEN,
            },);
            expect(await readSighting({ file: recordIn({ folder: sightingsFolder, runName: 'a-run', },), },),)
              .toEqual({ firstSeenAtMilliseconds: FIRST_SEEN, },);
          },
        },),
      ],
    },),
    describe({
      name: dropSighting.name,
      children: [
        it({
          name: 'removes the record of a name, and answers nothing for a name that holds none',
          fn: async () => {
            await using folder = await makeFolder();
            await writeSighting({
              sightingsFolder: folder.path,
              runName: 'a-run',
              firstSeenAtMilliseconds: FIRST_SEEN,
            },);
            await dropSighting({ sightingsFolder: folder.path, runName: 'a-run', },);
            expect(await readdir(folder.path,),).toEqual([],);
            expect(await dropSighting({ sightingsFolder: folder.path, runName: 'a-run', },),).toBeUndefined();
          },
        },),
      ],
    },),
    describe({
      name: sightingNamesIn.name,
      children: [
        it({
          name: 'reads the name of every record, and leaves out a temporary file a killed pass left and a file that is no record',
          fn: async () => {
            expect(sightingNamesIn({
              entries: [
                'a-run.json',
                '.sighting-0123456789abcdef.tmp',
                'a-note.txt',
              ],
            },),).toEqual(['a-run',],);
          },
        },),
      ],
    },),
    describe({
      name: decideSighting.name,
      children: [
        it({
          name: 'records a worktree no run folder claims at its first sighting, and keeps it one moment before the bound',
          fn: async () => {
            expect(decideSighting({
              claimed: false,
              record: { absent: true, },
              now: FIRST_SEEN,
              boundMilliseconds: THE_BOUND,
              inUseFolder: '',
            },),).toEqual({
              action: 'first-sighting',
              firstSeenAtMilliseconds: FIRST_SEEN,
            },);
            expect(decideSighting({
              claimed: false,
              record: { firstSeenAtMilliseconds: FIRST_SEEN, },
              now: AT_THE_BOUND - 1,
              boundMilliseconds: THE_BOUND,
              inUseFolder: '',
            },),).toEqual({
              action: 'keep-before-bound',
              firstSeenAtMilliseconds: FIRST_SEEN,
            },);
          },
        },),
        it({
          name: 'removes it at the bound',
          fn: async () => {
            expect(decideSighting({
              claimed: false,
              record: { firstSeenAtMilliseconds: FIRST_SEEN, },
              now: AT_THE_BOUND,
              boundMilliseconds: THE_BOUND,
              inUseFolder: '',
            },),).toEqual({
              action: 'remove',
              firstSeenAtMilliseconds: FIRST_SEEN,
            },);
          },
        },),
        it({
          name: 'keeps it for the next pass at the bound while a process has its working folder inside it',
          fn: async () => {
            expect(decideSighting({
              claimed: false,
              record: { firstSeenAtMilliseconds: FIRST_SEEN, },
              now: AT_THE_BOUND,
              boundMilliseconds: THE_BOUND,
              inUseFolder: '/repo/.claude/worktrees/pi-a-run/package',
            },),).toEqual({
              action: 'keep-while-in-use',
              firstSeenAtMilliseconds: FIRST_SEEN,
              folder: '/repo/.claude/worktrees/pi-a-run/package',
            },);
          },
        },),
        it({
          name: 'keeps it when the record of its first sighting cannot be read, however long it has stood',
          fn: async () => {
            expect(decideSighting({
              claimed: false,
              record: { problem: 'the record is a folder', },
              now: AT_THE_BOUND * 2,
              boundMilliseconds: THE_BOUND,
              inUseFolder: '',
            },),).toEqual({
              action: 'keep-unreadable-record',
              problem: 'the record is a folder',
            },);
          },
        },),
        it({
          name: 'records nothing for a worktree a run folder claims',
          fn: async () => {
            expect(decideSighting({
              claimed: true,
              record: { absent: true, },
              now: FIRST_SEEN,
              boundMilliseconds: THE_BOUND,
              inUseFolder: '',
            },),).toEqual({ action: 'claimed', },);
          },
        },),
      ],
    },),
    describe({
      name: sightingsToDrop.name,
      children: [
        it({
          name: 'drops the record of a name a run folder claims now, and of a name whose worktree is gone, and keeps the record of a worktree still standing unclaimed',
          fn: async () => {
            expect(sightingsToDrop({
              names: [
                'claimed-now',
                'gone',
                'still-there',
              ],
              seenNames: [
                'claimed-now',
                'still-there',
              ],
              claimedNames: ['claimed-now',],
            },),).toEqual([
              {
                runName: 'claimed-now',
                because: 'claimed',
              },
              {
                runName: 'gone',
                because: 'gone',
              },
            ],);
          },
        },),
      ],
    },),
    describe({
      name: lineOfSightingDecision.name,
      children: [
        it({
          name: 'names the instant a worktree first seen is due to be removed',
          fn: async () => {
            expect(lineOfSightingDecision({
              runName: 'a-run',
              decision: {
                action: 'first-sighting',
                firstSeenAtMilliseconds: FIRST_SEEN,
              },
            },),).toBe(
              'a-run: no run folder of that name claims the worktree, so a pass saw it first at '
                + `${new Date(FIRST_SEEN,).toISOString()}; it is removed at ${new Date(AT_THE_BOUND,).toISOString()} `
                + 'unless a run folder of that name claims it',
            );
          },
        },),
        it({
          name: 'names the worktree it removed and why the bound had run out',
          fn: async () => {
            expect(lineOfSightingDecision({
              runName: 'a-run',
              decision: {
                action: 'removed',
                firstSeenAtMilliseconds: FIRST_SEEN,
                status: 0,
                complaint: '',
              },
            },),).toBe(
              'a-run: removed the worktree, because no run folder of that name has claimed it since '
                + `${new Date(FIRST_SEEN,).toISOString()}, when a pass first saw it`,
            );
          },
        },),
        it({
          name: 'says what git answered when the worktree could not be removed',
          fn: async () => {
            expect(lineOfSightingDecision({
              runName: 'a-run',
              decision: {
                action: 'removed',
                firstSeenAtMilliseconds: FIRST_SEEN,
                status: 128,
                complaint: A_COMPLAINT,
              },
            },),).toBe(
              'a-run: left alone, because no run folder of that name has claimed the worktree since '
                + `${new Date(FIRST_SEEN,).toISOString()}, when a pass first saw it, and git could not remove it `
                + `(status 128: ${A_COMPLAINT})`,
            );
          },
        },),
        it({
          name: 'says the worktree would be removed when the pass may not remove anything',
          fn: async () => {
            expect(lineOfSightingDecision({
              runName: 'a-run',
              decision: {
                action: 'remove',
                firstSeenAtMilliseconds: FIRST_SEEN,
              },
            },),).toBe(
              'a-run: would remove the worktree, because no run folder of that name has claimed it since '
                + `${new Date(FIRST_SEEN,).toISOString()}, when a pass first saw it`,
            );
          },
        },),
        it({
          name: 'names the folder a process works in, and the record a pass could not read',
          fn: async () => {
            expect(lineOfSightingDecision({
              runName: 'a-run',
              decision: {
                action: 'keep-while-in-use',
                firstSeenAtMilliseconds: FIRST_SEEN,
                folder: '/repo/.claude/worktrees/pi-a-run',
              },
            },),).toBe(
              'a-run: left alone, no run folder of that name claims the worktree and a process still works in '
                + '/repo/.claude/worktrees/pi-a-run, so it waits for the next pass',
            );
            expect(lineOfSightingDecision({
              runName: 'a-run',
              decision: {
                action: 'keep-unreadable-record',
                problem: 'the record is a folder',
              },
            },),).toBe(
              'a-run: left alone, the record of when a pass first saw the worktree cannot be read '
                + '(the record is a folder), so it is kept',
            );
            expect(lineOfSightingDecision({
              runName: 'a-run',
              decision: {
                action: 'keep-before-bound',
                firstSeenAtMilliseconds: FIRST_SEEN,
              },
            },),).toBe(
              'a-run: left alone, no run folder of that name claims the worktree and a pass first saw it at '
                + `${new Date(FIRST_SEEN,).toISOString()}, so it is removed at ${new Date(AT_THE_BOUND,).toISOString()} `
                + 'unless a run folder of that name claims it',
            );
          },
        },),
      ],
    },),
    describe({
      name: lineOfDroppedSighting.name,
      children: [
        it({
          name: 'says which record a pass dropped, and which of the two reasons dropped it',
          fn: async () => {
            expect(lineOfDroppedSighting({
              dropped: {
                runName: 'a-run',
                because: 'claimed',
              },
            },),).toBe(
              'a-run: dropped the record of when a pass first saw its worktree, because a run folder of that name claims it now',
            );
            expect(lineOfDroppedSighting({
              dropped: {
                runName: 'a-run',
                because: 'gone',
              },
            },),).toBe(
              'a-run: dropped the record of when a pass first saw its worktree, because its worktree is gone',
            );
          },
        },),
      ],
    },),
  ],
},);
