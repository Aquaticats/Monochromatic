/**
 Tests the removal of old Pants run leftovers from one checkout's work directory.
 */

import {
  existsSync,
} from 'node:fs';
import {
  lstat,
  mkdir,
  open,
  readFile,
  symlink,
  utimes,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  PANTS_LEFTOVER_MAXIMUM_AGE_MS,
  pantsLeftoversSummary,
  removeOldPantsLeftovers,
} from '../dist/final/node/testing.mjs';

//region Constants

/**
 Milliseconds in one second for the time stamps the fixture sets.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Seconds in one hour for the age fixtures.
 */
const SECONDS_PER_HOUR = 60 * 60;

/**
 Age safely older than the one-day limit.
 */
const OLD_AGE_MS = PANTS_LEFTOVER_MAXIMUM_AGE_MS + (SECONDS_PER_HOUR * MILLISECONDS_PER_SECOND);

/**
 Age safely younger than the one-day limit.
 */
const YOUNG_AGE_MS = SECONDS_PER_HOUR * MILLISECONDS_PER_SECOND;

/**
 Relative path of the work directory inside a fixture checkout.
 */
const WORKDIR_PATH = join('.pants.d', 'workdir',);

/**
 Relative path of the run tracker folder inside the work directory.
 */
const RUN_TRACKER_PATH = join(WORKDIR_PATH, 'run-tracker',);

/**
 Name of one old Pants run folder.
 */
const OLD_RUN_FOLDER = 'pants_run_old';

/**
 Name of one young Pants run folder.
 */
const YOUNG_RUN_FOLDER = 'pants_run_young';

/**
 Name of one old Pants exception log.
 */
const OLD_EXCEPTION_LOG = 'exceptions.123456.log';

/**
 Name of one old Pants run folder that a process keeps open.
 */
const RUNNING_RUN_FOLDER = 'pants_run_running';

//endregion Constants

//region Fixtures

/**
 Set a path's modification time to the given age before now.

 @param path - folder or file path

 @param ageMs - how long before now it last changed
 */
async function setAge(path: string, ageMs: number,): Promise<void> {
  /**
   Time stamp the fixture writes.
   */
  const when = new Date(Date.now() - ageMs,);
  await utimes(path, when, when,);
}

/**
 Make an old Pants run folder with its logs file.

 @param checkout - fixture checkout

 @param name - folder name under `run-tracker`

 @param ageMs - how old the folder is
 */
async function makeRunFolder(checkout: string, name: string, ageMs: number,): Promise<string> {
  /**
   Absolute path of the run folder.
   */
  const folder = join(checkout, RUN_TRACKER_PATH, name,);
  await mkdir(folder, { recursive: true, },);
  await writeFile(join(folder, 'logs',), 'a log line\n', 'utf8',);
  await setAge(folder, ageMs,);
  return folder;
}

/**
 Make a file directly under a checkout's work directory.

 @param checkout - fixture checkout

 @param name - file name

 @param ageMs - how old the file is

 @returns absolute file path
 */
async function makeWorkdirFile(checkout: string, name: string, ageMs: number,): Promise<string> {
  /**
   Absolute path of the file.
   */
  const file = join(checkout, WORKDIR_PATH, name,);
  await mkdir(join(checkout, WORKDIR_PATH,), { recursive: true, },);
  await writeFile(file, 'text\n', 'utf8',);
  await setAge(file, ageMs,);
  return file;
}

//endregion Fixtures

await describe({
  name: removeOldPantsLeftovers.name,
  children: [
    it({
      name: 'removes an old Pants run folder and counts it',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pants-leftover-old-', },);
        /**
         Fixture checkout.
         */
        const checkout = directory.path;
        /**
         Old run folder.
         */
        const oldFolder = await makeRunFolder(checkout, OLD_RUN_FOLDER, OLD_AGE_MS,);
        /**
         What the cleanup did.
         */
        const report = await removeOldPantsLeftovers({ repository: checkout, },);
        expect(existsSync(oldFolder,),).toBe(false,);
        expect(report.removedRunFolders,).toEqual([`run-tracker/${OLD_RUN_FOLDER}`,],);
        expect(pantsLeftoversSummary(report,),).toContain('removed 1 old Pants run folders',);
      },
    },),
    it({
      name: 'keeps a young Pants run folder',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pants-leftover-young-', },);
        /**
         Fixture checkout.
         */
        const checkout = directory.path;
        /**
         Young run folder.
         */
        const youngFolder = await makeRunFolder(checkout, YOUNG_RUN_FOLDER, YOUNG_AGE_MS,);
        /**
         Old run folder beside it, which proves the cleanup acts on this checkout.
         */
        const oldFolder = await makeRunFolder(checkout, OLD_RUN_FOLDER, OLD_AGE_MS,);
        /**
         What the cleanup did.
         */
        const report = await removeOldPantsLeftovers({ repository: checkout, },);
        expect(existsSync(youngFolder,),).toBe(true,);
        expect(existsSync(oldFolder,),).toBe(false,);
        expect(report.removedRunFolders,).toEqual([`run-tracker/${OLD_RUN_FOLDER}`,],);
      },
    },),
    it({
      name: 'removes an old exception log and counts it',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pants-leftover-exception-', },);
        /**
         Fixture checkout.
         */
        const checkout = directory.path;
        /**
         Old exception log.
         */
        const oldLog = await makeWorkdirFile(checkout, OLD_EXCEPTION_LOG, OLD_AGE_MS,);
        /**
         What the cleanup did.
         */
        const report = await removeOldPantsLeftovers({ repository: checkout, },);
        expect(existsSync(oldLog,),).toBe(false,);
        expect(report.removedExceptionLogs,).toEqual([OLD_EXCEPTION_LOG,],);
        expect(pantsLeftoversSummary(report,),).toContain('1 old exception logs',);
      },
    },),
    it({
      name: 'keeps old entries with other names and the pids folder',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pants-leftover-names-', },);
        /**
         Fixture checkout.
         */
        const checkout = directory.path;
        /**
         Names that are not a Pants run folder or an exception log.
         */
        const keptPaths = await Promise.all([
          makeWorkdirFile(checkout, 'exceptions.log', OLD_AGE_MS,),
          makeWorkdirFile(checkout, 'exceptions.abc.log', OLD_AGE_MS,),
          makeWorkdirFile(checkout, 'exceptions.123.txt', OLD_AGE_MS,),
          makeWorkdirFile(checkout, 'other.log', OLD_AGE_MS,),
          makeWorkdirFile(checkout, 'pants_run_file', OLD_AGE_MS,),
          makeRunFolder(checkout, 'another_folder', OLD_AGE_MS,),
        ],);
        /**
         Old valid folder and log beside them, which must go.
         */
        const removedFolder = await makeRunFolder(checkout, OLD_RUN_FOLDER, OLD_AGE_MS,);
        const removedLog = await makeWorkdirFile(checkout, OLD_EXCEPTION_LOG, OLD_AGE_MS,);
        /**
         Old pid metadata that cleanup must never touch.
         */
        const pidFile = join(checkout, '.pants.d', 'pids', '12345', 'meta',);
        await mkdir(join(checkout, '.pants.d', 'pids', '12345',), { recursive: true, },);
        await writeFile(pidFile, 'pid\n', 'utf8',);
        await setAge(pidFile, OLD_AGE_MS,);
        /**
         What the cleanup did.
         */
        const report = await removeOldPantsLeftovers({ repository: checkout, },);
        expect(existsSync(removedFolder,),).toBe(false,);
        expect(existsSync(removedLog,),).toBe(false,);
        expect(report.removedRunFolders,).toEqual([`run-tracker/${OLD_RUN_FOLDER}`,],);
        expect(report.removedExceptionLogs,).toEqual([OLD_EXCEPTION_LOG,],);
        for (const path of keptPaths) {
          expect(existsSync(path,),).toBe(true,);
        }
        expect(existsSync(pidFile,),).toBe(true,);
      },
    },),
    it({
      name: 'keeps a link and its target',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pants-leftover-link-', },);
        /**
         Fixture checkout.
         */
        const checkout = join(directory.path, 'checkout',);
        /**
         Folder outside the checkout holding the link targets.
         */
        const targetRoot = join(directory.path, 'targets',);
        /**
         Old target folder of the run folder link.
         */
        const targetFolder = join(targetRoot, OLD_RUN_FOLDER,);
        await mkdir(targetFolder, { recursive: true, },);
        await writeFile(join(targetFolder, 'logs',), 'keep\n', 'utf8',);
        await setAge(targetFolder, OLD_AGE_MS,);
        /**
         Old target file of the exception log link.
         */
        const targetLog = join(targetRoot, 'target.log',);
        await writeFile(targetLog, 'keep\n', 'utf8',);
        await setAge(targetLog, OLD_AGE_MS,);
        await mkdir(join(checkout, RUN_TRACKER_PATH,), { recursive: true, },);
        /**
         Link carrying a Pants run folder name.
         */
        const linkedFolder = join(checkout, RUN_TRACKER_PATH, 'pants_run_linked',);
        await symlink(targetFolder, linkedFolder,);
        /**
         Link carrying an exception log name.
         */
        const linkedLog = join(checkout, WORKDIR_PATH, OLD_EXCEPTION_LOG,);
        await symlink(targetLog, linkedLog,);
        /**
         Old regular entries beside the links, which must go.
         */
        const removedFolder = await makeRunFolder(checkout, OLD_RUN_FOLDER, OLD_AGE_MS,);
        const removedLog = await makeWorkdirFile(checkout, 'exceptions.7.log', OLD_AGE_MS,);
        /**
         What the cleanup did.
         */
        const report = await removeOldPantsLeftovers({ repository: checkout, },);
        expect(existsSync(removedFolder,),).toBe(false,);
        expect(existsSync(removedLog,),).toBe(false,);
        expect(report.removedRunFolders,).toEqual([`run-tracker/${OLD_RUN_FOLDER}`,],);
        expect(report.removedExceptionLogs,).toEqual(['exceptions.7.log',],);
        expect((await lstat(linkedFolder,)).isSymbolicLink(),).toBe(true,);
        expect((await lstat(linkedLog,)).isSymbolicLink(),).toBe(true,);
        expect(await readFile(join(targetFolder, 'logs',), 'utf8',),).toBe('keep\n',);
        expect(await readFile(targetLog, 'utf8',),).toBe('keep\n',);
      },
    },),
    it({
      name: 'never follows a linked work directory',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pants-leftover-workdir-link-', },);
        /**
         Fixture checkout.
         */
        const checkout = join(directory.path, 'checkout',);
        /**
         Target folder outside the checkout holding an old run folder and log.
         */
        const targetWorkdir = join(directory.path, 'linked-target',);
        /**
         Old run folder inside the target work directory.
         */
        const targetRunFolder = join(targetWorkdir, 'run-tracker', OLD_RUN_FOLDER,);
        await mkdir(targetRunFolder, { recursive: true, },);
        await writeFile(join(targetRunFolder, 'logs',), 'keep\n', 'utf8',);
        await setAge(targetRunFolder, OLD_AGE_MS,);
        /**
         Old exception log inside the target work directory.
         */
        const targetLog = join(targetWorkdir, OLD_EXCEPTION_LOG,);
        await writeFile(targetLog, 'keep\n', 'utf8',);
        await setAge(targetLog, OLD_AGE_MS,);
        await mkdir(join(checkout, '.pants.d',), { recursive: true, },);
        /**
         Link at the work directory path.
         */
        const workdirLink = join(checkout, WORKDIR_PATH,);
        await symlink(targetWorkdir, workdirLink,);
        /**
         Second checkout with a real work directory holding an old run folder, which must go.
         */
        const realCheckout = join(directory.path, 'real-checkout',);
        const removedFolder = await makeRunFolder(realCheckout, OLD_RUN_FOLDER, OLD_AGE_MS,);
        /**
         What the cleanup did on both checkouts.
         */
        const linkedReport = await removeOldPantsLeftovers({ repository: checkout, },);
        const realReport = await removeOldPantsLeftovers({ repository: realCheckout, },);
        expect(linkedReport.removedRunFolders,).toEqual([],);
        expect(linkedReport.removedExceptionLogs,).toEqual([],);
        expect((await lstat(workdirLink,)).isSymbolicLink(),).toBe(true,);
        expect(existsSync(targetRunFolder,),).toBe(true,);
        expect(existsSync(targetLog,),).toBe(true,);
        expect(existsSync(removedFolder,),).toBe(false,);
        expect(realReport.removedRunFolders,).toEqual([`run-tracker/${OLD_RUN_FOLDER}`,],);
      },
    },),
    it({
      name: 'keeps an old run folder a running process holds open',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pants-leftover-running-', },);
        /**
         Fixture checkout.
         */
        const checkout = directory.path;
        /**
         Old run folder held open by this test process.
         */
        const runningFolder = await makeRunFolder(checkout, RUNNING_RUN_FOLDER, OLD_AGE_MS,);
        /**
         Open descriptor to the folder's logs file.
         */
        await using handle = await open(join(runningFolder, 'logs',), 'a',);
        expect(handle.fd,).toBeGreaterThan((-1),);
        /**
         What the cleanup did while the descriptor was open.
         */
        const report = await removeOldPantsLeftovers({ repository: checkout, },);
        expect(report.removedRunFolders,).toEqual([],);
        expect(report.keptInUse,).toEqual([`run-tracker/${RUNNING_RUN_FOLDER}`,],);
        expect(existsSync(runningFolder,),).toBe(true,);
      },
    },),
    it({
      name: 'does nothing for a checkout without .pants.d',
      fn: async () => {
        await using directory = await usingTempDirectory({ prefix: 'pants-leftover-no-pants-', },);
        /**
         Fixture checkout without `.pants.d`.
         */
        const checkout = join(directory.path, 'empty-checkout',);
        /**
         Second checkout whose old run folder must go, which proves the cleanup acts here.
         */
        const otherCheckout = join(directory.path, 'other-checkout',);
        const removedFolder = await makeRunFolder(otherCheckout, OLD_RUN_FOLDER, OLD_AGE_MS,);
        /**
         What the cleanup did.
         */
        const report = await removeOldPantsLeftovers({ repository: checkout, },);
        const otherReport = await removeOldPantsLeftovers({ repository: otherCheckout, },);
        expect(report.removedRunFolders,).toEqual([],);
        expect(report.removedExceptionLogs,).toEqual([],);
        expect(report.keptInUse,).toEqual([],);
        expect(report.failures,).toEqual([],);
        expect(existsSync(removedFolder,),).toBe(false,);
        expect(otherReport.removedRunFolders,).toEqual([`run-tracker/${OLD_RUN_FOLDER}`,],);
      },
    },),
  ],
},);
