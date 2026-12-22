/**
 Showing an outside-the-terminal caption line inside the recorded terminal.

 The recorder runs outside asciinema's inner shell terminal. Writing the
 caption to that terminal's slave device makes asciinema record it as output
 without sending it as input to the foreground program.
 */

import {
  constants,
} from 'node:fs';
import {
  open,
  readFile,
  readdir,
  readlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { RecordingEnvironmentError, } from './errors.ts';

/**
 One process's parent and terminal device number from `/proc/<pid>/stat`.
 */
export type ProcessParent = {
  readonly pid: number;
  readonly parentPid: number;
  readonly terminalNumber: number;
};

/**
 Field positions after the parenthesized command name in `/proc/<pid>/stat`.

 The fields start with state, parent process id, process group, session and
 controlling terminal number.
 */
const PROC_STAT_PPID_FIELD = 1;

/**
 Terminal device number field position in `/proc/<pid>/stat`.
 */
const PROC_STAT_TTY_FIELD = 4;

/**
 Sentinel returned when one process stat line failed to parse.
 */
const UNPARSEABLE_PROCESS: unique symbol = Symbol('process stat line failed to parse',);

/**
 Whether an error says a process entry or file vanished.

 @param error - caught error value

 @returns whether its code is ENOENT
 */
function isMissingEntry(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Whether text is one non-empty decimal process id.

 @param text - candidate `/proc` entry name

 @returns whether every character is a decimal digit
 */
function isDecimalDigits(text: string,): boolean {
  if (text.length === 0)
    return false;
  for (const character of text) {
    if ((character < '0') || (character > '9'))
      return false;
  }
  return true;
}

/**
 Parses one `/proc/<pid>/stat` line into its parent and terminal numbers.

 @param pid - numeric process id

 @param stat - raw stat line text

 @returns parsed row, or {@link UNPARSEABLE_PROCESS}
 */
function parseProcessStat({
  pid,
  stat,
}: {
  readonly pid: number;
  readonly stat: string;
}): ProcessParent | typeof UNPARSEABLE_PROCESS {
  /**
   Index after the parenthesized command name, which may contain spaces or parentheses.
   */
  const afterCommand = stat.lastIndexOf(')',);
  if (afterCommand === (-1))
    return UNPARSEABLE_PROCESS;
  /**
   Fields after the command name, starting with process state.
   */
  const fields = stat.slice(afterCommand + 2,)
    .trim()
    .split(' ',);
  /**
   Parent process id field.
   */
  const parentPid = Number(fields[PROC_STAT_PPID_FIELD],);
  /**
   Controlling terminal device number field.
   */
  const terminalNumber = Number(fields[PROC_STAT_TTY_FIELD],);
  if (Number.isNaN(parentPid,) || Number.isNaN(terminalNumber,))
    return UNPARSEABLE_PROCESS;
  return {
    pid,
    parentPid,
    terminalNumber,
  };
}

/**
 Reads one process stat line, returning empty text when the process vanished.

 @param pidText - numeric `/proc` entry name

 @returns stat line text, or empty text when the process vanished
 */
async function readProcessStat(pidText: string,): Promise<string> {
  try {
    return await readFile(
      join(
        '/proc',
        pidText,
        'stat',
      ),
      'utf8',
    );
  }
  catch (error) {
    if (isMissingEntry(error,))
      return '';
    throw error;
  }
}

/**
 Reads parent and terminal numbers of all numeric `/proc` processes.

 @returns process table rows

 @example
 ```ts
 const rows = await processTable();
 ```
 */
async function processTable(): Promise<readonly ProcessParent[]> {
  /**
   Entries in the container's `/proc` folder.
   */
  const entries = await readdir('/proc',);
  /**
   Parsed process rows.
   */
  const rows: ProcessParent[] = [];
  for (const entry of entries) {
    if (!isDecimalDigits(entry,))
      continue;
    /**
     Stat line text of this process.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- reads each process entry in discovery order.
    const stat = await readProcessStat(entry,);
    if (stat.length === 0)
      continue;
    /**
     Parsed process row.
     */
    const row = parseProcessStat({
      pid: Number(entry,),
      stat,
    },);
    if (row !== UNPARSEABLE_PROCESS)
      rows.push(row,);
  }
  return rows;
}

/**
 Finds the recorded inner shell's terminal slave device by walking descendants
 of the outer asciinema process.

 @param rootPid - process id of the outer pseudo-terminal command

 @returns `/dev/pts/<n>` path of the recorded shell terminal

 @throws RecordingEnvironmentError when no descendant terminal is found
 */
async function recordedTerminalDevice(rootPid: number,): Promise<string> {
  /**
   Process table used to follow parent links.
   */
  const rows = await processTable();
  /**
   Child process ids grouped by parent process id.
   */
  const children = new Map<number, number[]>();
  for (const row of rows) {
    /**
     Existing child list of this parent.
     */
    const list = children.get(row.parentPid,);
    if (list === undefined)
      children.set(
        row.parentPid,
        [row.pid,],
      );
    else list.push(row.pid,);
  }
  /**
   Process ids still to inspect, starting from the outer command's children.
   */
  const queue = [...(children.get(rootPid,) ?? []),];
  while (queue.length > 0) {
    /**
     Process id being inspected.
     */
    const pid = queue.shift();
    if (pid === undefined)
      continue;
    /**
     Process ids of this process's children, queued before moving on.
     */
    const childPids = children.get(pid,) ?? [];
    queue.push(...childPids,);
    try {
      /**
       Path of this process's standard input device.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- walks the process tree one descendant at a time.
      const device = await readlink(
        join(
          '/proc',
          String(pid,),
          'fd',
          '0',
        ),
      );
      if (device.startsWith('/dev/pts/',))
        return device;
    }
    catch (error) {
      if (!isMissingEntry(error,))
        throw error;
    }
  }
  throw new RecordingEnvironmentError(
    `cannot find the recorded terminal device below process ${String(rootPid,)}`,
  );
}

/**
 Writes a caption line to the recorded inner terminal so asciinema records it
 as terminal output.

 @param rootPid - process id of the outer pseudo-terminal command

 @param line - caption line text without newline framing

 @throws RecordingEnvironmentError when the terminal device cannot be found or written

 @example
 ```ts
 await writeCaptionToRecordedTerminal({ rootPid, line: '[outside the terminal] edit src/server.js' });
 ```
 */
export async function writeCaptionToRecordedTerminal({
  rootPid,
  line,
}: {
  readonly rootPid?: number;
  readonly line: string;
},): Promise<void> {
  if (rootPid === undefined) {
    throw new RecordingEnvironmentError(
      'cannot show the outside-change caption: the pseudo-terminal has no process id',
    );
  }
  /**
   Path of the recorded inner shell terminal.
   */
  const device = await recordedTerminalDevice(rootPid,);
  /**
   Terminal output framed with carriage returns so it starts on a new line.
   */
  const framed = `\r\n${line}\r\n`;
  try {
    /**
     Writable handle on the terminal slave device.
     */
    await using handle = await open(
      device,
      constants.O_WRONLY,
    );
    await handle.write(framed,);
  }
  catch (error) {
    throw new RecordingEnvironmentError(
      `cannot write outside-change caption to ${device}: ${caughtValueText(error,)}`,
    );
  }
}
