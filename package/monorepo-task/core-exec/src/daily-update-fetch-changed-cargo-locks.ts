/**
 Fetches the crates of the Cargo locks the daily update committed.
 Resolving a version can leave its archive absent from Cargo's cache (issues #6938 and #6939),
 so the update's offline Rust checks, and any later offline build on this computer, would not find it.
 The fetch depends on the commits alone: not on whether package checks could be prepared, or which were selected.
 The repository fetch task reads locked manifests and downloads only missing archives.

 @module
 */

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
 File name of a Cargo lock.
 */
const CARGO_LOCK = 'Cargo.lock';

/**
 What a failed download means for the owner, and what mends it.
 */
const MAY_BE_MISSING = 'Crates those locks name may be missing from the Cargo cache, so an offline check or build that needs '
  + 'one fails until this command has run through.';

/**
 Names the package folder of a committed path that is a Cargo lock.

 @param path - repository-relative path

 @returns the lock's folder, `.` for a lock at the repository root, or nothing for any other file

 */
function lockFolderOf(path: string,): readonly string[] {
  if (path === CARGO_LOCK)
    return ['.',];
  return path.endsWith(`/${CARGO_LOCK}`,) ? [path.slice(
    0,
    -`/${CARGO_LOCK}`.length,
  ),] : [];
}

/**
 Fetches once for every Cargo lock the update committed.
 An empty argument list would fetch the whole repository, so no changed lock means no command.
 A failed download is told to the owner and stops nothing: checks still try the cache.

 @param reports - committed paths from this update alone

 @param effects - existing bounded command runner and journal

 @param problems - download failures for the update's single notification

 @example
 ```ts
 await fetchChangedCargoLocks({ reports, effects, problems, },);
 ```
 */
export async function fetchChangedCargoLocks({
  reports,
  effects,
  problems,
}: {
  readonly reports: readonly GroupReport[];
  readonly effects: DailyUpdateEffects;
  readonly problems: string[];
},): Promise<void> {
  /**
   Folders of the locks this run committed, each once. Failed or skipped groups commit nothing.
   */
  const directories = new Set(reports.flatMap(function committedPaths(report,) {
    return report.committed;
  },)
    .flatMap(lockFolderOf,),);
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
  effects.log(`fetching the crates of the changed Cargo locks with ${label}`,);
  try {
    /**
     The downloader's result leaves the verdict to the actual offline checks.
     */
    const outcome = await effects.runCommand(task,);
    if ((outcome.exitCode === 0) && (!outcome.timedOut)) {
      effects.log('the crates of the changed Cargo locks are in the Cargo cache',);
      return;
    }
    /**
     A stopped job has its own diagnosis even when the process also returned a status.
     */
    const reason = outcome.timedOut ? 'timed out' : `exited ${outcome.exitCode}`;
    problems.push(`${label} ${reason}. ${MAY_BE_MISSING}\n${outcome.outputTail}`,);
  }
  catch (error) {
    effects.log(`${label} failed: ${String(error,)}`,);
    problems.push(`${label} failed (${String(error,)}). ${MAY_BE_MISSING}`,);
  }
}
