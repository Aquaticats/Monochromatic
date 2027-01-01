/**
 The programs one Pi run has, and the processors each used on average: the processes in the run's own unit, the processes
 descended from it, a scope started from it traced through the process tree, and a process whose working folder is one of the
 run's own folders as the fallback.

 The process folder and its reads are seams: a test writes a process tree of its own and never reads this machine's process table.

 @module
 */

import { join, } from 'node:path';
import { isInside, } from './folders-and-paths-of-a-run-worktree.ts';
import { unitNameIn, } from './own-work-of-a-run.ts';
import {
  READS_OF_A_PROCESS_FOLDER,
  type ReadsOfAProcessFolder,
} from './reads-of-a-process-folder.ts';
import {
  averageProcessorsOf,
  cgroupNamesUnit,
  cpuSecondsInStat,
  cwdOrEmptyOf,
  descendsFromOwned,
  ownFoldersOfRun,
  programOfCommand,
  textOrEmptyOf,
} from './process-records-of-a-run.ts';
import {
  type ProcessUnderARun,
  processesUnder,
} from './processes-under-a-pi-run.ts';
import type { RunningPiUnit, } from './running-pi-units.ts';
import { cgroupOf, } from './work-the-run-left-running.ts';

/**
 One program under a Pi run, with how much processor it used on average.
 */
export type ProgramUnderARun = ProcessUnderARun & {
  /**
   The program's own name, which is the first word of the command line.
   */
  readonly program: string;

  /**
   How much processor time it has used, in seconds.
   */
  readonly cpuSeconds: number;

  /**
   The processors it used on average over its life.
   */
  readonly averageProcessors: number;
};

/**
 Reads every program under one Pi run, with the processors each used on average.

 @param unit - the run going now

 @param table - the process table

 @param runsFolder - folder the driver writes one run folder per run into

 @param processFolder - the folder holding the machine's process records, `/proc` here

 @param reads - how one process record is read, which a test replaces

 @param ownFolders - the run's own folders, which a test hands over instead of reading them

 @returns one program per owned process, in table order

 @example
 ```ts
 const programs = await programsUnderARun({ unit, table, runsFolder: '/runs', processFolder: '/proc', });
 ```
 */
export async function programsUnderARun({
  unit,
  table,
  runsFolder,
  processFolder = '/proc',
  reads = READS_OF_A_PROCESS_FOLDER,
  ownFolders,
}: {
  readonly unit: RunningPiUnit;
  readonly table: readonly ProcessUnderARun[];
  readonly runsFolder: string;
  readonly processFolder?: string;
  readonly reads?: ReadsOfAProcessFolder;
  readonly ownFolders?: readonly string[];
},): Promise<readonly ProgramUnderARun[]> {
  /**
   The process numbers already known to belong to the run: the driver and every process descended from it.
   */
  const owned = new Set<number>([unit.mainPid,]);
  for (const process of processesUnder({
    table,
    rootPid: unit.mainPid,
  },)) {
    owned.add(process.pid,);
  }
  /**
   Each process's parent number, as the table reports it.
   */
  const parentOf = new Map(table.map(function parentEntry(process,) {
    return [
      process.pid,
      process.parentPid,
    ] as const;
  },));
  /**
   Every process's control group record.
   */
  const cgroupEntries = await Promise.all(table.map(async function cgroupOfProcess(process,) {
    return [
      process.pid,
      await cgroupOf({
        processFolder,
        entry: String(process.pid,),
        reads,
      },),
    ] as const;
  },));
  /**
   The control group records by process number.
   */
  const cgroups = new Map(cgroupEntries,);
  for (const process of table) {
    /**
     The process's control group record.
     */
    const cgroup = cgroups.get(process.pid,) ?? '';
    if (cgroupNamesUnit({
      cgroup,
      unitName: unit.unitName,
    },)) {
      owned.add(process.pid,);
    }
  }
  for (const process of table) {
    if (owned.has(process.pid,)) {
      continue;
    }
    /**
     The unit or scope of its control group.
     */
    const cgroupUnit = unitNameIn({ cgroup: cgroups.get(process.pid,) ?? '', },);
    if ((!cgroupUnit.endsWith('.scope',))
      || (!descendsFromOwned({
        pid: process.pid,
        parentOf,
        owned,
      },))) {
      continue;
    }
    owned.add(process.pid,);
  }
  /**
   The folders of the run, which the working-folder fallback matches.
   */
  const ownFolderList = (ownFolders === undefined)
    ? await ownFoldersOfRun({
      unit,
      runsFolder,
      processFolder,
      reads,
    },)
    : [...ownFolders,];
  if (ownFolderList.length > 0) {
    /**
     The working folder of each process not already owned.
     */
    const candidateFolders = await Promise.all(table
      .filter(function notOwned(process,) {
        return !owned.has(process.pid,);
      },)
      .map(async function cwdOf(process,) {
        return {
          pid: process.pid,
          cwd: await cwdOrEmptyOf({
            path: join(
              processFolder,
              String(process.pid,),
              'cwd',
            ),
            reads,
          },),
        };
      },));
    for (const candidate of candidateFolders) {
      if ((candidate.cwd !== '') && ownFolderList.some(function isOwn(folder,) {
        return isInside({
          entry: candidate.cwd,
          folder,
        },);
      },)) {
        owned.add(candidate.pid,);
      }
    }
  }
  /**
   Each owned process, with its processor time read.
   */
  const programs = await Promise.all(table
    .filter(function isOwned(process,) {
      return owned.has(process.pid,);
    },)
    .map(async function programOf(process,) {
      /**
       The process's `/proc/<pid>/stat` record.
       */
      const stat = await textOrEmptyOf({
        path: join(
          processFolder,
          String(process.pid,),
          'stat',
        ),
        reads,
      },);
      /**
       The processor time the record holds, in seconds.
       */
      const cpuSeconds = (stat === '') ? 0 : cpuSecondsInStat({ stat, },);
      return {
        ...process,
        program: programOfCommand({ command: process.command, },),
        cpuSeconds,
        averageProcessors: averageProcessorsOf({
          cpuSeconds,
          elapsedSeconds: process.elapsedSeconds,
        },),
      };
    },));
  return programs;
}
