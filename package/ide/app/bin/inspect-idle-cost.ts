#!/usr/bin/env node
// Measure what the idle IDE costs with expanded folders: CPU time, read system calls, directory listings,
// and log output over a fixed interval, for the shipped safety sweep and for a comparison interval.
// Both builds come from one disposable package copy; only the `SAFETY_SWEEP` constant differs.
// The IDE runs in the repository's nested compositor, so a host Wayland session is required.
import { spawn } from 'node:child_process';
import { spawnProcess } from './async-child-process.ts';
import { once } from 'node:events';
import {
  copyFile,
  cp,
  mkdir,
  mkdtemp,
  open,
  readFile,
  readdir,
  readlink,
  realpath,
  rm,
  stat,
  statfs,
  writeFile
} from 'node:fs/promises';
import { pathExists } from './async-file-system.ts';
import { createConnection } from 'node:net';
import { homedir } from 'node:os';
import {
  join,
  relative,
  resolve,
  sep
} from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import {
  compositor,
  demandCurrentCompositor,
  endSession,
  sweepSessionLeftovers
} from './nested-compositor.ts';
import { bringWhatTheBuildEmbeds } from './bring-what-the-build-embeds.ts';
import { containerBounds } from './container-bounds.ts';
import { withoutColourSequences } from './language-log-records.ts';
import { safetySweepDeclaration } from './refresh-policy-sweep.ts';
import { inotifyWatchCount } from './inotify-fdinfo.ts';
import { pressureShares } from './pressure-shares.ts';
import { listedDirectoryPath } from './directory-snapshot-path.ts';
import { median } from './median.ts';
import {
  isPrintedDecimal,
  isPrintedWholeNumber,
  reportedColumns
} from './strace-summary.ts';
import {
  folderCounts,
  variants,
  artifact
} from './inspect-idle-cost.setup.ts';
import * as idleCostFixturesAndProbes from './inspect-idle-cost.fixtures-and-probes.ts';
import * as idleCostSessionAndWait from './inspect-idle-cost.session-and-wait.ts';
import * as idleCostSamplesResults from './inspect-idle-cost.samples-results.ts';
import { results } from './inspect-idle-cost.sample-records.ts';




/**
 Lowest, middle, and highest accepted run per build and folder count; the spread between runs of one
 build is the noise that a difference between builds has to exceed.
 
@param values - The values argument.
 
 @returns The spread result.

 @internal
 */
export function spread(values: readonly number[]): string {
  /**
   The sorted value.
   */
  const sorted = [...values].toSorted(function sortLeft(
    left,
    right
  ) { return left - right; });
  return sorted.length === 0 ? 'none' : [
    sorted[0],
    sorted[Math.floor(sorted.length / 2)],
    sorted.at(-1)
  ].join('/');
}
/**
 Settings with no accepted sample, named in the failure that ends a run which measured nothing.
 */
const unmeasured: string[] = [];
for (const count of folderCounts) {
  for (const variant of variants) {
    /**
     The all value.
     */
    const all = results.filter(function filterRow(row) {
      return (row.folders === count) && (row.sweep_s === variant.sweep)
        && (row.run !== 'strace');
    });
    /**
     The kept value.
     */
    const kept = all.filter(function filterRow(row) {
      return ((row.rejected === undefined) || (row.rejected === '')); 
    });
    if (kept.length === 0) unmeasured.push(`folders=${  count} sweep=${  variant.sweep}s`);
    console.log([
      'SUMMARY',
      `folders=${  count}`,
      `sweep=${  variant.sweep
         }s`,
      `accepted=${  kept.length}`,
      `rejected=${  all.length - kept.length}`,
      ...([
        'inotify_watches',
        'cpu_ms_per_s',
        'read_calls_per_s',
        'listings_per_s',
        'log_lines_per_s'
      ] as const).map(function mapName(name) { return `${name  }=${
         spread(kept.flatMap(function flatMapRow(row) { return (row[name] === undefined ? [] : [row[name]]); }))}`; })
    ].join(' '));
  }
}
if (unmeasured.length > 0) throw new Error(`No accepted idle-cost sample for ${unmeasured.join('; ')}; this run measured nothing for those settings; inspect ${artifact}`);
console.log(`Idle cost results: ${  join(
  artifact,
  'results.json'
)}`);
