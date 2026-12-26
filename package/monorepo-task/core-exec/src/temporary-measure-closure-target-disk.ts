#!/usr/bin/env node

/**
 Runs the closure rule check step and reports the peak disk the per-family target folders hold while it runs.

 Temporary measurement wrapper for the branch's closure-rust proof run.

 @module
 */

import {
  spawn,
  spawnSync,
} from 'node:child_process';
import { existsSync, } from 'node:fs';

/**
 The folder under the runner's temporary folder that holds one target folder per family.
 */
const targetRoot = `${process.env.RUNNER_TEMP ?? ''}/closure-rule-target`;

/**
 The most bytes the target folders held at one sample.
 */
let peakBytes = 0;

/**
 The most family target folders that existed at one sample.
 */
let peakFolders = 0;

/**
 Samples the disk the per-family target folders hold and keeps the peak.
 */
function sampleDisk(): void {
  if (!existsSync(targetRoot,)) return;
  const used = spawnSync(
    'du',
    [
      '-sb',
      targetRoot,
    ],
    { encoding: 'utf8', },
  );
  if (used.status === 0) {
    const bytes = Number(used.stdout.split(/\s/u,)[0] ?? 0,);
    if (bytes > peakBytes) peakBytes = bytes;
  }
  const folders = spawnSync(
    'find',
    [
      targetRoot,
      '-mindepth',
      '2',
      '-maxdepth',
      '2',
      '-type',
      'd',
    ],
    { encoding: 'utf8', },
  );
  if (folders.status === 0) {
    const count = folders.stdout
      .split('\n',)
      .filter(function hasText(line: string,): boolean {
        return line !== '';
      },)
      .length;
    if (count > peakFolders) peakFolders = count;
  }
}

/**
 The timer that samples the target folders while the check runs.
 */
const timer = setInterval(sampleDisk, 5_000,);

/**
 When the closure check started.
 */
const startedAt = Date.now();

/**
 The closure rule check process this wrapper reports for.
 */
const child = spawn(
  process.execPath,
  ['package/monorepo-task/core-exec/src/ci-push-checks-closure-changed.ts',],
  {
    stdio: 'inherit',
    env: process.env,
  },
);

child.on('exit', function finished(code: number | null, signal: NodeJS.Signals | null,) {
  clearInterval(timer,);
  sampleDisk();
  console.log(`closure-target-disk-peak-bytes=${String(peakBytes,)}`,);
  console.log(`closure-target-folders-at-peak=${String(peakFolders,)}`,);
  console.log(`closure-check-elapsed-milliseconds=${String(Date.now() - startedAt,)}`,);
  process.exitCode = code ?? (signal === null ? 1 : 1);
},);
