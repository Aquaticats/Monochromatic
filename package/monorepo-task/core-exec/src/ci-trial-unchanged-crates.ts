#!/usr/bin/env node

/**
 Temporary trial program for measuring Cargo rebuilds of a few crates on a Namespace machine. It runs the crates' Pants
 test targets at once with Cargo's fingerprint logging turned on, captures each crate's output, and prints a summary.

 @module
 */

import {
  createWriteStream,
  openSync,
  closeSync,
  chmodSync,
} from 'node:fs';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { spawn, } from 'node:child_process';
import { join, } from 'node:path';

import {
  settleToolchain,
  skipGlobalZshCompletions,
} from './ci-push-checks-rust-tests-toolchain.ts';
import { requiredEnvironment, } from './github-actions-step-support.ts';
import { crateTestTaskIn, runCrateTest, } from './ci-push-checks-rust-tests-task.ts';
import { pantsExportCodegenArgsOf, } from './pants-task-invocation.ts';

/**
 One crate's Pants run.
 */
type CrateRun = {
  readonly folder: string;
  readonly logPath: string;
  readonly status: number | null;
  readonly seconds: number;
};

/**
 Lines worth printing from a crate's output.
 */
function keepLine(line: string,): boolean {
  return /Compiling |Checking |Finished `|fingerprint dirty for|fingerprint error for|    dirty:|    err:|stale: |Summary \[|FAIL \[|error\[|^error:|warning: |TRIAL-/.test(line,);
}

/**
 Runs one crate's test target with Cargo's fingerprint log captured.
 */
async function runOne({
  folder,
  cwd,
  wrapperDir,
  realCargo,
}: {
  readonly folder: string;
  readonly cwd: string;
  readonly wrapperDir: string;
  readonly realCargo: string;
},): Promise<CrateRun> {
  const slug = folder.replaceAll('/', '_',);
  const logPath = join(process.env.RUNNER_TEMP ?? '/tmp', `trial-${slug}.log`,);
  const target = await crateTestTaskIn({
    folder,
    cwd,
  },);
  const args = pantsExportCodegenArgsOf({ task: target, },);
  const startedAt = Date.now();
  const result = await new Promise<{ status: number | null; }>(function run(resolve) {
    const fd = openSync(logPath, 'w',);
    const child = spawn('pants', args, {
      cwd,
      env: {
        ...process.env,
        PATH: `${wrapperDir}:${process.env.PATH ?? ''}`,
        CARGO_LOG: 'cargo::core::compiler::fingerprint=info',
      },
      stdio: ['ignore', fd, fd,],
    },);
    child.on('exit', function done(status,) {
      closeSync(fd,);
      resolve({ status, },);
    },);
  },);
  return {
    folder,
    logPath,
    status: result.status,
    seconds: (Date.now() - startedAt) / 1000,
  };
}

/**
 Runs the trial over the packages named in PACKAGES, at most four at once.
 */
async function main(): Promise<void> {
  const cwd = process.cwd();
  const folders = requiredEnvironment('PACKAGES',)
    .split(/\s+/,)
    .filter(function nonEmpty(value: string,): boolean {
      return value !== '';
    },);
  const runnerTemp = requiredEnvironment('RUNNER_TEMP',);
  const wrapperDir = join(runnerTemp, 'trial-cargo-wrapper',);
  await mkdir(wrapperDir, { recursive: true, },);
  const realCargo = join(requiredEnvironment('HOME',), '.cargo', 'bin', 'cargo',);
  const wrapperPath = join(wrapperDir, 'cargo',);
  await writeFile(
    wrapperPath,
    `#!/bin/sh\nexport CARGO_LOG="cargo::core::compiler::fingerprint=info"\nexec ${realCargo} "$@"\n`,
    'utf8',
  );
  chmodSync(wrapperPath, 0o755,);
  await settleToolchain({ cwd, },);
  await skipGlobalZshCompletions(cwd,);
  const startedAt = Date.now();
  const runs: CrateRun[] = [];
  const pending = [...folders,];
  const workers = Array.from({ length: Math.min(folders.length, 4,), }, async function worker() {
    for (;;) {
      const folder = pending.shift();
      if (folder === undefined) return;
      const run = await runOne({
        folder,
        cwd,
        wrapperDir,
        realCargo,
      },);
      runs.push(run,);
    }
  },);
  await Promise.all(workers,);
  runs.sort(function byFolder(left: CrateRun, right: CrateRun,): number {
    return left.folder.localeCompare(right.folder,);
  },);
  let totalCompilings = 0;
  for (const run of runs) {
    const text = await readFile(run.logPath, 'utf8',);
    const lines = text.split('\n',);
    const compilings = lines.filter(function isCompiling(line: string,): boolean {
      return /Compiling \S+ v\d/.test(line,);
    },).length;
    const checkings = lines.filter(function isChecking(line: string,): boolean {
      return /Checking \S+ v\d/.test(line,);
    },).length;
    totalCompilings += compilings;
    process.stdout.write(`TRIAL-BEGIN ${run.folder}\n`,);
    for (const line of lines) {
      if (keepLine(line,)) process.stdout.write(`${line}\n`,);
    }
    process.stdout.write(`TRIAL-END ${run.folder} status=${String(run.status,)} seconds=${run.seconds.toFixed(1,)} compilings=${String(compilings,)} checkings=${String(checkings,)}\n`,);
  }
  process.stdout.write(`TRIAL-TOTAL seconds=${((Date.now() - startedAt) / 1000).toFixed(1,)} compilings=${String(totalCompilings,)}\n`,);
  for (const run of runs) {
    if (run.status !== 0) process.exitCode = 1;
  }
}

await main();
