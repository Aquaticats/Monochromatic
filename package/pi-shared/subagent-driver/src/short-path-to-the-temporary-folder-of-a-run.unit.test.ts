/**
 The short path a program is handed for one run's temporary files: the link that stands for the folder inside the run folder, the
 folder of links it lives in, and what each answer says when the link cannot be made.
 Every folder this file makes is disposable, and a run folder of its own is made under it.

 @module
 */

import {
  lstat,
  mkdir,
  mkdtemp,
  readdir,
  readlink,
  rm,
  symlink,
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
  bindsABrowsersSocketUnder,
  makeTemporaryFolderOfARun,
  ShortPathNotMadeError,
  shortPathToTheTemporaryFolderOfARun,
  TEMPORARY_FOLDER_LINK_KEY_CHARACTERS,
  TEMPORARY_FOLDER_LINKS_MODE,
  TEMPORARY_FOLDER_LINKS_NAME,
  temporaryFolderLinkNameOf,
} from '../dist/final/node/index.mjs';

//region The folders this file makes

/**
 A folder this test may write in, removed however the test ends.
 */
type DisposableFolder = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder of the test's own, under the scratch folder the harness names.

 @param prefix - the start of the folder's name, which says what the test holds in it

 @returns the folder and its disposer

 @example
 ```ts
 await using folder = await makeFolder('pi-driver-short-path-');
 ```
 */
async function makeFolder(prefix: string,): Promise<DisposableFolder> {
  return disposable(
    await mkdtemp(join(scratchRoot(), prefix,),),
  );
}

/**
 Makes a scratch folder short enough that the link made inside it leaves room for the socket a browser binds under it.

 The harness's own scratch folder is longer than that, so this one is made under `${HOME}/temp`, whose own path is short, and it is
 removed however the test ends. A folder of `~/temp/p` plus six characters is 24 bytes, the links folder's name 22, the key
 12: the link is 60 bytes, and the browser's socket under it 106, inside the 108 a socket path holds here.

 @returns the folder and its disposer

 @example
 ```ts
 await using shortRoot = await makeShortScratchRoot();
 ```
 */
async function makeShortScratchRoot(): Promise<DisposableFolder> {
  return disposable(
    // The empty home's path is too long for the socket path, so the account's short standard runtime folder holds this fixture.
    await mkdtemp(join('/run/user', String(process.getuid?.() ?? 1_000,), 'p',),),
  );
}

/**
 What removes a folder once its test has ended.

 @param path - the folder to remove

 @returns the folder and its disposer

 @example
 ```ts
 await using folder = disposable('~/.cache/test-scratch/x');
 ```
 */
function disposable(path: string,): DisposableFolder {
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(
        path,
        { recursive: true, force: true, },
      );
    },
  };
}

//endregion The folders this file makes

//region What a folder holds

/**
 What a folder holds, for a test that says the link is the only new entry.

 @param folder - the folder to read

 @returns every entry's name, sorted

 @example
 ```ts
 const entries = await entriesIn('~/temp/agent/temporary-folder-links');
 ```
 */
async function entriesIn(folder: string,): Promise<readonly string[]> {
  return (await readdir(folder,)).toSorted();
}

/**
 What the operating system says the permission bits of a path are.

 @param path - the path to read

 @returns its mode, with the file-kind bits left out

 @example
 ```ts
 const mode = permissionBitsOf('~/temp/agent/temporary-folder-links');
 ```
 */
async function permissionBitsOf(path: string,): Promise<number> {
  return (await lstat(path,)).mode & 0o777;
}

//endregion What a folder holds

await describe({
  name: '',
  children: [
    describe({
      name: temporaryFolderLinkNameOf.name,
      children: [
        it({
          name: 'names one folder with the same characters every time, and two folders differently',
          fn: async () => {
            /**
             One run's temporary folder.
             */
            const one = '/fixture/homedir/temp/agent/pi-runs/a-1/temporary-files-pi-wrote';
            expect(temporaryFolderLinkNameOf({ temporaryFolder: one, },),).toBe(temporaryFolderLinkNameOf({ temporaryFolder: one, },),);
            expect(temporaryFolderLinkNameOf({ temporaryFolder: one, },),)
              .not.toBe(temporaryFolderLinkNameOf({ temporaryFolder: '/fixture/homedir/temp/agent/pi-runs/a-2/temporary-files-pi-wrote', },),);
          },
        },),
        it({
          name: 'is hexadecimal and as long as the constant states, so no separator stands in it and the whole path stays short',
          fn: async () => {
            /**
             One run's temporary folder.
             */
            const name = temporaryFolderLinkNameOf({ temporaryFolder: '/fixture/homedir/temp/agent/pi-runs/a-1/temporary-files-pi-wrote', },);
            expect(name,).toSatisfy(function hexadecimal(value: unknown,) {
              return ((typeof value) === 'string')
                && value.split('',).every(function isHexDigit(character,) {
                  return '0123456789abcdef'.includes(character,);
                },);
            },);
            expect(name.length,).toBe(TEMPORARY_FOLDER_LINK_KEY_CHARACTERS,);
          },
        },),
      ],
    },),
    describe({
      name: shortPathToTheTemporaryFolderOfARun.name,
      children: [
        it({
          name: 'makes a folder of links at mode 0700, and a link inside it that names the run folder and holds a socket',
          fn: async () => {
            await using folder = await makeFolder('pi-driver-short-path-',);
            await using shortRoot = await makeShortScratchRoot();
            /**
             The folder this run's Pi writes its temporary files in.
             */
            const made = await makeTemporaryFolderOfARun({ runFolder: join(folder.path, 'run',), },);
            /**
             What the maker of the short path answered.
             */
            const short = await shortPathToTheTemporaryFolderOfARun({
              temporaryFolder: made.folder,
              scratchRoot: shortRoot.path,
            },);
            /**
             The folder of links the short path lives in.
             */
            const linksFolder = join(
              shortRoot.path,
              TEMPORARY_FOLDER_LINKS_NAME,
            );
            expect(short.path,).toBe(join(linksFolder, temporaryFolderLinkNameOf({ temporaryFolder: made.folder, },),),);
            expect(await permissionBitsOf(linksFolder,),).toBe(TEMPORARY_FOLDER_LINKS_MODE,);
            expect(await readlink(short.path,),).toBe(made.folder,);
            expect(await entriesIn(linksFolder,),).toEqual([temporaryFolderLinkNameOf({ temporaryFolder: made.folder, },),],);
            // The answer about the socket is absent when a socket was bound, so nothing on a feed has to be read to know it worked.
            expect(short.socketProblem,).toBeUndefined();
            expect(await bindsABrowsersSocketUnder({ folder: short.path, },),).toBe(true,);
            // A file written through the link lands in the run folder: the link is a name for that folder and not a folder of its own.
            await writeFile(join(short.path, 'written-through-the-link',), 'kept with the run\n',);
            expect(await entriesIn(made.folder,),).toEqual(['written-through-the-link',],);
          },
        },),
        it({
          name: 'answers the same path for the same folder twice, and leaves one link behind',
          fn: async () => {
            await using folder = await makeFolder('pi-driver-short-path-',);
            await using shortRoot = await makeShortScratchRoot();
            /**
             The folder this run's Pi writes its temporary files in.
             */
            const made = await makeTemporaryFolderOfARun({ runFolder: join(folder.path, 'run',), },);
            /**
             What the first ask answered.
             */
            const first = await shortPathToTheTemporaryFolderOfARun({
              temporaryFolder: made.folder,
              scratchRoot: shortRoot.path,
            },);
            /**
             What a second ask for the same folder answered, which is what a driver started again at the same run folder does.
             */
            const second = await shortPathToTheTemporaryFolderOfARun({
              temporaryFolder: made.folder,
              scratchRoot: shortRoot.path,
            },);
            expect(second.path,).toBe(first.path,);
            expect(
              await entriesIn(join(
                shortRoot.path,
                TEMPORARY_FOLDER_LINKS_NAME,
              ),),
            ).toHaveLength(1,);
          },
        },),
        it({
          name: 'refuses a link that already names another folder, naming both, so no run writes through a name another run holds',
          fn: async () => {
            await using folder = await makeFolder('pi-driver-short-path-',);
            await using shortRoot = await makeShortScratchRoot();
            /**
             The folder this run's Pi writes its temporary files in.
             */
            const made = await makeTemporaryFolderOfARun({ runFolder: join(folder.path, 'run',), },);
            /**
             A folder of another run, which the planted link names.
             */
            const anotherRun = join(
              folder.path,
              'another-run',
            );
            await mkdir(anotherRun,);
            /**
             The folder of links, and the link this run's name would take.
             */
            const linksFolder = join(
              shortRoot.path,
              TEMPORARY_FOLDER_LINKS_NAME,
            );
            await mkdir(linksFolder,);
            await symlink(
              anotherRun,
              join(linksFolder, temporaryFolderLinkNameOf({ temporaryFolder: made.folder, },),),
            );
            /**
             What the maker threw.
             */
            let caught: unknown;
            try {
              await shortPathToTheTemporaryFolderOfARun({
                temporaryFolder: made.folder,
                scratchRoot: shortRoot.path,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ShortPathNotMadeError,);
            expect((caught as Error).message,).toContain(anotherRun,);
            expect((caught as Error).message,).toContain(made.folder,);
            // The link somebody else made is left pointing where it pointed.
            expect(
              await readlink(join(linksFolder, temporaryFolderLinkNameOf({ temporaryFolder: made.folder, },),),),
            ).toBe(anotherRun,);
          },
        },),
        it({
          name: 'refuses a name in the folder of links that is no link at all, and leaves the file as its writer made it',
          fn: async () => {
            await using folder = await makeFolder('pi-driver-short-path-',);
            await using shortRoot = await makeShortScratchRoot();
            /**
             The folder this run's Pi writes its temporary files in.
             */
            const made = await makeTemporaryFolderOfARun({ runFolder: join(folder.path, 'run',), },);
            /**
             The folder of links, and the file a start before this one left under this run's name.
             */
            const linksFolder = join(
              shortRoot.path,
              TEMPORARY_FOLDER_LINKS_NAME,
            );
            await mkdir(linksFolder,);
            /**
             The path this run's link would take, which holds a file.
             */
            const taken = join(
              linksFolder,
              temporaryFolderLinkNameOf({ temporaryFolder: made.folder, },),
            );
            await writeFile(taken, 'not a link\n',);
            /**
             What the maker threw.
             */
            let caught: unknown;
            try {
              await shortPathToTheTemporaryFolderOfARun({
                temporaryFolder: made.folder,
                scratchRoot: shortRoot.path,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ShortPathNotMadeError,);
            expect((caught as Error).message,).toContain(taken,);
            expect((await lstat(taken,)).isSymbolicLink(),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a folder of links that is a symbolic link, rather than writing through it',
          fn: async () => {
            await using folder = await makeFolder('pi-driver-short-path-',);
            await using shortRoot = await makeShortScratchRoot();
            /**
             A folder outside the scratch root, which must hold nothing this run writes.
             */
            const outside = join(
              folder.path,
              'outside',
            );
            await mkdir(outside,);
            /**
             The path the folder of links would take, which is a link to that folder.
             */
            const linksFolder = join(
              shortRoot.path,
              TEMPORARY_FOLDER_LINKS_NAME,
            );
            await symlink(outside, linksFolder,);
            /**
             The folder this run's Pi writes its temporary files in.
             */
            const made = await makeTemporaryFolderOfARun({ runFolder: join(folder.path, 'run',), },);
            /**
             What the maker threw.
             */
            let caught: unknown;
            try {
              await shortPathToTheTemporaryFolderOfARun({
                temporaryFolder: made.folder,
                scratchRoot: shortRoot.path,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(ShortPathNotMadeError,);
            expect((caught as Error).message,).toContain(linksFolder,);
            // Nothing was written through the link: the folder it names holds none of this run's entries.
            expect(await entriesIn(outside,),).toEqual([],);
          },
        },),
        it({
          name: 'hands the run a path and names the socket that cannot be bound there when the scratch root is too deep',
          fn: async () => {
            await using folder = await makeFolder('pi-driver-short-path-too-deep-',);
            /**
             The folder this run's Pi writes its temporary files in.
             */
            const made = await makeTemporaryFolderOfARun({ runFolder: join(folder.path, 'run',), },);
            /**
             What the maker answered for a scratch root as deep as the harness's own, which leaves no room for a socket.
             */
            const short = await shortPathToTheTemporaryFolderOfARun({
              temporaryFolder: made.folder,
              scratchRoot: folder.path,
            },);
            // A run whose programs keep their sockets elsewhere still does its work, so the answer is a path plus the problem, not a
            // refusal.
            expect(short.socketProblem,).toBeTypeOf('string',);
            expect(short.socketProblem,).toContain('SingletonSocket',);
            expect(await bindsABrowsersSocketUnder({ folder: short.path, },),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
