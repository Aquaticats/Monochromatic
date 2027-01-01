/**
 Guards the disk work of moving a build into its output folder: one rename and one folder creation for each file, and
 nothing that grows faster than the number of files. A built site holds thousands.

 The work is counted under `strace`, not timed: a fast drive hides it.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import { pathToFileURL, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { countDiskWork, } from '@monochromatic-dev/test-harness-core/ts/count-disk-work-of-a-run.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 The built module under test.
 */
const BUILT_MODULE = pathToFileURL(join(import.meta.dirname, '..', 'dist', 'final', 'node', 'build-beside-and-move-in.mjs',),).href;

/**
 Files of the smaller run.
 */
const FEW_FILES = 40;

/**
 Files of the larger run.
 */
const MANY_FILES = 400;

/**
 Folders the files are spread over, the same in both runs.
 */
const FOLDERS = 4;

/**
 Calls that change the drive for one file moved: making its folder, which is there already for all but the first, and the
 rename, which names both folders.
 */
const MOST_CHANGES_PER_FILE = 3;

/**
 Move a number of prepared files into a folder in a process of its own and count what it did there.

 @param files - how many

 @returns calls on paths under the two folders, by kind
 */
async function workOfMoving(files: number,): Promise<{
  readonly changes: number;
  readonly stats: number;
  readonly listings: number;
  readonly opens: number;
}> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'disk-work-of-moving-',),);
  /**
   The folder's one name, as the kernel gives it.
   */
  const root = await realpath(directory.path,);
  /**
   Folder the files are in.
   */
  const from = join(root, 'from',);
  /**
   Folder they are moved into.
   */
  const into = join(root, 'into',);
  /**
   Names of the files.
   */
  const names = Array.from({ length: files, }, function nameOf(_unused, index,) {
    return `folder-${String(index % FOLDERS,)}/file-${String(index,)}.txt`;
  },);
  await Promise.all(Array.from({ length: FOLDERS, }, async function makeFolder(_unused, index,) {
    await mkdir(join(from, `folder-${String(index,)}`,), { recursive: true, },);
  },),);
  await Promise.all(names.map(async function writeOne(name,) {
    await writeFile(join(from, name,), name,);
  },),);
  /**
   What the run did under the fixture's folder.
   */
  const run = await countDiskWork({
    command: process.execPath,
    args: [
      '--input-type=module',
      '--eval',
      `import { moveFilesIntoPlace } from '${BUILT_MODULE}';
await moveFilesIntoPlace({ ...JSON.parse(process.argv[1]), movedLast: (name) => name.endsWith('7.txt') });`,
      JSON.stringify({ from, into, names, },),
    ],
    env: process.env,
    cwd: root,
    folders: [root,],
  },);
  /**
   Sum of one kind of call over every path.

   @param kind - which calls

   @returns how many
   */
  function total(kind: 'changes' | 'stats' | 'listings' | 'opens',): number {
    return [...run.paths.values(),].reduce(function add(sum, work,) {
      return sum + work[kind];
    }, 0,);
  }
  return {
    changes: total('changes',),
    stats: total('stats',),
    listings: total('listings',),
    opens: total('opens',),
  };
}

await describe({
  name: 'the disk work of moving a build into place',
  concurrency: 1,
  children: [
    it({
      name: 'is a few changes for each file and no look, listing or read of any',
      fn: async function costsOneRenameAFile(): Promise<void> {
        /**
         What moving few and many files did.
         */
        const [few, many,] = [await workOfMoving(FEW_FILES,), await workOfMoving(MANY_FILES,),] as const;
        expect(few.changes,).toBeGreaterThanOrEqual(FEW_FILES,);
        expect(many.changes,).toBeLessThanOrEqual(MANY_FILES * MOST_CHANGES_PER_FILE,);
        // Looking, listing and opening do not grow with the files at all.
        expect([many.stats, many.listings, many.opens,],).toStrictEqual([few.stats, few.listings, few.opens,],);
      },
    },),
  ],
},);
