/**
 The processes whose working folder is a run's own: every process of the account read at the folder it works in, the two lists of
 folders that make a run's work its own, and the entries the step after a run weighs.

 It stands apart from `own-work-of-a-run.ts`, which decides when a process started: this file answers where a process works, and that
 one answers whether the run began it. Two questions, two files, and neither outgrows the lines a file is allowed.

 @module
 */

import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { entriesOrNothingIn, } from './newest-finished-run-of-a-name.ts';
import { PROCESS_ENDED_CODES, } from './process-ended-codes.ts';
import {
  type ReadsOfAProcessFolder,
  READS_OF_A_PROCESS_FOLDER,
} from './reads-of-a-process-folder.ts';
import { isDigitsOnly, } from './text-of-an-option.ts';

/**
 The starts a review's run name carries: this package's own `review-`, and the `kimi-review-` of the scratch runs it replaced.
 */
const REVIEW_STARTS: readonly string[] = [
  'review-',
  'kimi-review-',
];

/**
 The starts an audit's run name carries, which name the audit and not the code it reads.
 */
const AUDIT_STARTS: readonly string[] = [
  'kimi-audit-',
];

/**
 The failures that mean a process is none of this run's business: its folder is gone, is not a folder, or may not be read by this
 account, which a process that ended between two reads answers as well. They are read here, where the folders are.
 */
const SKIPPED_PROCESS_CODES: ReadonlySet<string> = new Set<string>([
  'ENOENT',
  'ESRCH',
  'ENOTDIR',
  'EACCES',
  'EPERM',
]);

/**
 One process that works somewhere, read from the folder of process entries.
 */
export type ProcessAtAFolder = {
  /**
   The process number.
   */
  readonly pid: number;

  /**
   The folder it works in.
   */
  readonly folder: string;

  /**
   The program it runs, as the kernel's own name for it.
   */
  readonly command: string;
};

/**
 Reads the name the run's own folders carry, which is the run's name without the review or audit part it starts with.

 @param runName - the run's name

 @returns the component a folder of the run's own work carries

 @example
 ```ts
 const component = ownComponentOf({ runName: 'kimi-review-a-round-1', },);
 ```
 */
export function ownComponentOf({ runName, }: { readonly runName: string },): string {
  /**
   The start this run name carries, if it carries one.
   */
  const start = [
    ...REVIEW_STARTS,
    ...AUDIT_STARTS,
  ].find(function isTheStart(candidate,) {
    return runName.startsWith(candidate,);
  },);
  return (start === undefined)
    ? runName
    : runName.slice(start.length,);
}

/**
 Says whether a working folder is one of the run's own.

 @param folder - the folder a process works in

 @param ownFolders - the run's worktree and run folder, which are its own however they are named

 @param ownComponent - the component a folder of the run's own work carries

 @returns whether the folder is the run's own work

 @example
 ```ts
 const own = isOwnFolder({ folder: '/repo/.claude/worktrees/pi-a', ownFolders: ['/repo/.claude/worktrees/pi-a'], ownComponent: 'a', },);
 ```
 */
export function isOwnFolder({
  folder,
  ownFolders,
  ownComponent,
}: {
  readonly folder: string;
  readonly ownFolders: readonly string[];
  readonly ownComponent: string;
},): boolean {
  /**
   The folder's own components, so a folder whose name merely holds the run's name is no match.
   */
  const components = folder.split('/',);
  return ownFolders.some(function isTheWholeFolder(own,) {
    return (own !== '') && ((folder === own) || folder.startsWith(`${own}/`,));
  },)
    || ((ownComponent !== '') && components.includes(ownComponent,));
}

/**
 Reads the folder every process of this user works in, and the program each runs.

 The process folder is the seam: a test writes its own entries and never reads this machine's process table.

 The reads are the other seam: a test hands over a read that answers what a process that ended gives, which is the one failure a
 folder of files cannot produce.

 @param processFolder - the folder holding one entry per process, `/proc` here

 @param reads - how one record of a process is read, which a test replaces

 @returns one entry per process whose working folder could be read

 @example
 ```ts
 const processes = await processesAtTheirFolders({ processFolder: '/proc', },);
 ```
 */
export async function processesAtTheirFolders({
  processFolder,
  reads = READS_OF_A_PROCESS_FOLDER,
}: {
  readonly processFolder: string;
  readonly reads?: ReadsOfAProcessFolder;
},): Promise<readonly ProcessAtAFolder[]> {
  /**
   The entries of the process folder, of which a folder that is not there holds none: no process can be read, which is no work
   this run can claim rather than a failure that ends a run.
   */
  const entries = await entriesOrNothingIn(processFolder,);
  /**
   What each process works in, read all at once: one process's answer waits on nothing another's does.
   */
  const read = await Promise.all(entries.map(async function ofEntry(entry: string,): Promise<readonly ProcessAtAFolder[]> {
    if (!isDigitsOnly(entry,)) {
      return [];
    }
    try {
      /**
       The folder the process works in.
       */
      const folder = await reads.link(join(
        processFolder,
        entry,
        'cwd',
      ),);
      /**
       The kernel's name for the program it runs, which a process that ended before this read leaves unknown.
       */
      const command = await commandNameIn({
        processFolder,
        entry,
        reads,
      },);
      return [{
        pid: Number(entry,),
        folder,
        command,
      },];
    }
    catch (error) {
      // Another user's process, one that ended between the listing and the read, or one whose folder this account may not read,
      // works in no folder this run owns. A process list always holds such entries, and the first of them is process 1: on
      // 2026-11-11 remove-finished-worktrees ended at once because reading process 1's folder was refused.
      if (SKIPPED_PROCESS_CODES.has(errorCodeOf(error,),)) {
        return [];
      }
      throw error;
    }
  },));
  return read.flat();
}

/**
 The failures that mean a process is none of this run's business: its folder is gone, is not a folder, or may not be read by this
 account.

 A process that ended mid-scan arrives here as one of those. {@link commandNameIn} reads the `ESRCH` of a `comm` the kernel
 released as a program unknown, so it never reaches this set, while a `cwd` link that ever answered `ESRCH` is left out here
 exactly as the `ENOENT` Linux answers for a task it released, which the scan already counted as gone.
 */
/**
 Reads the kernel's name for the program one process runs.

 @param processFolder - the folder holding one entry per process

 @param entry - the process's entry in that folder

 @param reads - how one record of a process is read, which a test replaces

 @returns the program's name, or `?` when the process ended before this read

 @example
 ```ts
 const command = await commandNameIn({ processFolder: '/proc', entry: '12', reads: READS_OF_A_PROCESS_FOLDER, },);
 ```
 */
async function commandNameIn({
  processFolder,
  entry,
  reads,
}: {
  readonly processFolder: string;
  readonly entry: string;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<string> {
  try {
    return (await reads.text(join(
      processFolder,
      entry,
      'comm',
    ),)).trim();
  }
  catch (error) {
    /**
     The code the operating system gave the read.
     */
    const code = errorCodeOf(error,);
    // A process that ended between the listing and this read is gone, exactly as one whose folder is already gone is: the kernel
    // answers `ESRCH` from a record whose task it released, which is no read that failed.
    if (PROCESS_ENDED_CODES.has(code,) || (code === 'ENOTDIR')) {
      return '?';
    }
    throw error;
  }
}

/**
 Reads what the run's own processes still run.

 @param runName - the run's name

 @param worktree - the worktree the run works in, which is its own however it is named

 @param runFolder - the run's folder

 @param processes - the processes read from the process folder

 @param excludingPid - the process number not to count, which is the launcher's own

 @returns one `pid command` entry per process still working for this run

 @example
 ```ts
 const working = processesStillWorkingFor({ runName: 'a', worktree: '/w/a', runFolder: '/runs/a-1', processes, excludingPid: 12, },);
 ```
 */
export function processesStillWorkingFor({
  runName,
  worktree,
  runFolder,
  processes,
  excludingPid,
}: {
  readonly runName: string;
  readonly worktree: string;
  readonly runFolder: string;
  readonly processes: readonly ProcessAtAFolder[];
  readonly excludingPid: number;
},): readonly string[] {
  /**
   The run's own folders, which are its own however they are named.
   */
  const ownFolders = [
    worktree,
    runFolder,
  ];
  /**
   The component a folder of the run's own work carries.
   */
  const ownComponent = ownComponentOf({ runName, },);
  return processes.filter(function isTheRunsWork(process,) {
    return (process.pid !== excludingPid) && isOwnFolder({
      folder: process.folder,
      ownFolders,
      ownComponent,
    },);
  },)
    .map(function described(process,) {
      return `${String(process.pid,)} ${process.command}`;
    },);
}
