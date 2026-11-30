/**
 Arming the system-manager guard of one run: the folder of links it makes first on the run's `PATH`, the real tools' paths it reads,
 the file a refused call is noted in, and the run it refuses to arm for when a real tool is nowhere to be found.

 Every folder here is a test's own under the harness's scratch root, and the "real tools" are files this test writes, so no test asks
 any service manager for anything.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  readlink,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type ArmingOfTheStandIns,
  armingOfTheStandIns,
  CALLS_REFUSED_FILE_NAME,
  CALLS_REFUSED_VARIABLE,
  PASSES_THE_CALL_ON_SCRIPT_NAME,
  type PiRecord,
  REAL_SYSTEMCTL_VARIABLE,
  REAL_SYSTEMD_RUN_VARIABLE,
  realToolPathOf,
  STAND_IN_ENTRY_NAME,
  STAND_IN_FOLDER_NAME,
} from '../dist/final/node/index.mjs';

/**
 A folder of one test's own: a run folder, and the folders a shell would find the tools in are not used, so the test names a `PATH`
 holding only what it wrote.

 The shell the links point at is this package's own, written beside the built entry this test imports, which is where the driver
 writes it beside its own entry.
 */
type TestFolders = {
  /**
   The run folder the guard is armed inside.
   */
  readonly runFolder: string;

  /**
   The folder the "real tools" are written into.
   */
  readonly tools: string;

  /**
   What the arming noted in the run's feed.
   */
  readonly noted: readonly PiRecord[];

  /**
   Removes the folder however the test ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a run folder, and one runnable stand-in for each tool in a folder of its own.

 @param name - the folder's own name, so a reader of the scratch root knows which test left it

 @returns the folders, and where the arming's feed lines are read from

 @example
 ```ts
 await using folders = await makeTestFolders('arms-the-guard');
 ```
 */
async function makeTestFolders(name: string,): Promise<TestFolders> {
  /**
   The folder this test owns.
   */
  const folder = await mkdtemp(join(scratchRoot(), 'arming-',),);
  /**
   The run folder the guard is armed inside.
   */
  const runFolder = join(folder, `run-${name}`,);
  /**
   The folder the "real tools" are written into.
   */
  const tools = join(folder, 'tools',);
  await mkdir(runFolder, { recursive: true, },);
  await mkdir(tools, { recursive: true, },);
  await Promise.all(['systemctl', 'systemd-run',].map(async function writeOneTool(program,) {
    /**
     One real tool, which no test runs: the arming only reads that it can be run.
     */
    const tool = join(tools, program,);
    await writeFile(tool, '#!/bin/sh\nexit 0\n',);
    await chmod(tool, 0o700,);
  },),);
  return {
    runFolder,
    tools,
    noted: [],
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(folder, { recursive: true, force: true, },);
    },
  };
}

/**
 Arms the guard over one run folder.

 @param folders - the folders of this test, which the feed lines are recorded into

 @returns the arming

 @example
 ```ts
 const armed = await armOver({ folders });
 ```
 */
async function armOver({ folders, foldersAShellLooksIn = [], }: {
  readonly folders: TestFolders;
  readonly foldersAShellLooksIn?: readonly string[];
},): Promise<ArmingOfTheStandIns> {
  return armingOfTheStandIns({
    runFolder: folders.runFolder,
    // The built entries, which is where a driver that runs from this package's build finds the stand-in's entry beside its own.
    folder: join(import.meta.dirname, '..', 'dist', 'final', 'node',),
    pathOfTheRun: folders.tools,
    foldersAShellLooksIn,
    note: function note(entry: PiRecord,) {
      (folders.noted as PiRecord[]).push(entry,);
    },
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: armingOfTheStandIns.name,
      children: [
        it({
          name: 'makes a link for each tool, pointing at the shell that becomes the real tool',
          fn: async () => {
            await using folders = await makeTestFolders('makes-the-links',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(armed.links,).toStrictEqual([
              'systemctl',
              'systemd-run',
              'halt',
              'poweroff',
              'reboot',
              'shutdown',
            ],);
            /**
             What each link points at, and whether that shell is a program the kernel may run.
             */
            const links = await Promise.all(armed.links.map(async function readOneLink(program,) {
              /**
               What the link points at.
               */
              const target = await readlink(join(armed.folder, program,),);
              return {
                target,
                runs: ((await stat(target,)).mode & 0o100) !== 0,
              };
            },),);
            for (const link of links) {
              expect(link.target,).toBe(join(armed.folder, PASSES_THE_CALL_ON_SCRIPT_NAME,),);
              // The kernel runs the link, so the shell it points at must carry the bit that makes it a program.
              expect(link.runs,).toBe(true,);
            }
            expect(armed.folder,).toBe(join(folders.runFolder, STAND_IN_FOLDER_NAME,),);
            // The shell is what runs the entry beside this package's build, which is the one it was written with.
            expect(
              await readFile(join(armed.folder, PASSES_THE_CALL_ON_SCRIPT_NAME,), 'utf8',),
            ).toContain(join(import.meta.dirname, '..', 'dist', 'final', 'node', `${STAND_IN_ENTRY_NAME}.mjs`,),);
          },
        },),
        it({
          name: 'puts its folder in front of the run\'s own PATH, and nothing else of it changes',
          fn: async () => {
            await using folders = await makeTestFolders('puts-its-folder-first',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(armed.environment.PATH,).toBe(`${armed.folder}:${folders.tools}`,);
          },
        },),
        it({
          name: 'names both real tools, so a stand-in never searches a PATH it is first on',
          fn: async () => {
            await using folders = await makeTestFolders('names-the-real-tools',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(armed.environment[REAL_SYSTEMCTL_VARIABLE],).toBe(join(folders.tools, 'systemctl',),);
            expect(armed.environment[REAL_SYSTEMD_RUN_VARIABLE],).toBe(join(folders.tools, 'systemd-run',),);
          },
        },),
        it({
          name: 'names the file a refused call is noted in, inside the run folder',
          fn: async () => {
            await using folders = await makeTestFolders('names-the-refusals-file',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(armed.refusalsFile,).toBe(join(folders.runFolder, CALLS_REFUSED_FILE_NAME,),);
            expect(armed.environment[CALLS_REFUSED_VARIABLE],).toBe(armed.refusalsFile,);
          },
        },),
        it({
          name: 'says in the run\'s feed which folder the links are in and which tools they hand calls to',
          fn: async () => {
            await using folders = await makeTestFolders('says-it-in-the-feed',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect(folders.noted.length,).toBe(1,);
            expect(folders.noted[0],).toMatchObject({
              kind: 'system-manager-guard',
              folder: armed.folder,
              links: [
                'systemctl',
                'systemd-run',
                'halt',
                'poweroff',
                'reboot',
                'shutdown',
              ],
              refusalsFile: armed.refusalsFile,
            },);
          },
        },),
        it({
          name: 'leaves a link that is already there as the link the run needs, so a second arming writes nothing new',
          fn: async () => {
            await using folders = await makeTestFolders('arms-twice',);
            /**
             The first arming.
             */
            const first = await armOver({ folders, },);
            /**
             The second arming of the same run folder.
             */
            const second = await armOver({ folders, },);
            expect(second.folder,).toBe(first.folder,);
            expect(
              await readlink(join(second.folder, 'systemctl',),),
            ).toBe(
              await readlink(join(first.folder, 'systemctl',),),
            );
          },
        },),
        it({
          name: 'makes its folder readable by this account only',
          fn: async () => {
            await using folders = await makeTestFolders('keeps-its-folder-private',);
            /**
             What the arming produced.
             */
            const armed = await armOver({ folders, },);
            expect((await stat(armed.folder,)).mode & 0o777,).toBe(0o700,);
          },
        },),
        it({
          name: 'refuses to arm a run whose real tool is nowhere to be found, naming the PATH it looked along',
          fn: async () => {
            await using folders = await makeTestFolders('finds-no-real-tool',);
            await rm(join(folders.tools, 'systemd-run',),);
            /**
             What arming was refused with, or the word that says it was not refused at all.
             */
            let refusal = 'armed';
            try {
              await armOver({ folders, },);
            }
            catch (error) {
              refusal = caughtValueText(error,);
            }
            expect(refusal,).toContain('cannot be armed',);
            expect(refusal,).toContain('systemd-run',);
            expect(refusal,).toContain(folders.tools,);
          },
        },),
        it({
          name: 'noted nothing in the feed for a run it refused to arm',
          fn: async () => {
            await using folders = await makeTestFolders('notes-nothing-when-refused',);
            await rm(join(folders.tools, 'systemctl',),);
            try {
              await armOver({ folders, },);
            }
            catch (error) {
              // The refusal itself is the test beside this one; what this test reads is the feed.
              expect(caughtValueText(error,),).toContain('cannot be armed',);
            }
            expect(folders.noted,).toStrictEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: realToolPathOf.name,
      children: [
        it({
          name: 'takes the first folder of the PATH that holds the tool, and never the guard\'s own folder',
          fn: async () => {
            await using folders = await makeTestFolders('takes-the-first-folder',);
            /**
             The tool as the search finds it.
             */
            const found = await realToolPathOf({
              program: 'systemctl',
              pathOfTheRun: `${join(folders.runFolder, STAND_IN_FOLDER_NAME,)}:${folders.tools}`,
              guardFolder: join(folders.runFolder, STAND_IN_FOLDER_NAME,),
            },);
            expect(found,).toStrictEqual({ path: join(folders.tools, 'systemctl',), },);
          },
        },),
        it({
          name: 'falls back to a folder a shell looks in when the PATH names none',
          fn: async () => {
            await using folders = await makeTestFolders('falls-back-to-a-shell-folder',);
            /**
             What the search found for a tool no PATH folder holds, with the folders a shell looks in named by this test so that
             nothing here depends on the machine having systemd.
             */
            const found = await realToolPathOf({
              program: 'systemd-run',
              pathOfTheRun: '',
              guardFolder: folders.runFolder,
              foldersAShellLooksIn: [folders.tools,],
            },);
            expect(found,).toStrictEqual({ path: join(folders.tools, 'systemd-run',), },);
          },
        },),
      ],
    },),
  ],
},);
