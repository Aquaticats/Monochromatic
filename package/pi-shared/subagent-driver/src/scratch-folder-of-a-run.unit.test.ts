/**
 The scratch folder one run's agent writes in under `${HOME}/temp/agent`: the name a start makes it by, what making it answers, and
 what clearing it does, which is everything beside `keep/` going, `keep/` and what it holds staying, and a folder that some work still
 touches being left with the reason.

 Every home here is a folder of this test's own under the harness's scratch root, so no test reads or changes `${HOME}/temp/agent`.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  AGENT_SCRATCH_FOLDER_PARTS,
  KEPT_FOLDER_NAME,
  SCRATCH_FOLDER_NAME_END,
  type ScratchFolderOutcome,
  ScratchFolderNotMadeError,
  ScratchFolderNotNamedError,
  clearScratchFolderOfARun,
  giveBackOwnerBitsInside,
  isThere,
  makeScratchFolderOfARun,
  namedScratchFolderOfARun,
  scratchFolderOfARun,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The mode the issue reports for the folder a container build leaves: the enter bit alone, so no removal can list what it holds.
 */
const UNREADABLE_LEAF_MODE = 0o100;

/**
 A home directory of one test's own, with the folder every run's scratch lives in and the folder the process table is read from.

 The home is what a brief's `${HOME}` names, so the folders under it are the folders a run's own brief would make, and the test
 removes the whole home however it ends.
 */
type TestHome = {
  /**
   The home directory the run is given, which holds its scratch under `temp/agent`.
   */
  readonly home: string;

  /**
   The folder every run's scratch lives in, `<home>/temp/agent`.
   */
  readonly agentScratchFolder: string;

  /**
   The folder holding one entry per process, which holds none unless a test writes one.
   */
  readonly processFolder: string;

  /**
   Folder the driver writes one run folder per run into.
   */
  readonly runsFolder: string;

  /**
   This run's own folder inside `runsFolder`, which is the newest attempt of its name until a test makes another.
   */
  readonly runFolder: string;

  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a home directory of the test's own.

 @returns the home, the folders inside it a run's scratch and the process table are read from, and the disposer

 @example
 ```ts
 await using home = await makeHome();
 ```
 */
async function makeHome(): Promise<TestHome> {
  /**
   The home directory, under the harness's scratch root rather than the system's temporary folder.
   */
  const home = await mkdtemp(join(scratchRoot(), 'pi-run-scratch-folder-',),);
  /**
   The folder every run's scratch lives in, made before the test so the test writes only inside it.
   */
  const agentScratchFolder = join(
    home,
    ...AGENT_SCRATCH_FOLDER_PARTS,
  );
  /**
   The folder the process table is read from.
   */
  const processFolder = join(
    home,
    'processes',
  );
  /**
   Folder the driver writes one run folder per run into.
   */
  const runsFolder = join(
    home,
    'runs',
  );
  /**
   This run's own folder, which the launcher makes before its unit starts.
   */
  const runFolder = join(
    runsFolder,
    'copy-route-1',
  );
  await Promise.all([agentScratchFolder, processFolder, runsFolder, runFolder,].map(function makes(folder,) {
    return mkdir(
      folder,
      { recursive: true, },
    );
  },),);
  return {
    home,
    agentScratchFolder,
    processFolder,
    runsFolder,
    runFolder,
    async [Symbol.asyncDispose]() {
      // A folder a fixture left of mode `0o100` is one this removal could not enter, so the bits are given back first: no test leaves
      // a folder under the harness's scratch root that nothing can remove.
      await giveBackOwnerBitsInside({
        entry: home,
        device: (await lstat(home,)).dev,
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
 Writes one file, making the folders above it.

 @param file - the file to write

 @param text - what it holds

 @example
 ```ts
 await writeFileIn({ file: '/runs/a/build/index.html', text: '<p>built</p>' });
 ```
 */
async function writeFileIn({
  file,
  text,
}: {
  readonly file: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(
    dirname(file,),
    { recursive: true, },
  );
  await writeFile(
    file,
    text,
  );
}

/**
 Reads a folder's entries in a fixed order, so a test compares names rather than the order a filesystem lists them in.

 @param folder - the folder to list

 @returns its entries, sorted

 @example
 ```ts
 const entries = await entriesIn('/runs/a');
 ```
 */
async function entriesIn(folder: string,): Promise<readonly string[]> {
  return (await readdir(folder,)).toSorted();
}

/**
 Says whether anything is at one path, given as the parts the test joins below a folder.

 @param request - the folder the path starts at and the parts below it

 @returns whether a path is there

 @example
 ```ts
 const there = await isThereIn({ folder: '/runs/a', parts: ['logs',], });
 ```
 */
async function isThereIn({
  folder,
  parts,
}: {
  readonly folder: string;
  readonly parts: readonly string[];
},): Promise<boolean> {
  return isThere(join(
    folder,
    ...parts,
  ),);
}

/**
 Reads the entries of one folder, given as the parts the test joins below a folder.

 @param request - the folder the path starts at and the parts below it that name the folder to list

 @returns its entries, sorted

 @example
 ```ts
 const entries = await entriesInOf({ folder: '/runs/a', parts: ['keep',], });
 ```
 */
async function entriesInOf({
  folder,
  parts,
}: {
  readonly folder: string;
  readonly parts: readonly string[];
},): Promise<readonly string[]> {
  return entriesIn(join(
    folder,
    ...parts,
  ),);
}

/**
 Writes one process into a test's process table, as the kernel would list it.

 @param request - the process folder, the process's number, and the folder it works in

 @example
 ```ts
 await writeProcessAt({ processFolder: '~/processes', pid: '4242', folder: '~/temp/agent/a-scratch' });
 ```
 */
async function writeProcessAt({
  processFolder,
  pid,
  folder,
}: {
  readonly processFolder: string;
  readonly pid: string;
  readonly folder: string;
},): Promise<void> {
  /**
   The process's own entry in the process folder.
   */
  const entry = join(
    processFolder,
    pid,
  );
  await mkdir(
    entry,
    { recursive: true, },
  );
  await writeFile(
    join(
      entry,
      'comm',
    ),
    'bash',
  );
  // The folder a process works in is a link to it on a Linux machine's process folder, so the test writes it as one.
  await symlink(
    folder,
    join(
      entry,
      'cwd',
    ),
  );
}

/**
 Writes the folder a container build leaves in a run's scratch folder, as the issue reports it: `temporary-files-pi-wrote/buildah<number>`
 holding a `mnt` folder the build gave mode `0o100`, which this account may enter and may not list.

 @param folder - the run's scratch folder

 @param leafMode - the mode the build gave its `mnt` folder

 @returns the `mnt` folder's own path

 @example
 ```ts
 const leaf = await writeTheFolderAContainerBuildLeft({ folder, leafMode: 0o100 });
 ```
 */
async function writeTheFolderAContainerBuildLeft({
  folder,
  leafMode,
}: {
  readonly folder: string;
  readonly leafMode: number;
},): Promise<string> {
  const leaf = join(
    folder,
    'temporary-files-pi-wrote',
    'buildah123',
    'mnt',
  );
  await writeFileIn({ file: join(
    leaf,
    'inside.txt',
  ), text: 'a file a container build left in its mount folder', },);
  await chmod(
    leaf,
    leafMode,
  );
  return leaf;
}

/**
 Reads why a folder stays or was cleared only in part, which only those answers carry.

 @param outcome - what the clearing answered

 @returns the reason, in words a coordinator acts on

 @throws Error when the folder was not kept, which would make every assertion about the reason test the wrong arm

 @example
 ```ts
 const reason = reasonOf(outcome);
 ```
 */
function reasonOf(outcome: ScratchFolderOutcome,): string {
  if ((outcome.action !== 'kept') && (outcome.action !== 'partly-cleared')) {
    throw new Error(`the folder was neither kept nor cleared in part, so no reason is there to read: ${outcome.line}`,);
  }
  return outcome.reason;
}

/**
 Reads why no folder was named, which only a refusal carries.

 @param named - what naming the folder answered

 @returns the refusal, in words a reader acts on

 @throws Error when a folder was named, which would make an assertion about the refusal test the wrong arm

 @example
 ```ts
 const refusal = refusalOf(named);
 ```
 */
function refusalOf(named: ReturnType<typeof scratchFolderOfARun>,): string {
  if (!('refusal' in named)) {
    throw new Error(`a folder was named where a refusal was expected: ${named.folder}`,);
  }
  return named.refusal;
}

/**
 The name every fixture of this file is a run of, which is the name its scratch folder carries.
 */
const RUN_NAME = 'copy-route';

/**
 Clears the scratch folder of the run a test's home was made for, as the launcher does once the run's unit has ended.

 @param home - the home of this test's own, whose run folder is the newest attempt of the name

 @returns what the clearing answered

 @example
 ```ts
 const outcome = await clearingOfTheRunOf({ home });
 ```
 */
async function clearingOfTheRunOf({ home, }: { readonly home: TestHome },): Promise<ScratchFolderOutcome> {
  return clearScratchFolderOfARun({
    agentScratchFolder: home.agentScratchFolder,
    runsFolder: home.runsFolder,
    runFolder: home.runFolder,
    runName: RUN_NAME,
    unitEnded: true,
    ownWorkStillRuns: false,
    processFolder: home.processFolder,
  },);
}

await describe({
  name: clearScratchFolderOfARun.name,
  children: [
    it({
      name: 'clears everything beside keep/ of a run that has ended, and keeps keep/ with what it holds',
      fn: async () => {
        await using home = await makeHome();
        /**
         The run's scratch folder, as its brief names it.
         */
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'build',
          'index.html',
        ), text: '<p>built</p>', },);
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        await writeFileIn({ file: join(
          folder,
          'checkout',
          'README.md',
        ), text: 'a clone of another repository', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'logs',
          'run.log',
        ), text: 'a line of the log', },);
        /**
         What the clearing answered.
         */
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 3, },);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
        /**
         What the kept folder holds, which is everything the run put there.
         */
        const keptHolds = await entriesIn(join(
          folder,
          KEPT_FOLDER_NAME,
        ),);
        expect(keptHolds,).toEqual([
          'logs',
          'report.md',
        ],);
        expect(await readFile(
          join(
            folder,
            KEPT_FOLDER_NAME,
            'logs',
            'run.log',
          ),
          'utf8',
        ),).toBe('a line of the log',);
        expect(outcome.line,).toContain(folder,);
        expect(outcome.line,).toContain('3 entries removed',);
      },
    },),
    //region The files a report names

    it({
      name: 'keeps the file a report names by its path relative to the folder, and removes the rest',
      fn: async () => {
        await using home = await makeHome();
        /**
         The run's scratch folder, as its brief names it.
         */
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        // The report a run leaves names the check log beside its kept folder, which is the evidence a merge owner reads once the
        // folder is gone: on 2026-12-07 a run cited two logs under `logs/`, and the clearing took both.
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'The whole check set is in `logs/a.txt`.\n', },);
        await writeFileIn({ file: join(
          folder,
          'logs',
          'a.txt',
        ), text: '282 checks passed\n', },);
        await writeFileIn({ file: join(
          folder,
          'logs',
          'b.txt',
        ), text: 'a log the report names nowhere', },);
        /**
         What the clearing answered.
         */
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 1, },);
        // The control: the file the report names holds the same bytes under the kept folder, at the same path below it.
        expect(await readFile(
          join(
            folder,
            KEPT_FOLDER_NAME,
            'logs',
            'a.txt',
          ),
          'utf8',
        ),).toBe('282 checks passed\n',);
        // The folder the named file stood in is gone, with every other entry beside the kept folder.
        expect(await isThereIn({
          folder,
          parts: ['logs',],
        },),).toBe(false,);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
        // The log the report does not name is kept nowhere.
        expect(await entriesInOf({
          folder,
          parts: [KEPT_FOLDER_NAME,],
        },),).toEqual([
          'logs',
          'report.md',
        ],);
        expect(await isThereIn({
          folder,
          parts: [KEPT_FOLDER_NAME, 'logs', 'b.txt',],
        },),).toBe(false,);
        expect(outcome.line,).toContain(`the report names logs/a.txt, and it was moved to ${join(
          folder,
          KEPT_FOLDER_NAME,
          'logs',
          'a.txt',
        )}`,);
        expect(outcome.line,).toContain('1 file the report names was moved into the kept folder',);
      },
    },),
    it({
      name: 'says what became of a named folder, link, fifo and missing path, and keeps none of them',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'logs',
          'nested',
          'inside.txt',
        ), text: 'a file of the folder the report names', },);
        await writeFileIn({ file: join(
          folder,
          'logs',
          'target.txt',
        ), text: 'the file the report does not name', },);
        await symlink(
          'target.txt',
          join(
            folder,
            'logs',
            'link.txt',
          ),
        );
        await execFileAsync('mkfifo', [join(
          folder,
          'logs',
          'a-fifo',
        ),],);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'The folder `logs/nested`, the link `logs/link.txt`, the fifo `logs/a-fifo`, and the log `logs/absent.txt` are named here.\n', },);
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        // Each of the four is said in one sentence of its own, and none of them is a file the clearing keeps.
        expect(outcome.line,).toContain('the report names logs/nested, and it is a folder, so nothing was kept for it',);
        expect(outcome.line,).toContain('the report names logs/link.txt, and it is a symbolic link, so nothing was kept for it',);
        expect(outcome.line,).toContain('the report names logs/a-fifo, and it is no regular file, so nothing was kept for it',);
        expect(outcome.line,).toContain('the report names logs/absent.txt, and nothing is there, so nothing was kept for it',);
        expect(outcome.line,).not.toContain('moved into the kept folder',);
        expect(await entriesInOf({
          folder,
          parts: [KEPT_FOLDER_NAME,],
        },),).toEqual(['report.md',],);
      },
    },),
    it({
      name: 'keeps the copy already in the kept folder when the report names a file of the same path beside it',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'logs',
          'a.txt',
        ), text: 'the copy the run kept', },);
        await writeFileIn({ file: join(
          folder,
          'logs',
          'a.txt',
        ), text: 'a copy a later write left beside it', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'The whole check set is in `logs/a.txt`.\n', },);
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        // The file the kept folder held stays, and the one beside it goes with the rest.
        expect(await readFile(
          join(
            folder,
            KEPT_FOLDER_NAME,
            'logs',
            'a.txt',
          ),
          'utf8',
        ),).toBe('the copy the run kept',);
        expect(outcome.line,).toContain('a file already stands at',);
        expect(outcome.line,).not.toContain('moved into the kept folder',);
      },
    },),
    it({
      name: 'keeps nothing for a bare file name the report holds, which is no path relative to the folder',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'The measurements are in `measurements.txt`.\n', },);
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 1, },);
        expect(await isThereIn({
          folder,
          parts: ['measurements.txt',],
        },),).toBe(false,);
        expect(await entriesInOf({
          folder,
          parts: [KEPT_FOLDER_NAME,],
        },),).toEqual(['report.md',],);
        expect(outcome.line,).not.toContain('the report names',);
      },
    },),
    it({
      name: 'reads no path of the worktree or of the kept folder the report names, since neither is a file beside it',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'logs',
          'a.txt',
        ), text: 'the copy the run kept', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'The source is `package/pi-shared/subagent-driver/src/x.ts`, and its result is at `keep/logs/a.txt`.\n', },);
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        // Neither path names a place inside the folder beside keep/, so the clearing says nothing of either.
        expect(outcome.line,).not.toContain('the report names',);
        expect(await entriesInOf({
          folder,
          parts: [KEPT_FOLDER_NAME,],
        },),).toEqual([
          'logs',
          'report.md',
        ],);
        expect(await readFile(
          join(
            folder,
            KEPT_FOLDER_NAME,
            'logs',
            'a.txt',
          ),
          'utf8',
        ),).toBe('the copy the run kept',);
      },
    },),
    it({
      name: 'follows no symbolic link to a file the report names, so what stands outside the folder is never moved',
      fn: async () => {
        await using home = await makeHome();
        /**
         A folder of the run's account, which the link inside the scratch folder names.
         */
        const elsewhere = join(
          home.home,
          'a-checkout',
        );
        await writeFileIn({ file: join(
          elsewhere,
          'logs',
          'a.txt',
        ), text: 'a file of a checkout the run linked to', },);
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        await mkdir(
          folder,
          { recursive: true, },
        );
        await symlink(
          join(
            elsewhere,
            'logs',
          ),
          join(
            folder,
            'logs',
          ),
        );
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'The whole check set is in `logs/a.txt`.\n', },);
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        // The link above the named path is never followed, so nothing of the file outside the folder is moved or removed.
        expect(outcome.line,).toContain(`the report names logs/a.txt, and it cannot be read through ${join(
          folder,
          'logs',
        )} (it is a symbolic link), so nothing was kept for it`,);
        expect(await readFile(
          join(
            elsewhere,
            'logs',
            'a.txt',
          ),
          'utf8',
        ),).toBe('a file of a checkout the run linked to',);
        expect(await isThereIn({
          folder,
          parts: [KEPT_FOLDER_NAME, 'logs',],
        },),).toBe(false,);
        // The link itself goes with the rest, as every entry beside keep/ does.
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
      },
    },),
    it({
      name: 'says a named file was not moved when a file stands where the folder above it would be kept',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'logs',
          'a.txt',
        ), text: 'the log the report names', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'logs',
        ), text: 'a file where the folder would be', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'The whole check set is in `logs/a.txt`.\n', },);
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome.line,).toContain('the report names logs/a.txt, and it could not be moved to',);
        expect(outcome.line,).toContain('so it goes with the rest',);
        // The file that stood where the folder would be is the run's own, and stays as it is.
        expect(await readFile(
          join(
            folder,
            KEPT_FOLDER_NAME,
            'logs',
          ),
          'utf8',
        ),).toBe('a file where the folder would be',);
        expect(await isThereIn({
          folder,
          parts: ['logs',],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'says the report could not be read, and keeps no file for a report it cannot read',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'logs',
          'a.txt',
        ), text: 'the log the report names', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'The whole check set is in `logs/a.txt`.\n', },);
        await chmod(
          join(
            folder,
            KEPT_FOLDER_NAME,
            'report.md',
          ),
          0o000,
        );
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome.line,).toContain('its report could not be read, so no file it names was kept',);
        expect(await entriesInOf({
          folder,
          parts: [KEPT_FOLDER_NAME,],
        },),).toEqual(['report.md',],);
      },
    },),
    it({
      name: 'says nothing of a report when the run left none, and keeps no file for one',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'logs',
          'a.txt',
        ), text: 'a log no report of this run names', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'measurements.txt',
        ), text: '12 runs', },);
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        // A folder that keeps a keep/ and no report names nothing, so the line says nothing of one.
        expect(outcome.line,).not.toContain('the report');
        expect(await entriesInOf({
          folder,
          parts: [KEPT_FOLDER_NAME,],
        },),).toEqual(['measurements.txt',],);
        expect(await isThereIn({
          folder,
          parts: ['logs',],
        },),).toBe(false,);
      },
    },),
    it({
      name: 'says a named file could not be read in the kept folder, keeping what stands there as it is',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `${RUN_NAME}${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'logs',
          'a.txt',
        ), text: 'the log the report names', },);
        // A link that names itself is one no read of what stands below it can answer: the kept folder answers `ELOOP` rather than
        // keeping nothing there.
        await mkdir(
          join(
            folder,
            KEPT_FOLDER_NAME,
          ),
          { recursive: true, },
        );
        await symlink(
          'logs',
          join(
            folder,
            KEPT_FOLDER_NAME,
            'logs',
          ),
        );
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'The whole check set is in `logs/a.txt`.\n', },);
        const outcome = await clearingOfTheRunOf({ home, },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome.line,).toContain('the report names logs/a.txt, and it could not be moved to',);
        expect(outcome.line,).toContain('ELOOP',);
        // The link the kept folder held is left exactly as it was.
        expect((await lstat(join(
          folder,
          KEPT_FOLDER_NAME,
          'logs',
        ),)).isSymbolicLink(),).toBe(true,);
      },
    },),

    //endregion The files a report names

    it({
      name: 'clears an entry whose name only starts with keep, and says one entry was removed',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'keepsake',
        ), text: 'a file that only starts with keep', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 1, },);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
        expect(outcome.line,).toContain('1 entry removed',);
      },
    },),
    it({
      name: 'keeps the whole folder of a run whose unit the launcher could not see end',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'build',
          'index.html',
        ), text: '<p>built</p>', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: false,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('kept',);
        expect(reasonOf(outcome,),).toContain('gave up',);
        expect(await entriesIn(folder,),).toEqual([
          'build',
          KEPT_FOLDER_NAME,
        ],);
      },
    },),
    it({
      name: 'keeps the whole folder while the run\'s own work still runs',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'build',
          'index.html',
        ), text: '<p>built</p>', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: true,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('kept',);
        expect(reasonOf(outcome,),).toContain('own work still runs',);
        expect(await entriesIn(folder,),).toEqual(['build',],);
      },
    },),
    it({
      name: 'keeps a folder some process still works in, and clears it once that process is gone',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'build',
          'index.html',
        ), text: '<p>built</p>', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        await writeProcessAt({
          processFolder: home.processFolder,
          pid: '4242',
          folder,
        },);
        const whileItWorks = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(whileItWorks.action,).toBe('kept',);
        expect(reasonOf(whileItWorks,),).toContain('a process still works in it',);
        expect(whileItWorks.line,).toContain(folder,);
        expect(await entriesIn(folder,),).toEqual([
          'build',
          KEPT_FOLDER_NAME,
        ],);
        // The control arm: the same folder, the same call, once the process the fixture named is gone.
        await rm(
          join(
            home.processFolder,
            '4242',
          ),
          { recursive: true, force: true, },
        );
        const onceItIsGone = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(onceItIsGone.action,).toBe('cleared',);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
      },
    },),
    it({
      name: 'answers that no scratch folder is there, and deletes nothing of another run',
      fn: async () => {
        await using home = await makeHome();
        /**
         Another run's scratch folder, which this run's clearing must not touch.
         */
        const another = join(
          home.agentScratchFolder,
          `another-run${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          another,
          'measurements.txt',
        ), text: 'another run\'s', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('nothing-there',);
        expect(outcome.line,).toContain(`copy-route${SCRATCH_FOLDER_NAME_END}`,);
        expect(await entriesIn(another,),).toEqual(['measurements.txt',],);
      },
    },),
    it({
      name: 'keeps the folder while a newer run of the same name has started, and clears it once that run is gone',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'build',
          'index.html',
        ), text: '<p>built</p>', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        // A newer attempt of the same name takes the next run folder, which is what a resumed run and a fix run each do.
        const newer = join(
          home.runsFolder,
          'copy-route-2',
        );
        await mkdir(
          newer,
          { recursive: true, },
        );
        const whileTheNewerRunWorks = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(whileTheNewerRunWorks.action,).toBe('kept',);
        expect(reasonOf(whileTheNewerRunWorks,),).toContain('newer run',);
        expect(await entriesIn(folder,),).toEqual([
          'build',
          KEPT_FOLDER_NAME,
        ],);
        // The control arm: the same call, once no newer attempt of the name is there.
        await rm(
          newer,
          { recursive: true, force: true, },
        );
        const whileOnlyThisRunIsThere = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(whileOnlyThisRunIsThere.action,).toBe('cleared',);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
      },
    },),
    it({
      name: 'clears the folder a container build left unreadable, so a person\'s rm -r takes the whole folder',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        /**
         The `mnt` folder the container build left of mode `0o100`, which no removal could list.
         */
        const leaf = await writeTheFolderAContainerBuildLeft({
          folder,
          leafMode: UNREADABLE_LEAF_MODE,
        },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 2, },);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
        // The bits the build left are given back, by name, so a reader of the log knows what was repaired.
        expect(outcome.line,).toContain('temporary-files-pi-wrote',);
        expect(outcome.line,).toContain(leaf,);
        expect(outcome.line,).toContain('0o100',);
        expect(outcome.line,).toContain('0o700',);
        // What the issue asks for: a person standing over the folder runs `rm -r` and no `chmod` of their own.
        await execFileAsync('rm', ['--recursive', '--', folder,],);
        expect(await isThere(folder,),).toBe(false,);
      },
    },),
    it({
      name: 'clears the empty folder a container build left unreadable, which a removal of a person takes too',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        /**
         The `mnt` folder the container build left, this one holding nothing.
         */
        const leaf = join(
          folder,
          'temporary-files-pi-wrote',
          'buildah123',
          'mnt',
        );
        await mkdir(
          leaf,
          { recursive: true, },
        );
        await chmod(
          leaf,
          UNREADABLE_LEAF_MODE,
        );
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 1, },);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
        await execFileAsync('rm', ['--recursive', '--', folder,],);
        expect(await isThere(folder,),).toBe(false,);
      },
    },),
    it({
      name: 'gives back the mode of a folder the run left unreadable, so the folder is removed as it is',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        // A run that took its own scratch folder's mode away is a folder neither this launcher nor a person can list.
        await chmod(
          folder,
          0o500,
        );
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 1, },);
        expect(await isThere(folder,),).toBe(false,);
      },
    },),
    it({
      name: 'leaves an entry whose folders belong to another account, naming the owner and the command that removes it',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        /**
         The `mnt` folder a container build left of mode `0o100`.
         */
        const leaf = await writeTheFolderAContainerBuildLeft({
          folder,
          leafMode: UNREADABLE_LEAF_MODE,
        },);
        // A folder of another account is one whose mode this account may not give back: no test may make such a folder on this machine,
        // so the account the launcher is told it runs as is the fixture.
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
          accountUid: (process.geteuid?.() ?? 0) + 1,
        },);
        expect(outcome.action,).toBe('partly-cleared',);
        expect(outcome,).toMatchObject({ removed: 1, },);
        expect(reasonOf(outcome,),).toContain('could not be removed',);
        expect(outcome.line,).toContain('cleared only in part',);
        // The line names the entry, whose folder it is, and the command a person runs to remove it.
        expect(outcome.line,).toContain('temporary-files-pi-wrote: a removal was refused',);
        expect(outcome.line,).toContain(`left as they are: ${leaf} belongs to uid`,);
        expect(outcome.line,).toContain('is not this account\'s to give back',);
        expect(outcome.line,).toContain(`chmod --recursive u+rwX -- '${folder}/temporary-files-pi-wrote' && rm --recursive --force -- '${folder}/temporary-files-pi-wrote'`,);
        expect(await entriesIn(folder,),).toEqual([
          KEPT_FOLDER_NAME,
          'temporary-files-pi-wrote',
        ],);
      },
    },),
    it({
      name: 'never follows a scratch folder that is a symbolic link',
      fn: async () => {
        await using home = await makeHome();
        /**
         The folder the link names, which holds a file that must stay.
         */
        const elsewhere = join(
          home.home,
          'elsewhere',
        );
        await writeFileIn({ file: join(
          elsewhere,
          'must-stay.txt',
        ), text: 'not this run\'s to remove', },);
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await symlink(
          elsewhere,
          folder,
        );
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('kept',);
        expect(reasonOf(outcome,),).toContain('symbolic link',);
        expect((await lstat(folder,)).isSymbolicLink(),).toBe(true,);
        expect(await entriesIn(elsewhere,),).toEqual(['must-stay.txt',],);
      },
    },),
    it({
      name: 'removes a symbolic link inside the folder as the link it is, and what it named stays',
      fn: async () => {
        await using home = await makeHome();
        /**
         A checkout the run linked to rather than copied, which is not the run's to remove.
         */
        const checkout = join(
          home.home,
          'a-checkout',
        );
        await writeFileIn({ file: join(
          checkout,
          'tracked.txt',
        ), text: 'a file of the checkout', },);
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await mkdir(
          folder,
          { recursive: true, },
        );
        await symlink(
          checkout,
          join(
            folder,
            'link-to-the-checkout',
          ),
        );
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
        expect(await entriesIn(checkout,),).toEqual(['tracked.txt',],);
      },
    },),
    it({
      name: 'removes a folder that held no keep/ whole, and says so',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'build',
          'index.html',
        ), text: '<p>built</p>', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 1, },);
        expect(await isThere(folder,),).toBe(false,);
        expect(outcome.line,).toBe(`the scratch folder ${folder} held no ${KEPT_FOLDER_NAME}/, so it was removed: 1 entry removed`,);
      },
    },),
    it({
      name: 'counts several entries of a folder that held no keep/, and says so',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'build',
          'index.html',
        ), text: '<p>built</p>', },);
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(await isThere(folder,),).toBe(false,);
        expect(outcome.line,).toBe(`the scratch folder ${folder} held no ${KEPT_FOLDER_NAME}/, so it was removed: 2 entries removed`,);
      },
    },),
    it({
      name: 'removes an empty folder, saying that it was empty',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await mkdir(
          folder,
          { recursive: true, },
        );
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 0, },);
        expect(outcome.line,).toBe(`the scratch folder ${folder} was empty, so it was removed`,);
        expect(await isThere(folder,),).toBe(false,);
      },
    },),
    it({
      name: 'clears nothing beside keep/ when the folder holds nothing beside it',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('cleared',);
        expect(outcome,).toMatchObject({ removed: 0, },);
        expect(outcome.line,).toBe(`the scratch folder ${folder} held nothing beside ${KEPT_FOLDER_NAME}/, so nothing was removed`,);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
      },
    },),
    it({
      name: 'finds the keep/ a resumed run left, and clears beside it again when that run ends',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'build',
          'index.html',
        ), text: '<p>built</p>', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        // The resumed run reads its report, and writes the folder a build of its own made.
        expect(await readFile(
          join(
            folder,
            KEPT_FOLDER_NAME,
            'report.md',
          ),
          'utf8',
        ),).toBe('the report',);
        await writeFileIn({ file: join(
          folder,
          'build',
          'again.html',
        ), text: '<p>built again</p>', },);
        const secondEnd = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(secondEnd.action,).toBe('cleared',);
        expect(secondEnd,).toMatchObject({ removed: 1, },);
        expect(await entriesIn(folder,),).toEqual([KEPT_FOLDER_NAME,],);
        expect(await readFile(
          join(
            folder,
            KEPT_FOLDER_NAME,
            'report.md',
          ),
          'utf8',
        ),).toBe('the report',);
      },
    },),
    it({
      name: 'keeps a folder of another account it cannot read, saying what the operating system answered and whose the folder is',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        await chmod(
          folder,
          0o000,
        );
        // A folder of another account is one whose mode this account may not give back: no test may make such a folder on this machine,
        // so the account the launcher is told it runs as is the fixture.
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
          accountUid: (process.geteuid?.() ?? 0) + 1,
        },);
        // The folder is given back its mode first, so the test's own removal of the home reaches what is inside it.
        await chmod(
          folder,
          0o700,
        );
        expect(outcome.action,).toBe('kept',);
        expect(reasonOf(outcome,),).toContain('it could not be read',);
        expect(reasonOf(outcome,),).toContain('is not this account\'s to give back',);
        expect(await entriesIn(folder,),).toEqual(['measurements.txt',],);
      },
    },),
    it({
      name: 'says the folder\'s own mode stands when the folder is another account\'s, so the entries inside it stay',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        await writeFileIn({ file: join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), text: 'the report', },);
        // A folder this account may read and enter but may not write in is one no removal can unlink an entry from.
        await chmod(
          folder,
          0o500,
        );
        // A folder of another account is one whose mode this account may not give back: no test may make such a folder on this machine,
        // so the account the launcher is told it runs as is the fixture.
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
          accountUid: (process.geteuid?.() ?? 0) + 1,
        },);
        expect(outcome.action,).toBe('partly-cleared',);
        expect(outcome,).toMatchObject({ removed: 0, },);
        expect(outcome.line,).toContain(`the scratch folder ${folder} is still there: no entry was removed whole, and 1 entry stayed. `,);
        expect(outcome.line,).toContain('the folder\'s own mode stands:',);
        expect(outcome.line,).toContain('is not this account\'s to give back',);
        expect(await entriesIn(folder,),).toEqual([
          KEPT_FOLDER_NAME,
          'measurements.txt',
        ],);
      },
    },),
    it({
      name: 'keeps the folder when the folder that holds every run\'s scratch may not be read, and repairs nothing outside the run\'s own folder',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        // The folder every run's scratch lives in is not the run's own, so its mode is not this launcher's to give back. A mode of
        // `0o600` lets the test read its own fixture back and lets nothing look inside the run's folder.
        await chmod(
          home.agentScratchFolder,
          0o600,
        );
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('kept',);
        expect(reasonOf(outcome,),).toContain('could not be read or cleared',);
        expect((await lstat(home.agentScratchFolder,)).mode & 0o700,).toBe(0o600,);
        await chmod(
          home.agentScratchFolder,
          0o700,
        );
        expect(await entriesIn(folder,),).toEqual(['measurements.txt',],);
      },
    },),
    it({
      name: 'says the folder itself is still there when the folder that holds every run\'s scratch may not be written in',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          folder,
          'measurements.txt',
        ), text: '12 runs', },);
        // A folder this account may read and enter but may not write in is one its entries may be unlinked from and itself may not:
        // the folder that holds every run's scratch is not the run's own, so its mode is not this launcher's to give back.
        await chmod(
          home.agentScratchFolder,
          0o500,
        );
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        await chmod(
          home.agentScratchFolder,
          0o700,
        );
        expect(outcome.action,).toBe('partly-cleared',);
        expect(outcome,).toMatchObject({ removed: 1, stayed: [], },);
        expect(reasonOf(outcome,),).toContain('the folder itself could not be removed',);
        expect(outcome.line,).toContain(folder,);
        expect(outcome.line,).toContain('1 entry removed',);
        expect(outcome.line,).toContain('EACCES',);
        // The folder's own name is there, empty, for whoever may remove it.
        expect(await entriesIn(folder,),).toEqual([],);
      },
    },),
    it({
      name: 'keeps a path that is not a folder, since what it names is not this run\'s',
      fn: async () => {
        await using home = await makeHome();
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFile(
          folder,
          'a file where a folder would be',
        );
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('kept',);
        expect(reasonOf(outcome,),).toContain('not a folder',);
        expect(await readFile(
          folder,
          'utf8',
        ),).toBe('a file where a folder would be',);
      },
    },),
    it({
      name: 'refuses a run with no name before anything is deleted',
      fn: async () => {
        await using home = await makeHome();
        /**
         A folder the empty name would be joined to, which no call may remove from.
         */
        const folderOfAnEmptyName = join(
          home.agentScratchFolder,
          SCRATCH_FOLDER_NAME_END,
        );
        await writeFileIn({ file: join(
          folderOfAnEmptyName,
          'measurements.txt',
        ), text: '12 runs', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: '',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('refused',);
        expect(outcome.line,).toContain('has no name',);
        expect(outcome.line,).toContain('nothing was deleted',);
        expect(await entriesIn(folderOfAnEmptyName,),).toEqual(['measurements.txt',],);
      },
    },),
    it({
      name: 'refuses a scratch root that is not an absolute path, before anything is deleted',
      fn: async () => {
        /**
         A root written the way a home directory that is empty or relative would leave it.
         */
        const relativeRoot = process.cwd();
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: 'temp/agent',
          runsFolder: '/runs',
          runFolder: '/runs/copy-route-1',
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: join(
            relativeRoot,
            'no-processes-here',
          ),
        },);
        expect(outcome.action,).toBe('refused',);
        expect(outcome.line,).toContain('not an absolute path',);
        expect(outcome.line,).toContain('temp/agent',);
      },
    },),
    it({
      name: 'refuses a run name that would name a folder outside the root, and deletes nothing outside it',
      fn: async () => {
        await using home = await makeHome();
        /**
         The folder a name holding `..` would reach, which holds a file that must stay.
         */
        const outside = join(
          home.home,
          'temp',
          `escape${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFileIn({ file: join(
          outside,
          'must-stay.txt',
        ), text: 'not this run\'s to remove', },);
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runsFolder: home.runsFolder,
          runFolder: home.runFolder,
          runName: '../escape',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: home.processFolder,
        },);
        expect(outcome.action,).toBe('refused',);
        expect(outcome.line,).toContain('path separator',);
        expect(await entriesIn(outside,),).toEqual(['must-stay.txt',],);
      },
    },),
    it({
      name: 'refuses an empty scratch root, naming the empty value rather than a folder',
      fn: async () => {
        const outcome = await clearScratchFolderOfARun({
          agentScratchFolder: '',
          runsFolder: '/runs',
          runFolder: '/runs/copy-route-1',
          runName: 'copy-route',
          unitEnded: true,
          ownWorkStillRuns: false,
          processFolder: '/proc',
        },);
        expect(outcome.action,).toBe('refused',);
        expect(outcome.line,).toContain('it is empty',);
      },
    },),
  ],
},);

await describe({
  name: scratchFolderOfARun.name,
  children: [
    it({
      name: 'names the folder from the root every run\'s scratch lives in and the run\'s name',
      fn: async () => {
        expect(scratchFolderOfARun({
          agentScratchFolder: '/fixture/homedir/temp/agent',
          runName: 'copy-route',
        },),).toEqual({ folder: `/fixture/homedir/temp/agent/copy-route${SCRATCH_FOLDER_NAME_END}`, },);
      },
    },),
    it({
      name: 'names no folder for a run whose name holds a separator, and says why',
      fn: async () => {
        /**
         What the name answered.
         */
        const named = scratchFolderOfARun({
          agentScratchFolder: '/fixture/homedir/temp/agent',
          runName: 'a/b',
        },);
        expect(refusalOf(named,),).toContain('/fixture/homedir/temp/agent',);
        expect(named,).not.toHaveProperty('folder',);
      },
    },),
  ],
},);

await describe({
  name: namedScratchFolderOfARun.name,
  children: [
    it({
      name: 'answers the folder a run writes in, which is the one scratchFolderOfARun names',
      fn: async () => {
        expect(namedScratchFolderOfARun({
          agentScratchFolder: '/fixture/homedir/temp/agent',
          runName: 'copy-route',
        },),).toBe(`/fixture/homedir/temp/agent/copy-route${SCRATCH_FOLDER_NAME_END}`,);
      },
    },),
    ...[
      {
        name: 'a home that is not an absolute path',
        agentScratchFolder: 'a-home/temp/agent',
        runName: 'copy-route',
      },
      {
        name: 'a run name holding a path separator',
        agentScratchFolder: '/fixture/homedir/temp/agent',
        runName: '../somebody-else',
      },
      {
        name: 'the empty run name',
        agentScratchFolder: '/fixture/homedir/temp/agent',
        runName: '',
      },
    ].map(function refusesOne(fixture,) {
      return it({
        name: `refuses ${fixture.name} with the sentence scratchFolderOfARun answers, so a start prints one wording`,
        fn: async () => {
          /**
           What the naming answered for this fixture.
           */
          let caught: unknown;
          try {
            namedScratchFolderOfARun({
              agentScratchFolder: fixture.agentScratchFolder,
              runName: fixture.runName,
            },);
          }
          catch (error) {
            caught = error;
          }
          expect(caught,).toBeInstanceOf(ScratchFolderNotNamedError,);
          expect((caught as ScratchFolderNotNamedError).refusal,)
            .toBe(refusalOf(scratchFolderOfARun({
              agentScratchFolder: fixture.agentScratchFolder,
              runName: fixture.runName,
            },),),);
        },
      },);
    },),
  ],
},);

await describe({
  name: makeScratchFolderOfARun.name,
  children: [
    it({
      name: 'makes the folder the run writes in, and says it made it',
      fn: async () => {
        await using home = await makeHome();
        /**
         The folder the launcher is to make.
         */
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        /**
         What making it answered.
         */
        const made = await makeScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runName: 'copy-route',
        },);
        expect(made,).toEqual({
          folder,
          action: 'made',
          line: `scratch folder: ${folder} was made, and the run reads its path in its first prompt`,
        },);
        expect((await lstat(folder,)).isDirectory(),).toBe(true,);
      },
    },),
    it({
      name: 'leaves a folder that is already there, and everything in it, exactly as it was',
      fn: async () => {
        await using home = await makeHome();
        /**
         The folder a run of this name left before this start, with the report the reader of that run needs.
         */
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await mkdir(join(
          folder,
          KEPT_FOLDER_NAME,
        ), { recursive: true, },);
        await writeFile(join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), 'the report',);
        await writeFile(join(
          folder,
          'keepsake',
        ), 'a file that only starts with keep',);
        /**
         What making the folder answered.
         */
        const made = await makeScratchFolderOfARun({
          agentScratchFolder: home.agentScratchFolder,
          runName: 'copy-route',
        },);
        expect(made.action,).toBe('already-there',);
        expect(made.line,).toBe(`scratch folder: ${folder} was already there, and is left as it is`,);
        expect((await readdir(folder,)).toSorted(),).toEqual([
          KEPT_FOLDER_NAME,
          'keepsake',
        ],);
        expect(await readFile(join(
          folder,
          KEPT_FOLDER_NAME,
          'report.md',
        ), 'utf8',),).toBe('the report',);
      },
    },),
    it({
      name: 'makes the folders above it as well, the way a runs folder that is not there yet is made',
      fn: async () => {
        await using home = await makeHome();
        /**
         A home whose `temp/agent` no start has made yet, which is what the first run of a fresh home meets.
         */
        const fresh = join(
          home.home,
          'a-second-home',
        );
        /**
         What making the folder answered.
         */
        const made = await makeScratchFolderOfARun({
          agentScratchFolder: join(
            fresh,
            ...AGENT_SCRATCH_FOLDER_PARTS,
          ),
          runName: 'copy-route',
        },);
        expect(made.action,).toBe('made',);
        expect((await lstat(made.folder,)).isDirectory(),).toBe(true,);
      },
    },),
    it({
      name: 'refuses a symbolic link under the folder\'s name, because the clearing that follows the run never follows one',
      fn: async () => {
        await using home = await makeHome();
        /**
         A folder of somebody else's, which the link under this run's name points at.
         */
        const elsewhere = join(
          home.home,
          'somebody-elses-folder',
        );
        await mkdir(elsewhere, { recursive: true, },);
        /**
         The run's scratch folder's name, taken by a link.
         */
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await symlink(
          elsewhere,
          folder,
          'dir',
        );
        /**
         What making the folder answered.
         */
        let caught: unknown;
        try {
          await makeScratchFolderOfARun({
            agentScratchFolder: home.agentScratchFolder,
            runName: 'copy-route',
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(ScratchFolderNotMadeError,);
        expect((caught as ScratchFolderNotMadeError).folder,).toBe(folder,);
        expect((caught as Error).message,).toContain('symbolic link',);
        // Nothing was written through the link: the folder it names is as empty as it was.
        expect(await readdir(elsewhere,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a path that is not a folder under the name, since what is there is not this run\'s',
      fn: async () => {
        await using home = await makeHome();
        /**
         The run's scratch folder's name, taken by a file.
         */
        const folder = join(
          home.agentScratchFolder,
          `copy-route${SCRATCH_FOLDER_NAME_END}`,
        );
        await writeFile(folder, 'a file somebody else left',);
        /**
         What making the folder answered.
         */
        let caught: unknown;
        try {
          await makeScratchFolderOfARun({
            agentScratchFolder: home.agentScratchFolder,
            runName: 'copy-route',
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(ScratchFolderNotMadeError,);
        expect((caught as Error).message,).toContain('is not a folder',);
        expect(await readFile(folder, 'utf8',),).toBe('a file somebody else left',);
      },
    },),
    it({
      name: 'makes nothing when no folder may be named, with the sentence a start prints',
      fn: async () => {
        await using home = await makeHome();
        /**
         What making the folder answered for a name that would land outside the folder every run's scratch lives in.
         */
        let caught: unknown;
        try {
          await makeScratchFolderOfARun({
            agentScratchFolder: home.agentScratchFolder,
            runName: 'a/b',
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(ScratchFolderNotNamedError,);
        /**
         Where a folder named by the separator would have landed, which is beside the folder every run's scratch lives in.
         */
        const outside = join(
          home.agentScratchFolder,
          '..',
          'b-scratch',
        );
        // The name would have put the folder there rather than under it, so nothing was made either.
        await expect(lstat(outside,),).rejects.toThrow('ENOENT',);
      },
    },),
  ],
},);
