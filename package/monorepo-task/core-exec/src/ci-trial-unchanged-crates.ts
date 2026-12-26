#!/usr/bin/env node

/**
 Temporary trial program for measuring Cargo rebuilds of a few crates on a Namespace machine. It runs the real crate
 test path through `testCrates`, with a cargo wrapper that turns on Cargo's fingerprint logging, and prints a summary.

 @module
 */

import {
  chmodSync,
} from 'node:fs';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  settleToolchain,
  skipGlobalZshCompletions,
} from './ci-push-checks-rust-tests-toolchain.ts';
import { requiredEnvironment, } from './github-actions-step-support.ts';
import { testCrates, } from './ci-push-checks-rust-tests-run.ts';
import { runCrateTest, } from './ci-push-checks-rust-tests-task.ts';

/**
 Runs the trial over the packages named in PACKAGES.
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
  const invocationsPath = join(wrapperDir, 'invocations',);
  await writeFile(
    wrapperPath,
    `#!/bin/sh\nprintf '%s\\n' "$*" >> ${JSON.stringify(invocationsPath,)}\nexport CARGO_LOG="cargo::compiler::fingerprint=info"\nexec ${realCargo} "$@"\n`,
    'utf8',
  );
  chmodSync(wrapperPath, 0o755,);
  process.env.PATH = `${wrapperDir}:${process.env.PATH ?? ''}`;
  await settleToolchain({ cwd, },);
  await skipGlobalZshCompletions(cwd,);
  const startedAt = Date.now();
  let totalCompilings = 0;
  const outcomes = await testCrates({
    folders,
    cwd,
    runTest: async function runOne(request,) {
      const started = Date.now();
      const run = await runCrateTest({
        folder: request.folder,
        cwd: request.cwd,
        ...(request.limitMilliseconds === undefined ? {} : { limitMilliseconds: request.limitMilliseconds, }),
      },);
      const compilings = run.output
        .split('\n',)
        .filter(function isCompiling(line: string,): boolean {
          return /Compiling \S+ v\d/.test(line,);
        },).length;
      totalCompilings += compilings;
      request.write(run.output,);
      request.write(`\nTRIAL-END ${request.folder} status=${String(run.status,)} seconds=${((Date.now() - started) / 1000).toFixed(1,)} compilings=${String(compilings,)}\n`,);
      return run;
    },
  },);
  process.stdout.write(`TRIAL-TOTAL seconds=${((Date.now() - startedAt) / 1000).toFixed(1,)} compilings=${String(totalCompilings,)}\n`,);
  for (const outcome of outcomes) {
    process.stdout.write(`TRIAL-OUTCOME ${outcome.folder} ${outcome.verdict} ${outcome.reason}\n`,);
  }
  try {
    const invocations = await readFile(invocationsPath, 'utf8',);
    process.stdout.write(`TRIAL-WRAPPER lines=${String(invocations.split('\n',).length,)} first=${JSON.stringify(invocations.split('\n',)[0])}\n`,);
  }
  catch (error) {
    process.stdout.write(`TRIAL-WRAPPER missing ${String(error,)}\n`,);
  }
  if (process.env.TRIAL_CHANGE_LINE === 'true') {
    const changedPath = 'package/forbidden-strings/core/src/ast/smart.rs';
    const original = await readFile(changedPath, 'utf8',);
    await writeFile(changedPath, `${original}\n// trial changed line\n`, 'utf8',);
    const started = Date.now();
    const run = await runCrateTest({
      folder: 'package/forbidden-strings/core',
      cwd,
    },);
    const compiled = run.output
      .split('\n',)
      .filter(function isCompiling(line: string,): boolean {
        return /Compiling \S+ v\d/.test(line,);
      },)
      .map(function crateOf(line: string,): string {
        return line.trim();
      },);
    process.stdout.write(`TRIAL-CHANGED-LINE file=${changedPath} status=${String(run.status,)} seconds=${((Date.now() - started) / 1000).toFixed(1,)} compilings=${String(compiled.length,)} crates=${JSON.stringify(compiled,)}
`,);
  }
}

await main();
