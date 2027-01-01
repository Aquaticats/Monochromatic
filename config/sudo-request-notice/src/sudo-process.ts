/**
 Whether a sudo process still waits for a touch or a password.

 sudo says so nowhere, so this goes by what it does: it starts the command, or ends, as soon as it has its answer.

 @module
 */

import {
  ABSENT,
  found,
  type Found,
} from './found.ts';
import { processFile, } from './process-file.ts';

/**
 Number of the start time among the fields of `/proc/<pid>/stat`, from proc_pid_stat(5).
 */
const START_TIME_FIELD = 22;

/**
 Number of the first field after the name, the state, from the same page.
 */
const STATE_FIELD = 3;

/**
 State of a process that has ended and was not collected yet.
 */
const ENDED = 'Z';

/**
 One sudo process, told apart from a later process that gets the same number.

 @example
 ```ts
 const sudo: SudoProcess = { process: 4321, startTime: '987654', starter: 4322, };
 ```
 */
export type SudoProcess = {
  /**
   Its number.
   */
  readonly process: number;

  /**
   When it started, in the kernel's own unit.
   */
  readonly startTime: string;

  /**
   Its child that started this program, which is no command sudo was asked to run.
   */
  readonly starter: number;
};

/**
 Reads the start time of a process that is running.

 @param procFolder - `/proc`, or a stand-in of a test

 @param process - number of the process

 @returns the start time; absent for a process that has ended
 */
async function startTimeOf({
  procFolder,
  process,
}: {
  readonly procFolder: string;
  readonly process: number;
},): Promise<Found<string>> {
  /**
   One line about the process.
   */
  const stat = await processFile({
    procFolder,
    process,
    file: 'stat',
  },);
  if (!stat.found)
    return ABSENT;
  /**
   The line itself.
   */
  const { value: line, } = stat;
  /**
   Fields after the name, which stands in parentheses and may hold spaces and parentheses of its own.
   */
  const fields = line
    .slice(line.lastIndexOf(')',) + 1,)
    .trim()
    .split(' ',);
  /**
   State of the process.
   */
  const [state,] = fields;
  /**
   When it started.
   */
  const startTime = fields[START_TIME_FIELD - STATE_FIELD];
  return ((state === ENDED) || (startTime === undefined)) ? ABSENT : found(startTime,);
}

/**
 Recognizes a running sudo process.

 @param procFolder - `/proc`, or a stand-in of a test

 @param process - number of the sudo process

 @param starter - its child that started this program

 @returns the process; absent when it has ended

 @example
 ```ts
 const sudo = await sudoProcess({ procFolder: '/proc', process: 4321, starter: 4322, },);
 ```
 */
export async function sudoProcess({
  procFolder,
  process,
  starter,
}: {
  readonly procFolder: string;
  readonly process: number;
  readonly starter: number;
},): Promise<Found<SudoProcess>> {
  /**
   When it started.
   */
  const startTime = await startTimeOf({
    procFolder,
    process,
  },);
  return startTime.found
    ? found({
      process,
      startTime: startTime.value,
      starter,
    },)
    : ABSENT;
}

/**
 Says whether sudo still waits for its answer.

 @param procFolder - `/proc`, or a stand-in of a test

 @param sudo - the process

 @returns whether it is still there and has started nothing

 @example
 ```ts
 while (await sudoWaits({ procFolder: '/proc', sudo, },)) await wait(100,);
 ```
 */
export async function sudoWaits({
  procFolder,
  sudo,
}: {
  readonly procFolder: string;
  readonly sudo: SudoProcess;
},): Promise<boolean> {
  /**
   Start time of whatever has the number now, and the numbers of its children.
   */
  const [
    startTime,
    children,
  ] = await Promise.all([
    startTimeOf({
      procFolder,
      process: sudo.process,
    },),
    processFile({
      procFolder,
      process: sudo.process,
      file: `task/${String(sudo.process,)}/children`,
    },),
  ],);
  if ((!startTime.found) || (startTime.value !== sudo.startTime)
    || (!children.found))
    return false;
  /**
   Numbers of the children, each followed by a space.
   */
  const { value: numbers, } = children;
  return numbers
    .split(' ',)
    .every(function isNoCommand(child,): boolean {
      return (child.trim() === '') || (Number(child,) === sudo.starter);
    },);
}
