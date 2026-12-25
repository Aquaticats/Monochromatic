/**
 What one plain backup of one small file does to the drive: the files it opens and reads, what it changes, and the
 programs it starts.

 A person runs `backup-path` before editing a path and waits for it, and the command copies the named file into a folder
 named after the moment. A fast drive hides disk work, so the work is counted and never timed:
 the one source file is read once, the one copy is opened, given zero length and written once,
 the two folders the backup lands in are each made once, each file the built command needs is read once,
 and no program besides Node is started.

 Manifests and looks at files are left out of that bound: how often Node reads a `package.json` or looks at a path
 follows its module search and is not this command's work.

 Linux and `strace` only.

 @module
 */

import {
  describe,
  expect,
  it,
  type WorkAllowed,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectDiskWorkOfRunWithin,
  readingEachFileOnce,
} from '@monochromatic-dev/test-harness-core/ts/expect-disk-work-of-a-run.ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  readFile,
  readdir,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  isAbsolute,
  join,
  relative,
} from 'node:path';
import { fileURLToPath, } from 'node:url';

/**
 Built command the package manifest and README name, which a person runs.
 */
const COMMAND_PATH = fileURLToPath(new URL('../dist/final/node/index.mjs', import.meta.url,),);

/**
 Folder of what the build wrote, whose files the command reads to start.
 */
const BUILD_FOLDER = fileURLToPath(new URL('../dist/final/node/', import.meta.url,),);

/**
 Name of the one small file the backup copies.
 */
const SOURCE_NAME = 'note.txt';

/**
 Text of the one small file the backup copies.
 */
const SOURCE_TEXT = 'content before the edit\n';

/**
 Name of the backup root the command creates beside the file it copies.
 */
const BACKUP_ROOT_NAME = 'bak';

/**
 For a kind of work this test does not bound.
 */
const ANY_NUMBER = Number.POSITIVE_INFINITY;

/**
 Calls that write one small file whole: the one that hands the text to the drive.
 */
const WRITES_OF_ONE_COPY = 1;

/**
 Calls that give the new copy zero length before its text is written, as Node's `fs.cp` does once.
 */
const CHANGES_TO_WRITE_ONE_COPY = 1;

/**
 Calls that make one folder that was absent.
 */
const CHANGES_TO_MAKE_ONE_FOLDER = 1;

await describe({
  name: 'how much disk a backup of one file takes',
  concurrency: 1,
  children: [
    it({
      name: 'reads the one small file once, writes its copy once, makes its folders once and starts no other program',
      fn: async () => {
        await using scratch = await usingTempDirectory({ prefix: 'disk-work-of-a-backup-', },);
        /**
         Folder of the run, under the one name the kernel gives it.
         */
        const home = await realpath(scratch.path,);
        /**
         The one small file the command copies.
         */
        const sourcePath = join(
          home,
          SOURCE_NAME,
        );
        await writeFile(
          sourcePath,
          SOURCE_TEXT,
        );
        /**
         Folder the command creates for the backup, beside the file it copies.
         */
        const backupRoot = join(
          home,
          BACKUP_ROOT_NAME,
        );
        /**
         Built command under the name the kernel gives it.
         */
        const command = await realpath(COMMAND_PATH,);

        /**
         What one backup may do to one path.

         @param path - path the backup touched

         @returns the most allowed

         @example
         ```ts
         await allowed(sourcePath,);
         ```
         */
        async function allowed(path: string,): Promise<WorkAllowed> {
          // The one file is read whole once, and Node looks at it as often as its own calls do.
          if (path === sourcePath) {
            return {
              ...await readingEachFileOnce(path,),
              stats: ANY_NUMBER,
            };
          }
          // The built command is read whole once, and Node looks at it as often as its own loader does.
          if (path === command) {
            return {
              ...await readingEachFileOnce(path,),
              stats: ANY_NUMBER,
            };
          }
          /**
           Path of this path inside the backup root, when it is inside it.
           */
          const underBackup = relative(
            backupRoot,
            path,
          );
          /**
           Parts of the path inside the backup root.
           */
          const partsUnderBackup = underBackup.split('/',);
          // Making a folder that is absent is one change, and Node looks at it after.
          if (path === backupRoot) {
            return {
              changes: CHANGES_TO_MAKE_ONE_FOLDER,
              stats: ANY_NUMBER,
            };
          }
          // The timestamped folder is made once.
          if ((!isAbsolute(underBackup,))
            && (!underBackup.startsWith('..',))
            && (partsUnderBackup.length === 1)) {
            return {
              changes: CHANGES_TO_MAKE_ONE_FOLDER,
              stats: ANY_NUMBER,
            };
          }
          // The copy is opened once, given zero length once and written once, and Node looks at it as often as it does.
          if ((!isAbsolute(underBackup,))
            && (!underBackup.startsWith('..',))
            && (partsUnderBackup.length === 2)
            && (partsUnderBackup[1] === SOURCE_NAME)) {
            return {
              opens: 1,
              writes: WRITES_OF_ONE_COPY,
              changes: CHANGES_TO_WRITE_ONE_COPY,
              stats: ANY_NUMBER,
            };
          }
          // Node looks for a `package.json` beside the built file, where none is.
          if (path.endsWith('/package.json',)) {
            return {
              failedOpens: 1,
              stats: ANY_NUMBER,
            };
          }
          // Every other look costs no bytes and belongs to Node's own search.
          return { stats: ANY_NUMBER, };
        }

        const run = await expectDiskWorkOfRunWithin({
          what: 'one backup of one small file',
          command: process.execPath,
          args: [
            command,
            SOURCE_NAME,
          ],
          env: {
            HOME: home,
            TMPDIR: home,
            PATH: '/usr/bin:/bin',
          },
          cwd: home,
          folders: [
            home,
            BUILD_FOLDER,
          ],
          allowed,
          mustOpen: [
            command,
            sourcePath,
          ],
        },);
        // A command that did not run would prove nothing: its line names the file it copied.
        expect(run.outputText,).toBe(`Backing up ${SOURCE_NAME}\n`,);
        /**
         Folders the command made inside the backup root, each named after the moment of the copy.
         */
        const backupFolders = await readdir(backupRoot,);
        expect(backupFolders,).toHaveLength(1,);
        /**
         Folder the command made for this one backup.
         */
        const backupFolder = backupFolders[0]
          ?? '';
        expect(backupFolder,).toMatch(/^\d{4}-\d{2}-\d{2}T\d{6}\.\d{3}Z$/u,);
        // The copy holds the file's text whole.
        expect(await readFile(join(
          backupRoot,
          backupFolder,
          SOURCE_NAME,
        ), 'utf8',),).toBe(SOURCE_TEXT,);
      },
      timeout: 300_000,
    },),
  ],
},);
