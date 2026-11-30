/**
 This run's own copy of the guard: the bytes it holds, the package its entry imports, the manifest that answers that import, the digest
 of the whole copy, and the record of the commit it was made from.

 The folder it is copied from here is a fixture under the harness's scratch root, so no test reads this package's source as its subject
 and no test depends on what the checkout holds today. The fixture is a repository of its own, which is what lets the record's commit be
 compared with one git answers for it.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  chmod,
  cp,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  readlink,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  ARMED_FROM_FILE_NAME,
  copyOfTheGuardMadeIn,
  FILES_THE_GUARDS_COPY_HOLDS,
  GUARD_ENTRY_FILE_NAME,
  PACKAGES_THE_GUARDS_COPY_HOLDS,
  THE_GUARDS_SOURCE_FOLDER_NAME,
} from '../dist/final/node/index.mjs';
import { THE_PACKAGES_THE_GUARD_IMPORTS_FOLDER_NAME, } from '../dist/final/node/index.mjs';

/**
 The folder of one test's own: the guard's source as a fixture, and a folder to copy it into.
 */
type TestFolders = {
  /**
   The folder this test owns.
   */
  readonly folder: string;

  /**
   The fixture standing where this package's own source stands when a run is armed.
   */
  readonly sourceFolder: string;

  /**
   The guard's folder inside a run folder, which the copy is made in.
   */
  readonly guardFolder: string;

  /**
   Removes the folder however the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a fixture holding the guard's files, and the folder a run's copy goes in.

 @param name - the folder's own name, so a reader of the scratch root knows which test left it

 @param isARepository - whether the fixture is a git repository, which is what makes a commit readable

 @returns the folders of this test

 @example
 ```ts
 await using folders = await makeTestFolders('copies-the-bytes', true);
 ```
 */
async function makeTestFolders(name: string, isARepository: boolean,): Promise<TestFolders> {
  /**
   The folder this test owns.
   */
  const folder = await mkdtemp(join(scratchRoot(), `guards-copy-${name}-`,),);
  /**
   The fixture standing where this package's source stands.
   */
  const sourceFolder = join(folder, 'a-checkouts-source',);
  /**
   The guard's folder inside a run folder.
   */
  const guardFolder = join(
    folder,
    'the-run',
    'stand-ins-for-the-system-manager',
  );
  await mkdir(sourceFolder, { recursive: true, },);
  await mkdir(guardFolder, { recursive: true, },);
  await Promise.all(FILES_THE_GUARDS_COPY_HOLDS.map(async function copyOne(file,) {
    await cp(
      join(import.meta.dirname, file,),
      join(sourceFolder, file,),
    );
  },));
  await chmod(join(sourceFolder, GUARD_ENTRY_FILE_NAME,), 0o700,);
  if (isARepository) {
    for (const words of [
      ['init', '--quiet',],
      ['add', '--', ...FILES_THE_GUARDS_COPY_HOLDS,],
      [
        '-c',
        'user.name=a fixture',
        '-c',
        'user.email=fixture@example.invalid',
        'commit',
        '--quiet',
        '--no-gpg-sign',
        '--no-verify',
        '--message=the guard a fixture holds',
        '--',
        ...FILES_THE_GUARDS_COPY_HOLDS,
      ],
    ]) {
      const git = spawnSync(
        'git',
        words,
        { cwd: sourceFolder, encoding: 'utf8', },
      );
      if (git.status !== 0) {
        throw new Error(`the fixture's own repository could not be made: git ${words.join(' ',)} answered ${String(git.status,)}: ${git.stderr}`,);
      }
    }
  }
  return {
    folder,
    sourceFolder,
    guardFolder,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 Reads every import a file of the copy writes, which is what the copy has to hold.

 Only a line that begins an `import` or an `export` is read, so a path named in a comment is not mistaken for one.

 @param text - the file's own text

 @returns every specifier the file imports or re-exports

 @example
 ```ts
 const specifiers = specifiersIn(`import { a } from './a.ts';`);
 ```
 */
function specifiersIn(text: string,): readonly string[] {
  return text.split('\n',).flatMap(function specifiersOfOneLine(line,) {
    /**
     Whether this line begins an import or a re-export, and where its specifier stands.
     */
    const begins = /^(?:import|export)\b/u.test(line,);
    if (!begins) {
      return [];
    }
    /**
     The quoted specifier of that line.
     */
    const quoted = /from\s*'([^']+)'/u.exec(line,) ?? /^import\s*'([^']+)'/u.exec(line,);
    return (quoted === null) ? [] : [quoted[1] ?? '',];
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: copyOfTheGuardMadeIn.name,
      children: [
        //region What the copy holds

        it({
          name: 'writes every file of the guard byte for byte, and keeps the entry a program the kernel may run',
          fn: async () => {
            await using folders = await makeTestFolders('copies-the-bytes', true,);
            /**
             What the copy answered.
             */
            const copy = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            expect(copy.folder,).toBe(join(folders.guardFolder, THE_GUARDS_SOURCE_FOLDER_NAME,),);
            expect(copy.entry,).toBe(join(copy.folder, GUARD_ENTRY_FILE_NAME,),);
            /**
             Each file of the copy beside the file it was copied from.
             */
            const pairs = await Promise.all(FILES_THE_GUARDS_COPY_HOLDS.map(async function readOne(name,) {
              return {
                name,
                copied: await readFile(join(copy.folder, name,),),
                source: await readFile(join(folders.sourceFolder, name,),),
                mode: (await stat(join(copy.folder, name,))).mode & 0o777,
              };
            },),);
            for (const pair of pairs) {
              expect(pair.copied.equals(pair.source,),).toBe(true,);
              // The entry is the one file the kernel runs; every other file only a Node program reads.
              expect(pair.mode,).toBe((pair.name === GUARD_ENTRY_FILE_NAME) ? 0o700 : 0o600,);
            }
            // A `.ts` file outside a package is an ES module only where the nearest manifest says so.
            expect(JSON.parse(await readFile(join(copy.folder, 'package.json',), 'utf8',),),).toStrictEqual({ type: 'module', },);
            expect(copy.files.map(function nameOf(one,) {
              return one.name;
            },),).toStrictEqual(FILES_THE_GUARDS_COPY_HOLDS,);
          },
        },),
        it({
          name: 'holds every file its entry reaches, and answers every package it imports from inside itself',
          fn: async () => {
            await using folders = await makeTestFolders('holds-the-whole-closure', true,);
            /**
             What the copy answered.
             */
            const copy = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            /**
             What every file of the copy imports, and where its own files stand.
             */
            const held = new Set(await readdir(copy.folder,),);
            const imports = (await Promise.all(FILES_THE_GUARDS_COPY_HOLDS.map(async function specifiersOf(name,) {
              return specifiersIn(await readFile(join(copy.folder, name,), 'utf8',));
            },),)).flat();
            for (const specifier of imports) {
              if (specifier.startsWith('node:',)) {
                continue;
              }
              if (specifier.startsWith('./',)) {
                // A relative import of the guard is a file the copy holds, so no call reads a checkout's file.
                expect(held.has(specifier.slice(2,)),).toBe(true,);
                continue;
              }
              // Anything else is a package the copy carries, and this is where a new one would be named.
              expect(PACKAGES_THE_GUARDS_COPY_HOLDS.map(function specifierOf(one,) {
                return one.specifier;
              },),).toContain(specifier,);
            }
          },
        },),
        it({
          name: 'carries the package its files import, with a link whose target lies outside node_modules',
          fn: async () => {
            await using folders = await makeTestFolders('carries-the-package', true,);
            /**
             What the copy answered.
             */
            const copy = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            /**
             The package the copy carries, as the names of the guard describe it.
             */
            const carried = PACKAGES_THE_GUARDS_COPY_HOLDS[0];
            /**
             The folder the copy keeps it in.
             */
            const packageFolder = join(
              copy.folder,
              THE_PACKAGES_THE_GUARD_IMPORTS_FOLDER_NAME,
              carried?.packageName ?? '',
            );
            /**
             What the manifest there says.
             */
            const manifest = JSON.parse(await readFile(join(packageFolder, 'package.json',), 'utf8',),) as {
              readonly name: string;
              readonly type: string;
              readonly exports: Readonly<Record<string, string>>;
            };
            // The subpath the guard's files write is answered by a file of the copy, under Node's own resolution.
            expect(manifest.name,).toBe(carried?.packageName,);
            expect(manifest.type,).toBe('module',);
            /**
             The file that subpath answers, which the copy holds byte for byte.
             */
            const answered = join(
              packageFolder,
              manifest.exports[`./${String(carried?.subpath,)}`] ?? '',
            );
            expect((await readFile(answered, 'utf8',)).length,).toBeGreaterThan(0,);
            /**
             The link the copied files' own import travels through.
             */
            const link = join(
              copy.folder,
              'node_modules',
              carried?.packageName ?? '',
            );
            expect(await readlink(link,),).not.toContain('node_modules',);
            // Node strips the types of a file beside a `node_modules` folder and refuses one under it, so the link has to lead out.
            expect((await stat(link,)).isDirectory(),).toBe(true,);
          },
        },),
        it({
          name: 'answers with the same digest for the same bytes, and another one when a copied byte changes',
          fn: async () => {
            await using folders = await makeTestFolders('the-digest-follows-the-bytes', true,);
            /**
             What the first copy answered.
             */
            const first = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            /**
             The same copy made again over the same run folder.
             */
            const again = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            expect(again.digest,).toBe(first.digest,);
            await writeFile(join(folders.sourceFolder, 'error-code-of.ts',), '\n',);
            /**
             A copy of one changed byte.
             */
            const changed = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            expect(changed.digest,).not.toBe(first.digest,);
          },
        },),

        //endregion What the copy holds

        //region The record it leaves

        it({
          name: 'records the commit the copy was made from, beside the files and the digest a reader compares against',
          fn: async () => {
            await using folders = await makeTestFolders('records-the-commit', true,);
            /**
             What the copy answered.
             */
            const copy = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            /**
             The commit of the fixture, asked for by this test rather than by the code under test.
             */
            const asked = spawnSync(
              'git',
              ['rev-parse', 'HEAD',],
              { cwd: folders.sourceFolder, encoding: 'utf8', },
            );
            /**
             What the record says.
             */
            const record = JSON.parse(await readFile(join(copy.folder, ARMED_FROM_FILE_NAME,), 'utf8',),) as {
              readonly madeFrom: { readonly commit?: string };
              readonly copiedFrom: string;
              readonly digest: string;
              readonly files: readonly { readonly name: string; readonly sha256: string }[];
            };
            expect(record.madeFrom.commit,).toBe(asked.stdout.trim(),);
            expect(copy.madeFrom,).toStrictEqual({ commit: asked.stdout.trim(), },);
            expect(record.copiedFrom,).toBe(folders.sourceFolder,);
            expect(record.digest,).toBe(copy.digest,);
            expect(record.files,).toStrictEqual(copy.files,);
          },
        },),
        it({
          name: 'says which folder it could not read a commit from, rather than naming a commit it does not know',
          fn: async () => {
            await using folders = await makeTestFolders('a-folder-with-no-commit', false,);
            /**
             What the copy answered.
             */
            const copy = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            expect('unknown' in copy.madeFrom,).toBe(true,);
            expect('unknown' in copy.madeFrom ? copy.madeFrom.unknown : '',).toContain(folders.sourceFolder,);
            expect('unknown' in copy.madeFrom ? copy.madeFrom.unknown : '',).toContain('git rev-parse HEAD',);
          },
        },),
        it({
          name: 'refuses to make a copy of a folder that lacks a file of the guard, naming the file and the folder',
          fn: async () => {
            await using folders = await makeTestFolders('a-file-that-is-not-there', true,);
            await rm(join(folders.sourceFolder, 'error-code-of.ts',),);
            /**
             What the copy was refused with, or the word that says it was not refused at all.
             */
            let refusal = 'copied';
            try {
              await copyOfTheGuardMadeIn({
                folder: folders.guardFolder,
                sourceFolder: folders.sourceFolder,
              },);
            }
            catch (error) {
              refusal = caughtValueText(error,);
            }
            expect(refusal,).toContain('error-code-of.ts',);
            expect(refusal,).toContain(folders.sourceFolder,);
            expect(refusal,).toContain('Nothing was started',);
          },
        },),
        it({
          name: 'writes the copy again over one that is already there, so a start that runs twice needs no removal first',
          fn: async () => {
            await using folders = await makeTestFolders('written-twice', true,);
            /**
             The first copy.
             */
            const first = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            /**
             A file a second copy has to leave behind, because nothing reads it.
             */
            await writeFile(join(first.folder, 'the-guards-source',), 'a file where a folder stands\n',).catch(function ignore() {
              // The folder is there, so a file of that name cannot be written: what this test asks is that the copy still lands.
            },);
            /**
             The second copy of the same run folder.
             */
            const second = await copyOfTheGuardMadeIn({
              folder: folders.guardFolder,
              sourceFolder: folders.sourceFolder,
            },);
            expect(second.digest,).toBe(first.digest,);
            expect((await readFile(join(second.folder, GUARD_ENTRY_FILE_NAME,), 'utf8',)).length,).toBeGreaterThan(0,);
            expect(dirname(second.folder,),).toBe(folders.guardFolder,);
          },
        },),

        //endregion The record it leaves
      ],
    },),
  ],
},);
