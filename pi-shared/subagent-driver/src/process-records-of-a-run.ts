/**
 Reading one process's records for the programs that belong to a Pi run: its processor time, its administrator's name, its
 control group, its working folder and the options a run's driver names its folders with.

 @module
 */

import { homedir, } from 'node:os';
import {
  basename,
  join,
} from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';
import { USER_HZ, } from './own-work-of-a-run.ts';
import {
  type ReadsOfAProcessFolder,
  READS_OF_A_PROCESS_FOLDER,
} from './reads-of-a-process-folder.ts';
import { latestRunFolderOf, } from './run-folder-of-a-unit.ts';
import type { RunningPiUnit, } from './running-pi-units.ts';

/**
 The failures that mean a process or one of its records is not this account's to read, or has gone.
 */
const SKIPPED_RECORD_CODES: ReadonlySet<string> = new Set<string>([
  'ENOENT',
  'ESRCH',
  'ENOTDIR',
  'EACCES',
  'EPERM',
]);

/**
 The position of `utime` among the fields after the program's name on a `/proc/<pid>/stat` line.
 */
const UTIME_FIELD = 11;

/**
 The position of `stime` among those fields.
 */
const STIME_FIELD = 12;

/**
 The command-line options a run's driver is started with that name the folders of the run.
 */
const OWN_FOLDER_OPTIONS: readonly string[] = [
  '--working-folder=',
  '--run-folder=',
  '--scratch-folder=',
];

/**
 The shell characters that end a command line's first word.
 */
const WORD_SEPARATORS: ReadonlySet<string> = new Set<string>([
  ' ',
  '\t',
  '\n',
  '\r',
]);

/**
 Reads a `/proc/<pid>/stat` record's processor time.

 @param stat - the record's text

 @returns the user and system processor time in seconds, or zero when the record holds no such count

 @example
 ```ts
 const seconds = cpuSecondsInStat({ stat: '12 (node) S 1 1 1 0 -1 0 0 0 0 0 100 50 0 0 20 0 1 0 10 0 0', });
 ```
 */
export function cpuSecondsInStat({
  stat,
}: {
  readonly stat: string;
},): number {
  /**
   Where the program's name in parentheses ends.
   */
  const close = stat.lastIndexOf(')',);
  if (close === (-1)) {
    return 0;
  }
  /**
   The fields after the program's name.
   */
  const fields = stat.slice(close + 1,)
    .trim()
    .split(' ',)
    .filter(function isAField(field,) {
      return field !== '';
    },);
  /**
   The user time in clock ticks.
   */
  const utime = Number(fields[UTIME_FIELD],);
  /**
   The system time in clock ticks.
   */
  const stime = Number(fields[STIME_FIELD],);
  if ((!Number.isFinite(utime,)) || (!Number.isFinite(stime,))) {
    return 0;
  }
  return (utime + stime) / USER_HZ;
}

/**
 Reads the processor average of a process.

 @param cpuSeconds - the process's processor time in seconds

 @param elapsedSeconds - how long the process has run in seconds

 @returns the processors it used on average, or zero for a process of no age

 @example
 ```ts
 const average = averageProcessorsOf({ cpuSeconds: 30, elapsedSeconds: 60, });
 ```
 */
export function averageProcessorsOf({
  cpuSeconds,
  elapsedSeconds,
}: {
  readonly cpuSeconds: number;
  readonly elapsedSeconds: number;
},): number {
  return (elapsedSeconds > 0) ? (cpuSeconds / elapsedSeconds) : 0;
}

/**
 Reads the program's own name from a command line.

 @param command - the command and its arguments

 @returns the first word's basename, or `?` for an empty command

 @example
 ```ts
 const program = programOfCommand({ command: '/usr/bin/node /work/a.ts', });
 ```
 */
export function programOfCommand({
  command,
}: {
  readonly command: string;
},): string {
  /**
   The command line without its leading whitespace.
   */
  const trimmed = command.trim();
  /**
   Where its first word ends, or `-1` when it has no separator.
   */
  const end = Array.from(trimmed,)
    .findIndex(function isSeparator(character,) {
      return WORD_SEPARATORS.has(character,);
    },);
  /**
   The first word.
   */
  const first = trimmed.slice(
    0,
    (end === (-1)) ? trimmed.length : end,
  );
  return (first === '') ? '?' : basename(first,);
}

/**
 Reads one text record, or empty text when it is not this account's to read or is gone.

 @param path - the record's path

 @param reads - how one record is read

 @returns the record's text, or empty text

 @example
 ```ts
 const text = await textOrEmptyOf({ path: '/proc/12/cmdline', reads: READS_OF_A_PROCESS_FOLDER, });
 ```
 */
export async function textOrEmptyOf({
  path,
  reads,
}: {
  readonly path: string;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<string> {
  try {
    return await reads.text(path,);
  }
  catch (error) {
    if (SKIPPED_RECORD_CODES.has(errorCodeOf(error,),)) {
      return '';
    }
    throw error;
  }
}

/**
 Reads the folder one process works in, or empty text when it is not this account's to read or is gone.

 @param path - the path of the process's `cwd` link

 @param reads - how one record is read

 @returns the folder, or empty text

 @example
 ```ts
 const folder = await cwdOrEmptyOf({ path: '/proc/12/cwd', reads: READS_OF_A_PROCESS_FOLDER, });
 ```
 */
export async function cwdOrEmptyOf({
  path,
  reads,
}: {
  readonly path: string;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<string> {
  try {
    return await reads.link(path,);
  }
  catch (error) {
    if (SKIPPED_RECORD_CODES.has(errorCodeOf(error,),)) {
      return '';
    }
    throw error;
  }
}

/**
 Says whether a process's cgroup record names the run's unit or a cgroup under it.

 @param cgroup - the process's `cgroup` record

 @param unitName - the run's unit name

 @returns whether that unit is one of the path components of a cgroup hierarchy

 @example
 ```ts
 const inside = cgroupNamesUnit({ cgroup: '0::/user.slice/user-1000.slice/pi-a.service', unitName: 'pi-a.service', });
 ```
 */
export function cgroupNamesUnit({
  cgroup,
  unitName,
}: {
  readonly cgroup: string;
  readonly unitName: string;
},): boolean {
  for (const line of cgroup.split('\n',)) {
    /**
     The cgroup path of one hierarchy line.
     */
    const path = line.trim()
      .split(':',)
      .slice(2,)
      .join(':');
    /**
     The cgroup path's components.
     */
    const parts = path.split('/',);
    if ((path !== '') && parts.includes(unitName,)) {
      return true;
    }
  }
  return false;
}

/**
 Reads the folders a run's own processes work in, from its driver's command line and the runs folder.

 @param unit - the run going now

 @param runsFolder - folder the driver writes one run folder per run into

 @param processFolder - the process folder

 @param reads - how one record is read

 @returns the run's own folders

 @example
 ```ts
 const folders = await ownFoldersOfRun({ unit, runsFolder: '/runs', processFolder: '/proc', reads: READS_OF_A_PROCESS_FOLDER, });
 ```
 */
export async function ownFoldersOfRun({
  unit,
  runsFolder,
  processFolder,
  reads,
}: {
  readonly unit: RunningPiUnit;
  readonly runsFolder: string;
  readonly processFolder: string;
  readonly reads: ReadsOfAProcessFolder;
},): Promise<readonly string[]> {
  /**
   The folders found so far.
   */
  const folders = new Set<string>();
  /**
   The driver's command line, whose options name the folders.
   */
  const cmdline = await textOrEmptyOf({
    path: join(
      processFolder,
      String(unit.mainPid,),
      'cmdline',
    ),
    reads,
  },);
  for (const word of cmdline.split('\0',)) {
    for (const option of OWN_FOLDER_OPTIONS) {
      if (word.startsWith(option,)) {
        /**
         The folder the option names.
         */
        const folder = word.slice(option.length,);
        if (folder !== '') {
          folders.add(folder,);
        }
      }
    }
  }
  try {
    /**
     The newest run folder of this run's name.
     */
    const folder = await latestRunFolderOf({
      runsFolder,
      runName: unit.name,
    },);
    if ((typeof folder) === 'string') {
      folders.add(folder,);
    }
  }
  catch (error) {
    if (errorCodeOf(error,) !== 'ENOENT') {
      throw error;
    }
  }
  if (folders.size === 0) {
    /**
     The driver's working folder, when its command line named none.
     */
    const cwd = await cwdOrEmptyOf({
      path: join(
        processFolder,
        String(unit.mainPid,),
        'cwd',
      ),
      reads,
    },);
    if ((cwd !== '')
      && (cwd !== '/')
      && (cwd !== homedir())) {
      folders.add(cwd,);
    }
  }
  return [...folders,];
}

/**
 Says whether a process's ancestors in the table reach one of the run's own processes.

 @param pid - the process whose chain of parents is followed

 @param parentOf - each process's parent number, as the table reports it

 @param owned - the process numbers already known to belong to the run

 @returns whether the chain reaches one of them

 @example
 ```ts
 const belongs = descendsFromOwned({ pid: 20, parentOf: new Map([[20, 10]]), owned: new Set([10]), });
 ```
 */
export function descendsFromOwned({
  pid,
  parentOf,
  owned,
}: {
  readonly pid: number;
  readonly parentOf: ReadonlyMap<number, number>;
  readonly owned: ReadonlySet<number>;
},): boolean {
  /**
   The process numbers already followed, so a cycle in a bad table ends.
   */
  const followed = new Set<number>();
  for (
    let current = pid;
    !followed.has(current,);
  ) {
    followed.add(current,);
    /**
     The parent number the table gives.
     */
    const parent = parentOf.get(current,);
    if (parent === undefined) {
      return false;
    }
    if (owned.has(parent,)) {
      return true;
    }
    current = parent;
  }
  return false;
}
