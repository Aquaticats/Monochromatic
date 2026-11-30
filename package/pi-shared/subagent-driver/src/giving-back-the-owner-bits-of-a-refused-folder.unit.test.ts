/**
 The owner bits of a refused folder, given back so a removal can go on: which folders are given read, write and enter, which keep
 their mode and why, and how far a walk of a refused entry reaches.

 Every folder here is one of this test's own under the harness's scratch root, and every mode it leaves at `0o100` is given back before
 the folder is removed, so nothing this suite makes survives it.

 @module
 */

import {
  chmod,
  lstat,
  mkdir,
  mkdtemp,
  readdir,
  rm,
  writeFile,
} from 'node:fs/promises';
import type { Stats, } from 'node:fs';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type BitsOfAFolder,
  giveBackOwnerBitsInside,
  giveBackOwnerBitsOf,
  modeShownAs,
} from '../dist/final/node/index.mjs';

/**
 The owner bits a removal needs, which a folder of `0o100` lacks.
 */
const OWNER_BITS = 0o700;

/**
 A home directory of one test's own, under the harness's scratch root, with the folder its refusal is about.

 @returns the home, the filesystem it is on, and the folder the container build's leftover sits in

 @example
 ```ts
 await using home = await makeHome();
 ```
 */
async function makeHome(): Promise<{
  readonly home: string;
  readonly device: number;
  readonly entry: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  /**
   The home directory, under the harness's scratch root rather than the system's temporary folder.
   */
  const home = await mkdtemp(join(scratchRoot(), 'owner-bits-',),);
  /**
   What the home is, which says the filesystem every folder of the fixture is on.
   */
  const shown = await lstat(home,);
  return {
    home,
    device: shown.dev,
    entry: join(
      home,
      'temporary-files-pi-wrote',
    ),
    async [Symbol.asyncDispose]() {
      // A folder still at `0o100` with a file inside it is one this test's own removal could not reach, so the bits are given back
      // first: no test leaves a folder under the harness's scratch root that nothing can remove.
      await giveBackOwnerBitsInside({
        entry: home,
        device: shown.dev,
        accountUid: process.geteuid?.() ?? 0,
      },);
      await rm(
        home,
        { recursive: true, force: true, },
      );
    },
  };
}

/**
 Writes the folder the issue reports: a container build's leftover, its leaf folder carrying the mode that keeps a removal out.

 @param entry - the entry a container build left

 @param leafMode - the mode the leaf folder carries

 @returns the leaf folder's own path

 @example
 ```ts
 const leaf = await writeTheLeftover({ entry: '/a/temporary-files-pi-wrote', leafMode: 0o100 });
 ```
 */
async function writeTheLeftover({
  entry,
  leafMode,
}: {
  readonly entry: string;
  readonly leafMode: number;
},): Promise<string> {
  const leaf = join(
    entry,
    'buildah123',
    'mnt',
  );
  await mkdir(
    leaf,
    { recursive: true, },
  );
  await writeFile(
    join(
      leaf,
      'inside.txt',
    ),
    'a file a container build left in its mount folder\n',
  );
  await chmod(
    leaf,
    leafMode,
  );
  return leaf;
}

await describe({
  name: '',
  children: [
    describe({
      name: giveBackOwnerBitsInside.name,
      children: [
        it({
          name: 'gives the entry\'s unreadable leaf folder its owner bits back, and leaves the folders that already have them alone',
          fn: async () => {
            await using home = await makeHome();
            /**
             The leaf folder the container build left, which carries the mode the issue reports.
             */
            const leaf = await writeTheLeftover({
              entry: home.entry,
              leafMode: 0o100,
            },);
            const fixed = await giveBackOwnerBitsInside({
              entry: home.entry,
              device: home.device,
              accountUid: process.geteuid?.() ?? 0,
            },);
            expect(fixed.given,).toEqual([{
              folder: leaf,
              was: 0o100,
              now: OWNER_BITS,
            },],);
            expect(fixed.stands,).toEqual([],);
            // The promise the issue asks for: the folder a removal could not list is one a removal lists now.
            expect((await readdir(leaf,)).toSorted(),).toEqual(['inside.txt',],);
          },
        },),
        it({
          name: 'reaches a folder that is nested inside one it gives back its bits to',
          fn: async () => {
            await using home = await makeHome();
            /**
             The leaf folder the container build left.
             */
            const leaf = await writeTheLeftover({
              entry: home.entry,
              leafMode: 0o100,
            },);
            /**
             A folder of a second layer inside the leaf, which carries the same mode and holds a file of its own.
             */
            const deeper = join(
              leaf,
              'layer',
            );
            await chmod(
              leaf,
              OWNER_BITS,
            );
            await mkdir(
              deeper,
              { recursive: true, },
            );
            await writeFile(
              join(
                deeper,
                'layer.txt',
              ),
              'a file of a second layer\n',
            );
            await chmod(
              leaf,
              0o100,
            );
            await chmod(
              deeper,
              0o100,
            );
            const fixed = await giveBackOwnerBitsInside({
              entry: home.entry,
              device: home.device,
              accountUid: process.geteuid?.() ?? 0,
            },);
            expect(fixed.given.map(function folderOf(given,) {
              return given.folder;
            },)
              .toSorted(),).toEqual([deeper, leaf,].toSorted(),);
            expect(fixed.stands,).toEqual([],);
          },
        },),
        it({
          name: 'keeps the mode of a folder another account owns, and says whose it is',
          fn: async () => {
            await using home = await makeHome();
            const leaf = await writeTheLeftover({
              entry: home.entry,
              leafMode: 0o100,
            },);
            // A uid no folder of this machine's account carries, which stands for a folder a container wrote as another account: no
            // test here may make a folder of a uid it does not have, so the account the walk is told about is the fixture.
            const fixed = await giveBackOwnerBitsInside({
              entry: home.entry,
              device: home.device,
              accountUid: (process.geteuid?.() ?? 0) + 1,
            },);
            expect(fixed.given,).toEqual([],);
            expect(fixed.stands.join('\n',),).toContain('is not this account\'s to give back',);
            expect(fixed.stands.join('\n',),).toContain(leaf,);
            expect((await lstat(leaf,)).mode & OWNER_BITS,).toBe(0o100,);
          },
        },),
        it({
          name: 'keeps the mode of a folder on another filesystem, which a mount put there, and touches nothing of it',
          fn: async () => {
            await using home = await makeHome();
            const leaf = await writeTheLeftover({
              entry: home.entry,
              leafMode: 0o100,
            },);
            // A device number no folder of the fixture is on, which stands for a folder a mount put inside the run's own: a test may
            // not mount anything on this machine, so the filesystem the walk is told about is the fixture.
            const fixed = await giveBackOwnerBitsInside({
              entry: home.entry,
              device: home.device + 1,
              accountUid: process.geteuid?.() ?? 0,
            },);
            expect(fixed.given,).toEqual([],);
            expect(fixed.stands.join('\n',),).toContain('is on another filesystem',);
            expect((await lstat(leaf,)).mode & OWNER_BITS,).toBe(0o100,);
          },
        },),
        it({
          name: 'keeps the mode of a folder whose mode the operating system refuses to change, and says what it answered',
          fn: async () => {
            /**
             The kernel's own folder for this process, which this account owns, carries mode `0o555`, and whose mode no account may
             change: `chmod` answers `EPERM` for it on this machine (measured 2026-11-30, `/proc/self/task`, `uid 1000`, mode `0o555`),
             so it stands for a folder a filesystem guards some other way than ownership.
             */
            const guarded = '/proc/self/task';
            const shown = await lstat(guarded,);
            expect(shown.uid,).toBe(process.geteuid?.() ?? 0,);
            const fixed = await giveBackOwnerBitsInside({
              entry: guarded,
              device: shown.dev,
              accountUid: process.geteuid?.() ?? 0,
            },);
            expect(fixed.given,).toEqual([],);
            expect(fixed.stands.join('\n',),).toContain('refused to change',);
            expect(fixed.stands.join('\n',),).toContain('EPERM',);
          },
        },),
        it({
          name: 'skips a file, which carries no mode a removal reads',
          fn: async () => {
            await using home = await makeHome();
            /**
             A file where an entry a removal refused would be, since a removal unlinks it by naming the folder it is in.
             */
            const file = join(
              home.entry,
              'a-file.txt',
            );
            await mkdir(
              home.entry,
              { recursive: true, },
            );
            await writeFile(
              file,
              'a file a build left\n',
            );
            const fixed = await giveBackOwnerBitsInside({
              entry: file,
              device: home.device,
              accountUid: process.geteuid?.() ?? 0,
            },);
            expect(fixed.given,).toEqual([],);
            expect(fixed.stands,).toEqual([],);
            // The file's own mode is what it was, since a removal never reads it.
            expect((await lstat(file,)).mode & OWNER_BITS,).toBe(0o600,);
          },
        },),
        it({
          name: 'says what the operating system answered for an entry that is not there',
          fn: async () => {
            await using home = await makeHome();
            const fixed = await giveBackOwnerBitsInside({
              entry: join(
                home.home,
                'not-there',
              ),
              device: home.device,
              accountUid: process.geteuid?.() ?? 0,
            },);
            expect(fixed.given,).toEqual([],);
            expect(fixed.stands.join('\n',),).toContain('could not be read',);
            expect(fixed.stands.join('\n',),).toContain('ENOENT',);
          },
        },),
      ],
    },),
    describe({
      name: giveBackOwnerBitsOf.name,
      children: [
        it({
          name: 'gives a folder of mode 0o100 its owner bits back, saying the mode it carried and the mode it carries now',
          fn: async () => {
            await using home = await makeHome();
            const leaf = await writeTheLeftover({
              entry: home.entry,
              leafMode: 0o100,
            },);
            const given = await giveBackOwnerBitsOf({
              folder: leaf,
              shown: await lstat(leaf,),
              device: home.device,
              accountUid: process.geteuid?.() ?? 0,
            },);
            expect(given,).toEqual({
              kind: 'given',
              bits: {
                folder: leaf,
                was: 0o100,
                now: OWNER_BITS,
              },
            },);
            expect((await lstat(leaf,)).mode & OWNER_BITS,).toBe(OWNER_BITS,);
          },
        },),
        it({
          name: 'gives nothing back to a folder that already carries every owner bit, or to a file',
          fn: async () => {
            await using home = await makeHome();
            const leaf = await writeTheLeftover({
              entry: home.entry,
              leafMode: OWNER_BITS,
            },);
            /**
             What the folder that already carries the bits answers.
             */
            const settled: Stats = await lstat(leaf,);
            expect(await giveBackOwnerBitsOf({
              folder: leaf,
              shown: settled,
              device: home.device,
              accountUid: process.geteuid?.() ?? 0,
            },),).toEqual({ kind: 'settled', });
            /**
             A file inside the leaf folder, whose own mode a removal never reads.
             */
            const file = join(
              leaf,
              'inside.txt',
            );
            expect(await giveBackOwnerBitsOf({
              folder: file,
              shown: await lstat(file,),
              device: home.device,
              accountUid: process.geteuid?.() ?? 0,
            },),).toEqual({ kind: 'settled', });
          },
        },),
        it({
          name: 'answers with the sentence that says whose a folder of another account is',
          fn: async () => {
            await using home = await makeHome();
            const leaf = await writeTheLeftover({
              entry: home.entry,
              leafMode: 0o100,
            },);
            /**
             What the call answered, which the caller prints the sentence of.
             */
            const answered: BitsOfAFolder = await giveBackOwnerBitsOf({
              folder: leaf,
              shown: await lstat(leaf,),
              device: home.device,
              accountUid: (process.geteuid?.() ?? 0) + 1,
            },);
            expect(answered.kind,).toBe('stands',);
            /**
             The sentence the caller prints, which only a folder that keeps its mode carries.
             */
            const stands = (answered.kind === 'stands') ? answered.stands : '';
            expect(stands,).toContain(leaf,);
            expect(stands,).toContain('is not this account\'s to give back',);
          },
        },),
      ],
    },),
    describe({
      name: modeShownAs.name,
      children: [
        ...([0o100, OWNER_BITS, 0o000,] as const).map(function ofAMode(mode,) {
          return it({
            name: `writes ${mode.toString(8,)} the way stat prints it`,
            fn: async () => {
              expect(modeShownAs({ mode, },),).toBe(`0o${mode.toString(8,)}`,);
            },
          },);
        },),
      ],
    },),
  ],
},);
