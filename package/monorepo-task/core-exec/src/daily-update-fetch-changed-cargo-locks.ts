/**
 Prepares the daily update's offline Rust checks after its commits.
 Resolving a version can leave its archive absent from Cargo's cache (issues #6938 and #6939).
 The repository fetch task reads locked manifests and downloads only missing archives.

 @module
 */

import type { PackageCheck, } from './daily-update-package-check-types.ts';
import {
  INSTALL_TIMEOUT_MS,
  miseTask,
} from './daily-update-plan-shapes.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

/**
 Fetches once for the Rust checks whose lock the update committed.
 An empty argument list would fetch the whole repository.
 The check phase records a failed download and still tries the checks from the cache.

 @param checks - packages discovered for both passes, with kinds determined by their actual commands

 @param reports - committed paths from this update alone

 @param effects - existing bounded command runner and journal

 @param problems - download failures for the update's single notification
 */
export async function fetchChangedCargoLocks({
  checks,
  reports,
  effects,
  problems,
}: {
  readonly checks: readonly PackageCheck[];
  readonly reports: readonly GroupReport[];
  readonly effects: DailyUpdateEffects;
  readonly problems: string[];
},): Promise<void> {
  const committed = new Set(reports.flatMap(report => report.committed,),);
  const directories = new Set<string>();
  for (const check of checks) {
    if ((check.kind === 'rust') && committed.has(`${check.package}/Cargo.lock`,))
      directories.add(check.package,);
  }
  if (directories.size === 0)
    return;
  // The install bound covers the same cold registry downloads as the update's other installs.
  const task = miseTask({
    task: 'fetch:rust-dependencies',
    timeoutMs: INSTALL_TIMEOUT_MS,
  },);
  const argv = [
    ...task.argv,
    '--',
    ...[...directories,].toSorted(),
  ];
  const label = argv.join(' ',);
  effects.log(`preparing offline Rust checks with ${label}`,);
  try {
    const outcome = await effects.runCommand({
      ...task,
      argv,
      label,
    },);
    if ((outcome.exitCode === 0) && !outcome.timedOut) {
      effects.log('the changed Cargo locks are available for the offline checks',);
      return;
    }
    const reason = outcome.timedOut ? 'timed out' : `exited ${outcome.exitCode}`;
    problems.push(`${label} ${reason}. Trying the offline checks with the available crates.\n${outcome.outputTail}`,);
  }
  catch (error) {
    problems.push(`${label} failed (${String(error,)}). Trying the offline checks with the available crates.`,);
  }
}
