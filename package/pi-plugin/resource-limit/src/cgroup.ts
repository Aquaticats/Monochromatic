/**
 Verify Linux v2 control-group paths and the values accepted by the kernel.
 A successful call to the service manager alone is insufficient.
 */

import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';

import {
  type Profile,
  PROFILES,
} from './profiles.ts';

//region Kernel files

/**
 Failure to establish a requested resource control before a command starts.
 */
export class ResourceSetupError extends Error {
  /**
   Name visible when the launcher reports why it used direct execution.
   */
  override readonly name = 'ResourceSetupError';
}

/**
 Linux exposes the unified controller tree here on the supported host.
 */
const CGROUP_ROOT = '/sys/fs/cgroup';

/**
 Read the unified hierarchy entry even on a hybrid host.

 @param rows - lines of the process's cgroup membership file

 @returns absolute path relative to the unified hierarchy root

 @throws ResourceSetupError when no usable v2 entry is present
 */
export function unifiedPath(rows: string,): string {
  for (const row of rows.split('\n',)) {
    if (!row.startsWith('0::/',)) continue;
    /**
     Only the unified hierarchy has this prefix.
     */
    const path = row.slice('0::'.length,);
    /**
     A relative traversal is possible when another namespace owns the group.
     */
    const parts = path.split('/',);
    if (parts.includes('..',) || parts.includes('.',))
      throw new ResourceSetupError('The process is outside the visible cgroup hierarchy.',);
    return path;
  }
  throw new ResourceSetupError('The process has no unified cgroup v2 entry in /proc/self/cgroup.',);
}

/**
 Current membership as the caller sees it.

 @returns cgroup containing this process
 */
export function ownGroup(): string {
  return unifiedPath(readFileSync('/proc/self/cgroup', 'utf8',),);
}

/**
 Read one resource control from a path supplied by the user manager.

 @param group - exact membership to verify

 @param file - kernel resource setting

 @returns one trimmed cgroup control value
 */
function control({ group, file, }: { readonly group: string; readonly file: string; },): string {
  return readFileSync(join(CGROUP_ROOT, group, file,), 'utf8',).trim();
}

/**
 A slice with no direct members can still have a live descendant.

 @param group - session slice with its descendants

 @returns whether the kernel confirms that every process has gone
 */
export function emptyGroup(group: string,): boolean {
  return control({ group, file: 'cgroup.events', },).split('\n',).includes('populated 0',);
}

//endregion Kernel files

//region Effective budget

/**
 Binary size unit used by systemd for a G suffix.
 */
const GIBIBYTE = 1024 ** 3;

/**
 CPUQuota is a percentage of one processor.
 */
const ONE_CPU_PERCENT = 100;

/**
 Compare each installed limit with the selected profile, including the actual CPU period.

 @param group - live cgroup from the service manager

 @param profile - approved limits to compare against

 @throws ResourceSetupError if a control is ineffective or unreadable
 */
export function verifyBudget({
  group,
  profile,
}: {
  readonly group: string;
  readonly profile: Profile;
},): void {
  /**
   Profile fixed by the session launcher.
   */
  const budget = PROFILES[profile];
  for (const [file, expected,] of [
    ['memory.high', String(budget.highGiB * GIBIBYTE,),],
    ['memory.max', String(budget.maxGiB * GIBIBYTE,),],
    ['memory.swap.max', '0',],
    ['pids.max', String(budget.tasks,),],
  ] as const) {
    /**
     Actual kernel value, including a possible unlimited setting.
     */
    const observed = control({ group, file, },);
    if (observed !== expected)
      throw new ResourceSetupError(`${group}/${file} reads ${observed}, expected ${expected}.`,);
  }
  /**
   The quota is meaningful only as a fraction of the scheduler period.
   */
  const cpu = control({ group, file: 'cpu.max', },);
  /**
   Scheduler quota and period in microseconds.
   */
  const [quota, period,] = cpu.split(' ',);
  if (!(Number(period,) > 0) || ((Number(quota,) * ONE_CPU_PERCENT) !== (Number(period,) * budget.cpuPercent)))
    throw new ResourceSetupError(`${group}/cpu.max reads ${cpu}, expected ${budget.cpuPercent}%.`,);
}

//endregion Effective budget
