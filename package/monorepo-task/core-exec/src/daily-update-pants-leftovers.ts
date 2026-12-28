/**
 Removes what old Pants runs left in the main checkout's work directory: run folders and exception logs older than one
 day, never through a link and never a run folder a running Pants process still writes to.

 @module
 */

import {
  lstat,
  readdir,
  rm,
  unlink,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  folderIsOpen,
  isDigits,
  isMissingPathError,
  NO_PROCFS,
  openFilePaths,
} from './daily-update-pants-leftovers-process.ts';

//region Constants

/**
 Hours in one day.
 */
const HOURS_PER_DAY = 24;

/**
 Minutes in one hour.
 */
const MINUTES_PER_HOUR = 60;

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 Age past which a Pants run folder or exception log may be removed.
 */
export const PANTS_LEFTOVER_MAXIMUM_AGE_MS: number = HOURS_PER_DAY * MINUTES_PER_HOUR
  * SECONDS_PER_MINUTE
  * MILLISECONDS_PER_SECOND;

/**
 Repository-relative path of Pants's work directory.
 */
const PANTS_WORKDIR_PATH = '.pants.d/workdir';

/**
 Folder under the work directory holding one folder per Pants run.
 */
const RUN_TRACKER_FOLDER = 'run-tracker';

/**
 Prefix of one Pants run folder.
 */
const PANTS_RUN_PREFIX = 'pants_run_';

/**
 Prefix of a Pants exception log file.
 */
const EXCEPTION_LOG_PREFIX = 'exceptions.';

/**
 Suffix of a Pants exception log file.
 */
const EXCEPTION_LOG_SUFFIX = '.log';

/**
 Path of the process table the running-Pants check reads open files from.
 */
const PROC_ROOT = '/proc';

//endregion Constants

//region Types

/**
 What one cleanup removed, kept, and failed to remove.
 */
export type PantsLeftoversReport = {
  /**
   Run folder names removed, relative to the work directory.
   */
  readonly removedRunFolders: readonly string[];
  /**
   Exception log file names removed, relative to the work directory.
   */
  readonly removedExceptionLogs: readonly string[];
  /**
   Old run folder names kept because a running process holds a file inside them.
   */
  readonly keptInUse: readonly string[];
  /**
   One line per removal that failed, empty when every selected path was removed.
   */
  readonly failures: readonly string[];
  /**
   Whether this report only names what would go and removed nothing.
   */
  readonly dryRun: boolean;
};

/**
 One Pants run folder that may be removed.
 */
type RunFolderCandidate = {
  readonly name: string;
  readonly path: string;
};

/**
 Mutable collections of one report while the cleanup fills them.
 */
type MutableReport = {
  readonly removedRunFolders: string[];
  readonly removedExceptionLogs: string[];
  readonly keptInUse: string[];
  readonly failures: string[];
  readonly dryRun: boolean;
};

//endregion Types

//region Report

/**
 The one line the daily update's report carries about a cleanup.

 @param report - what the cleanup did

 @returns the summary line

 @example
 ```ts
 pantsLeftoversSummary({ removedRunFolders: [], removedExceptionLogs: [], keptInUse: [], failures: [], dryRun: false, },);
 ```
 */
export function pantsLeftoversSummary(report: PantsLeftoversReport,): string {
  /**
   Counts and kept folders phrased for the journal.
   */
  const verb = report.dryRun ? 'would remove' : 'removed';
  /**
   Clauses of the summary line.
   */
  const parts = [
    `${verb} ${String(report.removedRunFolders
      .length,)} old Pants run folders and ${String(report.removedExceptionLogs
        .length,)} old exception logs from ${PANTS_WORKDIR_PATH}`,
  ];
  if (report.keptInUse
    .length
    > 0) {
    parts.push(
      `kept ${String(report.keptInUse
        .length,)} old run folders a running Pants process still writes to`,
    );
  }
  return `Pants leftovers: ${parts.join('; ',)}`;
}

//endregion Report

//region Entry names and failure lines

/**
 Whether a path is a real directory, not a link or a missing path.

 @param path - absolute path

 @returns true when an lstat answer is a directory
 */
async function isRealDirectory(path: string,): Promise<boolean> {
  try {
    return (await lstat(path,)).isDirectory();
  }
  catch (error) {
    if (isMissingPathError(error,))
      return false;
    throw error;
  }
}

/**
 Whether a name is one Pants exception log: `exceptions.<digits>.log`.

 @param name - directory entry name

 @returns true only when every character between the fixed prefix and suffix is a digit
 */
function isExceptionLogName(name: string,): boolean {
  if ((!name.startsWith(EXCEPTION_LOG_PREFIX,)) || (!name.endsWith(EXCEPTION_LOG_SUFFIX,)))
    return false;
  return isDigits(name.slice(
    EXCEPTION_LOG_PREFIX.length,
    -EXCEPTION_LOG_SUFFIX.length,
  ),);
}

/**
 One line for a failure, without a line break inside it.

 @param path - path the removal failed on

 @param error - what the removal threw

 @returns one line naming the path and the error
 */
function failureLine({
  path,
  error,
}: {
  readonly path: string;
  readonly error: unknown;
},): string {
  return `${path}: ${String(error,)
    .replaceAll(
      '\n',
      ' ',
    )}`;
}

//endregion Entry names and failure lines

//region Selecting old entries

/**
 Judge each entry of the run tracker folder and return old real folders.

 @param runTracker - absolute path of the run tracker folder

 @param cutoff - time before which an entry is old enough

 @param report - report receiving failure lines

 @returns old run folders, in directory order
 */
async function findOldRunFolders({
  runTracker,
  cutoff,
  report,
}: {
  readonly runTracker: string;
  readonly cutoff: number;
  readonly report: MutableReport;
},): Promise<readonly RunFolderCandidate[]> {
  /**
   Entries of the run tracker folder.
   */
  const names = await readdir(runTracker,);
  /**
   One judgement per candidate name.
   */
  const judged = await Promise.all(names.map(async function judgeName(name) {
    if (!name.startsWith(PANTS_RUN_PREFIX,))
      return [];
    /**
     Absolute path of this candidate.
     */
    const folder = join(
      runTracker,
      name,
    );
    try {
      /**
       Status of this candidate, read without following a link.
       */
      const status = await lstat(folder,);
      if (status.isDirectory() && (status.mtimeMs < cutoff)) {
        return [{
          name,
          path: folder,
        },];
      }
      return [];
    }
    catch (error) {
      if (!isMissingPathError(error,)) {
        report.failures
          .push(failureLine({
            path: `run-tracker/${name}`,
            error,
          },),);
      }
      return [];
    }
  },),);
  return judged.flat();
}

//endregion Selecting old entries

//region Removing old entries

/**
 Remove old exception logs directly in a work directory.

 @param workdir - absolute path of the work directory

 @param cutoff - time before which an entry is old enough

 @param report - report receiving removals and failure lines

 @param dryRun - whether to only name what would go
 */
async function removeOldExceptionLogs({
  workdir,
  cutoff,
  report,
  dryRun,
}: {
  readonly workdir: string;
  readonly cutoff: number;
  readonly report: MutableReport;
  readonly dryRun: boolean;
},): Promise<void> {
  /**
   Entries of the work directory.
   */
  const names = await readdir(workdir,);
  await Promise.all(names.map(async function judgeName(name) {
    if (!isExceptionLogName(name,))
      return;
    /**
     Absolute path of this candidate.
     */
    const file = join(
      workdir,
      name,
    );
    try {
      /**
       Status of this candidate, read without following a link.
       */
      const status = await lstat(file,);
      if ((!status.isFile()) || (status.mtimeMs >= cutoff))
        return;
      if (!dryRun)
        await unlink(file,);
      report.removedExceptionLogs
        .push(name,);
    }
    catch (error) {
      if (!isMissingPathError(error,)) {
        report.failures
          .push(failureLine({
            path: name,
            error,
          },),);
      }
    }
  },),);
}

/**
 Remove old run folders, or name the ones a running process holds open.

 @param runFolders - old run folders to judge

 @param openPaths - paths processes hold open, or {@link NO_PROCFS}

 @param report - report receiving removals, kept names and failure lines

 @param dryRun - whether to only name what would go
 */
async function removeOldRunFolders({
  runFolders,
  openPaths,
  report,
  dryRun,
}: {
  readonly runFolders: readonly RunFolderCandidate[];
  readonly openPaths: ReadonlySet<string> | typeof NO_PROCFS;
  readonly report: MutableReport;
  readonly dryRun: boolean;
},): Promise<void> {
  await Promise.all(runFolders.map(async function removeOne(folder) {
    /**
     Work-directory-relative name used in the report.
     */
    const relative = `run-tracker/${folder.name}`;
    if ((openPaths === NO_PROCFS) || folderIsOpen({
      openPaths,
      folder: folder.path,
    },)) {
      report.keptInUse
        .push(relative,);
      return;
    }
    try {
      if (!dryRun)
        await rm(
          folder.path,
          { recursive: true, },
        );
      report.removedRunFolders
        .push(relative,);
    }
    catch (error) {
      report.failures
        .push(failureLine({
          path: relative,
          error,
        },),);
    }
  },),);
}

//endregion Removing old entries

//region Cleanup

/**
 Removes old Pants run folders and exception logs from one checkout's work directory.

 @param repository - absolute checkout path

 @param now - clock that decides whether an entry is older than one day

 @param procRoot - procfs root used to find folders a running process holds open

 @param dryRun - whether to only name what would go and remove nothing

 @returns what was removed, kept and failed

 @example
 ```ts
 await removeOldPantsLeftovers({ repository: '/r', },);
 ```
 */
export async function removeOldPantsLeftovers({
  repository,
  now = new Date(),
  procRoot = PROC_ROOT,
  dryRun = false,
}: {
  readonly repository: string;
  readonly now?: Date;
  readonly procRoot?: string;
  readonly dryRun?: boolean;
}): Promise<PantsLeftoversReport> {
  /**
   What the cleanup did, filled in as each entry is judged.
   */
  const report: MutableReport = {
    removedRunFolders: [],
    removedExceptionLogs: [],
    keptInUse: [],
    failures: [],
    dryRun,
  };
  /**
   Timestamp before which an entry is old enough to remove.
   */
  const cutoff = now.getTime() - PANTS_LEFTOVER_MAXIMUM_AGE_MS;
  /**
   Path of the checkout's `.pants.d` folder.
   */
  const pantsFolder = join(
    repository,
    '.pants.d',
  );
  /**
   Path of the physical work directory.
   */
  const workdir = join(
    pantsFolder,
    'workdir',
  );
  /**
   Path of Pants's run tracker folder.
   */
  const runTracker = join(
    workdir,
    RUN_TRACKER_FOLDER,
  );
  try {
    if ((!await isRealDirectory(pantsFolder,)) || (!await isRealDirectory(workdir,)))
      return report;
    /**
     Old run folders to judge.
     */
    const runFolders = (await isRealDirectory(runTracker,))
      ? await findOldRunFolders({
        runTracker,
        cutoff,
        report,
      },)
      : [];
    /**
     Paths processes hold open, read only when an old run folder could be removed.
     */
    const openPaths = (runFolders.length === 0) ? new Set<string>() : await openFilePaths(procRoot,);
    await removeOldRunFolders({
      runFolders,
      openPaths,
      report,
      dryRun,
    },);
    await removeOldExceptionLogs({
      workdir,
      cutoff,
      report,
      dryRun,
    },);
  }
  catch (error) {
    report.failures
      .push(failureLine({
        path: PANTS_WORKDIR_PATH,
        error,
      },),);
  }
  return report;
}

//endregion Cleanup
