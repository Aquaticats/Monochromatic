/**
 The reads and signals one run's watch needs: the process folder its Pi and commands are read from, the detached shells Pi's bash
 tool started, the unit of the run's own cgroup, and the kill that ends one command and what it started.

 Kept in a file of its own so the idle-command watch reads only the calls and the endings it decides.

 @module
 */

import { errorCodeOf, } from './error-code-of.ts';
import { unitNameIn, } from './own-work-of-a-run.ts';
import { PROCESS_ENDED_CODES, } from './process-ended-codes.ts';
import {
  childPidsOf,
  NO_PROCESS_IN_THAT_FOLDER,
  processOf,
  type ProcessOfACommand,
} from './processes-of-a-command.ts';
import type { ReadsOfAProcessFolder, } from './reads-of-a-process-folder.ts';
import { cgroupOf, } from './work-the-run-left-running.ts';

//region Constants

/**
 The control group's record when the process folder is not there.
 */
const MISSING_PROCESS_FOLDER_CODE = 'ENOENT';

/**
 The signal that ends a process its shell started and cannot answer.
 */
const KILL_SIGNAL = 'SIGKILL';

//endregion Constants

//region Types

/**
 What ending one command names: its root and every process in its tree.
 */
export type KillOfACommand = {
  /**
   The process number of the command's shell, or of the program it became.
   */
  readonly rootPid: number;

  /**
   Every process number of the command's tree, read just before the kill.
   */
  readonly pids: readonly number[];
};

//endregion Types

//region The process folder and the killer

/**
 Reads the folder this machine keeps its processes in, which the driver's own environment may override for a test.

 @param environment - the driver's own environment

 @returns the process folder

 @example
 ```ts
 const folder = processFolderOfTheMachine({ environment: process.env, });
 ```
 */
export function processFolderOfTheMachine({
  environment,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): string {
  /**
   What the environment named.
   */
  const named = environment.PI_RUNS_PROCESS_FOLDER;
  return ((named === undefined) || (named === '')) ? '/proc' : named;
}

/**
 Sends one signal to a process or process group, ignoring one that already ended.

 @param pid - process number, or the negative of a process group's

 @throws the error the operating system gave, other than that the process is not there
 */
function signalQuietly(pid: number,): void {
  try {
    process.kill(
      pid,
      KILL_SIGNAL,
    );
  }
  catch (error) {
    if (errorCodeOf(error,) !== 'ESRCH') {
      throw error;
    }
  }
}

/**
 Kills one command and what it started: its process group first, which is the shell's own, and then every process of the tree read
 just before, so a process that left the group is ended too.

 @param rootPid - the command's root process number, which is its process group's number too

 @param pids - every process number of the command's tree

 @example
 ```ts
 killProcessTreeOfACommand({ rootPid: 486667, pids: [486667, 486668], });
 ```
 */
export function killProcessTreeOfACommand({
  rootPid,
  pids,
}: KillOfACommand,): void {
  signalQuietly(-rootPid,);
  for (const pid of new Set([
    rootPid,
    ...pids,
  ],)) {
    signalQuietly(pid,);
  }
}

//endregion The process folder and the killer

//region Reading Pi's shells and the run's unit

/**
 Reads a process from the process folder, or answers the symbol for a process that ended or a folder that is gone.

 @param processFolder - folder holding one entry per process

 @param pid - process number to read

 @param reads - how one record reads, which a test replaces

 @returns the process, or {@link NO_PROCESS_IN_THAT_FOLDER}

 @throws the error the operating system gave, other than a process that ended or the folder not being there
 */
async function processIfThere({
  processFolder,
  pid,
  reads,
}: {
  readonly processFolder: string;
  readonly pid: number;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<ProcessOfACommand | typeof NO_PROCESS_IN_THAT_FOLDER> {
  try {
    return await processOf({
      processFolder,
      pid,
      reads,
    },);
  }
  catch (error) {
    /**
     The code the operating system gave.
     */
    const code = errorCodeOf(error,);
    if (PROCESS_ENDED_CODES.has(code,) || (code === MISSING_PROCESS_FOLDER_CODE)) {
      return NO_PROCESS_IN_THAT_FOLDER;
    }
    throw error;
  }
}

/**
 Reads the unit of the run's own control group, so a command that moved into a unit of its own is told from one that stayed in the
 run's.

 @param processFolder - folder holding one entry per process

 @param piPid - the run's Pi, in the run's own unit

 @param reads - how one record reads, which a test replaces

 @returns the run's own unit name, or empty text when it could not be read

 @example
 ```ts
 const unit = await unitOfTheRun({ processFolder: '/proc', piPid: 486601, reads: READS_OF_A_PROCESS_FOLDER });
 ```
 */
export async function unitOfTheRun({
  processFolder,
  piPid,
  reads,
}: {
  readonly processFolder: string;
  readonly piPid: number;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<string> {
  /**
   The control group record of Pi.
   */
  const cgroup = await cgroupOf({
    processFolder,
    entry: String(piPid,),
    reads,
  },);
  return unitNameIn({ cgroup, },);
}

/**
 Reads Pi's detached children, which are the shells its bash tool started.

 @param processFolder - folder holding one entry per process

 @param piPid - the run's Pi

 @param reads - how one record reads, which a test replaces

 @returns the detached children of Pi that are still there

 @example
 ```ts
 const roots = await detachedRootsOfPi({ processFolder: '/proc', piPid: 486601, reads: READS_OF_A_PROCESS_FOLDER });
 ```
 */
export async function detachedRootsOfPi({
  processFolder,
  piPid,
  reads,
}: {
  readonly processFolder: string;
  readonly piPid: number;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<readonly ProcessOfACommand[]> {
  /**
   The process numbers of Pi's direct children.
   */
  const children = await childPidsOf({
    processFolder,
    pid: piPid,
    reads,
  },);
  /**
   Each child that is still there, read together.
   */
  const processes = await Promise.all(children.map(function readChild(pid,) {
    return processIfThere({
      processFolder,
      pid,
      reads,
    },);
  },));
  return processes.filter(function isADetachedRoot(process,): process is ProcessOfACommand {
    return ((typeof process) !== 'symbol') && (process.pgroup === process.pid);
  },);
}

//endregion Reading Pi's shells and the run's unit
