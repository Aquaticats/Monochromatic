/**
 Finds the app process of one session by the control group of its unit.
 
 @module
 */

import { readFile, } from 'node:fs/promises';

import { runCommand, } from './command.ts';
import { cgroupBelongsToUnit, } from './session-launch.ts';

/**
 Looks for the app process in this session's own unit. Other `music-player` processes, such as the user's own player,
 are not looked at beyond their control group and are never signaled.
 
 @param unit - unit name without the suffix
 
 @param logDebug - logger taking the debug message for a process that ended before its cgroup was read
 
 @returns the process id, or the empty string
 
 @example
 ```ts
 await findAppPidInUnit({ unit: 'music-player-e2e-1-wide', logDebug: console.debug, });
 ```
 */
export async function findAppPidInUnit({
  unit,
  logDebug,
}: {
  readonly unit: string;
  readonly logDebug: (message: string,) => void;
}): Promise<string> {
  /**
   Process ids of every process named `music-player`.
   */
  const { stdout, } = await runCommand({
    command: 'pgrep',
    args: [
      '--exact',
      'music-player',
    ],
  },);
  /**
   Cgroup reads for every process named music-player, in pgrep order.
   */
  const readings = await Promise.all(stdout.trim()
    .split('\n',)
    .filter(function isPid(entry,): boolean {
      return entry !== '';
    },)
    .map(async function readCgroup(pid: string,) {
      try {
        return {
          pid,
          cgroup: await readFile(
            `/proc/${pid}/cgroup`,
            'utf8',
          ),
        };
      }
      catch (error: unknown) {
        logDebug(`process ${pid} ended before its cgroup was read: ${String(error,)}`,);
        return undefined;
      }
    },),);
  for (const reading of readings) {
    if ((reading !== undefined) && cgroupBelongsToUnit({
      cgroup: reading.cgroup,
      unit,
    },)) {
      return reading.pid;
    }
  }
  return '';
}
