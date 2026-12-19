/**
 Prepares the daily update's offline Rust checks after its commits.
 Resolving a version can leave its archive absent from Cargo's cache (issues #6938 and #6939).
 The repository fetch task reads locked manifests and downloads only missing archives.

 @module
 */

import type { PackageCheck, } from './daily-update-package-check-types.ts';
import {
  INSTALL_TIMEOUT_MS,
  launcherExec,
} from './daily-update-plan-shapes.ts';
import type {
  DailyUpdateEffects,
  GroupReport,
} from './daily-update-run-types.ts';

/**
 Repository-relative path of the direct Node entry that fetches missing Rust archives.
 */
export const FETCH_RUST_DEPENDENCIES_PROGRAM = 'package/monorepo-task/core-exec/src/fetch-rust-dependencies-that-are-missing.ts';

/**
 Fetches once for the Rust checks whose lock the update committed.
 An empty argument list would fetch the whole repository.
 The check phase records a failed download and still tries the checks from the cache.

 @param checks - packages discovered for both passes, with kinds determined by their actual commands

 @param reports - committed paths from this update alone

 @param effects - existing bounded command runner and journal

 @param problems - download failures for the update's single notification

 @example
 ```ts
 await fetchChangedCargoLocks({ checks, reports, effects, problems, },);
 ```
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
  /**
   Only the files this run actually committed. Failed or skipped groups commit nothing.
   */
  const committed = new Set(reports.flatMap(function pathsOf(report,) {
    return report.committed;
  },),);
  /**
   Packages with changed locks, once even when they have more than one check.
   */
  const directories = new Set<string>();
  for (const check of checks) {
    if ((check.kind === 'rust') && committed.has(`${check.package}/Cargo.lock`,))
      directories.add(check.package,);
  }
  if (directories.size === 0)
    return;
  /**
   The install bound covers the same cold registry downloads as the update's other installs, and the direct Node entry
   takes the package directories as its own arguments so one fetch covers only the changed locks.
   */
  const task = launcherExec({
    words: [
      'node',
      FETCH_RUST_DEPENDENCIES_PROGRAM,
      ...[...directories,].toSorted(),
    ],
    timeoutMs: INSTALL_TIMEOUT_MS,
  },);
  /**
   Name the command and all affected packages in both the journal and any notification.
   */
  const {label,} = task;
  effects.log(`preparing offline Rust checks with ${label}`,);
  try {
    /**
     The downloader's result leaves the verdict to the actual offline checks.
     */
    const outcome = await effects.runCommand(task,);
    if ((outcome.exitCode === 0) && (!outcome.timedOut)) {
      effects.log('the changed Cargo locks are available for the offline checks',);
      return;
    }
    /**
     A stopped job has its own diagnosis even when the process also returned a status.
     */
    const reason = outcome.timedOut ? 'timed out' : `exited ${outcome.exitCode}`;
    problems.push(`${label} ${reason}. Trying the offline checks with the available crates.\n${outcome.outputTail}`,);
  }
  catch (error) {
    problems.push(`${label} failed (${String(error,)}). Trying the offline checks with the available crates.`,);
  }
}
