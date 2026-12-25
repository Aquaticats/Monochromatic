/**
 Guards a build of several steps that is collected beside its output folder and then moved in: nothing of the last build
 goes before the new file for it is there, a failed build changes nothing, and what the new build no longer makes is
 gone at the end.

 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  buildBesideAndMoveIn,
  moveFilesIntoPlace,
  NothingWasBuiltError,
} from '../dist/final/node/build-beside-and-move-in.mjs';
import { clientConfig, } from '../dist/final/node/index.client.mjs';

//region Fixtures

/**
 Files of a folder by their text.
 */
type Files = Readonly<Record<string, string>>;

/**
 What the last build of the fixture left: a page, a script in a folder, and two things the next build does not make.
 */
const LAST: Files = {
  'index.html': 'last page',
  'assets/script-old.js': 'old script',
  'gone/deeper/note.txt': 'no longer made',
  'style.css': 'last style',
};

/**
 What the next build makes.
 */
const NEXT: Files = {
  'index.html': 'next page',
  'assets/script-new.js': 'new script',
  'style.css': 'next style',
};

/**
 Write files into a folder.

 @param folder - folder

 @param files - texts by name
 */
async function writeInto({
  folder,
  files,
}: {
  readonly folder: string;
  readonly files: Files;
},): Promise<void> {
  await Promise.all(Object.entries(files,)
    .map(async function writeOne([name, text,],) {
      await mkdir(dirname(join(folder, name,),), { recursive: true, },);
      await writeFile(join(folder, name,), text,);
    },),);
}

/**
 Every file of a folder with its text.

 @param folder - folder

 @returns texts by name
 */
async function filesIn(folder: string,): Promise<Files> {
  /**
   Entries at any depth.
   */
  const entries = await readdir(folder, { recursive: true, withFileTypes: true, },);
  /**
   Each file's name with its text.
   */
  const read = await Promise.all(entries.filter(function isFile(entry,) {
    return !entry.isDirectory();
  },)
    .map(async function withText(entry,) {
      /**
       Path of the file.
       */
      const path = join(entry.parentPath, entry.name,);
      return [
        path.slice(folder.length + 1,),
        await readFile(path, 'utf8',),
      ] as const;
    },),);
  return Object.fromEntries(read,);
}

/**
 Run a case in a folder of its own, whose `out` folder holds the last build.

 @param check - the case
 */
async function withABuiltFolder(
  check: (built: {
    readonly root: string;
    readonly output: string;
  },) => Promise<void>,
): Promise<void> {
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'build-beside-',),);
  /**
   Output folder.
   */
  const output = join(directory.path, 'out',);
  await writeInto({ folder: output, files: LAST, },);
  await check({ root: directory.path, output, },);
}

/**
 Build the next files into the folder given.

 @param folder - folder the build writes into
 */
async function buildNext(folder: string,): Promise<void> {
  await writeInto({ folder, files: NEXT, },);
}

//endregion Fixtures

await describe({
  name: 'a build of several steps that is moved into its output folder',
  children: [
    it({
      name: 'keeps every file of the last build while the steps run, then holds exactly what was built',
      fn: async function keepsTheLastBuild(): Promise<void> {
        await withABuiltFolder(async function check({ root, output, },) {
          await buildBesideAndMoveIn({
            finalFolder: output,
            build: async function twoSteps(folder: string,) {
              await writeInto({ folder, files: NEXT, },);
              // A second step reads and changes what the first wrote, as fingerprinting does.
              expect(await filesIn(output,),).toStrictEqual(LAST,);
            },
          },);
          expect(await filesIn(output,),).toStrictEqual(NEXT,);
          // Folders left empty are gone too, and so is the folder the build collected in.
          expect((await readdir(output,)).toSorted(),).toStrictEqual(['assets', 'index.html', 'style.css',],);
          expect(await readdir(root,),).toStrictEqual(['out',],);
        },);
      },
    },),
    it({
      name: 'leaves the last build as it was and nothing beside it when a step fails',
      fn: async function failedBuildChangesNothing(): Promise<void> {
        await withABuiltFolder(async function check({ root, output, },) {
          await expect(buildBesideAndMoveIn({
            finalFolder: output,
            build: async function failsHalfway(folder: string,) {
              await writeInto({ folder, files: { 'index.html': 'half', }, },);
              throw new Error('the second step failed',);
            },
          },),).rejects.toThrow('the second step failed',);
          expect(await filesIn(output,),).toStrictEqual(LAST,);
          expect(await readdir(root,),).toStrictEqual(['out',],);
        },);
      },
    },),
    it({
      name: 'refuses a build whose steps wrote nothing where they were told to',
      fn: async function refusesAnEmptyBuild(): Promise<void> {
        await withABuiltFolder(async function check({ output, },) {
          await expect(buildBesideAndMoveIn({
            finalFolder: output,
            build: async function writesElsewhere() {},
          },),).rejects.toThrow(NothingWasBuiltError,);
          expect(await filesIn(output,),).toStrictEqual(LAST,);
        },);
      },
    },),
    it({
      name: 'moves no file said to be last while another cannot be moved',
      fn: async function lastMeansLast(): Promise<void> {
        await withABuiltFolder(async function check({ root, output, },) {
          /**
           Folder the files are moved from, which holds the page and not the script that is named beside it.
           */
          const from = join(root, 'collected',);
          await writeInto({ folder: from, files: { 'index.html': 'next page', }, },);
          await expect(moveFilesIntoPlace({
            from,
            into: output,
            names: ['index.html', 'missing.js',],
            movedLast: function isPage(name: string,) {
              return name.endsWith('.html',);
            },
          },),).rejects.toThrow('ENOENT',);
          expect(await filesIn(output,),).toStrictEqual(LAST,);
          expect(await filesIn(from,),).toStrictEqual({ 'index.html': 'next page', },);
        },);
      },
    },),
    it({
      name: 'puts a folder where the last build had a file, and a file where it had a folder',
      fn: async function changesKind(): Promise<void> {
        await withABuiltFolder(async function check({ output, },) {
          /**
           The page becomes a folder, and the folder of assets becomes a file.
           */
          const swapped: Files = {
            'index.html/en.html': 'page in a folder',
            'index.html/fr.html': 'page in the same folder',
            assets: 'now one file',
          };
          await buildBesideAndMoveIn({
            finalFolder: output,
            build: async function writeSwapped(folder: string,) {
              await writeInto({ folder, files: swapped, },);
            },
          },);
          expect(await filesIn(output,),).toStrictEqual(swapped,);
        },);
      },
    },),
    it({
      name: 'lets two builds of one folder run at once',
      fn: async function twoAtOnce(): Promise<void> {
        await withABuiltFolder(async function check({ root, output, },) {
          await Promise.all([
            buildBesideAndMoveIn({ finalFolder: output, build: buildNext, },),
            buildBesideAndMoveIn({ finalFolder: output, build: buildNext, },),
          ],);
          expect(await filesIn(output,),).toStrictEqual(NEXT,);
          expect(await readdir(root,),).toStrictEqual(['out',],);
        },);
      },
    },),
    it({
      name: 'leaves alone what is not the build\'s in the output folder',
      fn: async function leavesOthersAlone(): Promise<void> {
        await withABuiltFolder(async function check({ output, },) {
          await buildBesideAndMoveIn({
            finalFolder: output,
            build: buildNext,
            leftAlone: function isOfAnotherTask(name: string,): boolean {
              return (name === 'gone') || name.startsWith('gone/',);
            },
          },);
          expect(await filesIn(output,),).toStrictEqual({ ...NEXT, 'gone/deeper/note.txt': 'no longer made', },);
        },);
      },
    },),
    it({
      name: 'removes what a build whose process has ended left beside the folder',
      fn: async function clearsEndedBuilds(): Promise<void> {
        await withABuiltFolder(async function check({ root, output, },) {
          // A process number above the largest Linux gives, so no process has it.
          await writeInto({ folder: join(root, '.out.building-999999999-left',), files: { 'a.txt': 'left', }, },);
          await buildBesideAndMoveIn({ finalFolder: output, build: buildNext, },);
          expect(await readdir(root,),).toStrictEqual(['out',],);
        },);
      },
    },),
    it({
      name: 'lets a client build write into a folder the caller names',
      fn: async function clientFolder(): Promise<void> {
        await using directory = await mkdtempDisposable(join(scratchRoot(), 'client-folder-',),);
        /**
         Output folder the caller names.
         */
        const outputDir = join(directory.path, 'collected', 'client',);
        /**
         Config for that folder.
         */
        const config = clientConfig({ outputDir, },);
        /**
         Where the bundler is told to write: a folder beside the one named, from which each file is renamed in.
         */
        const written = (Array.isArray(config.output,) ? config.output[0] : config.output)?.dir ?? '';
        expect(dirname(written,),).toBe(dirname(outputDir,),);
        /**
         What the name of that folder starts with.
         */
        const start = join(dirname(outputDir,), '.client.building-',);
        expect(written.startsWith(start,),).toBe(true,);
      },
    },),
  ],
},);
