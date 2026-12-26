/* oxlint-disable test-import/require-eventual-artifact -- The IDE's TypeScript scripts ship as source that Node strips at run time; the package builds a Rust executable and no JavaScript artifact for these tests to import. */
/* oxlint-disable no-restricted-syntax/no-sync -- A small test of a step program creates its fixture files and starts the program synchronously. */
// Checks that the step program of the release jobs writes this machine's container bound to GITHUB_ENV and GITHUB_OUTPUT.
// What: the two files the step appends to carry the CPU count and memory of ciRunnerBound for this host, and a step
// without those runner files fails naming them.
// Why: the tasks and the toolchain probe read these values, so a missing or malformed write would bound the wrong host.
import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { test } from 'node:test';

import { ciRunnerBound, currentHost } from './container-bounds.ts';
import { scratchRoot } from '../../../test-harness/core/src/scratch-root.ts';

const program = join(import.meta.dirname, 'container-bounds-for-ci-runner.ts');

void test('writes the runner bound of this host to GITHUB_ENV and GITHUB_OUTPUT', () => {
  const root = mkdtempSync(join(scratchRoot(), 'container-bounds-for-ci-runner-'));
  using _finallyCleanup = {
    [Symbol.dispose](): void {
      rmSync(root, { recursive: true });
    }
  };
  const environmentFile = join(root, 'github-env');
  const outputFile = join(root, 'github-output');
  writeFileSync(environmentFile, '');
  writeFileSync(outputFile, '');
  const run = spawnSync(process.execPath, [program], {
    encoding: 'utf8',
    env: { ...process.env, GITHUB_ENV: environmentFile, GITHUB_OUTPUT: outputFile }
  });
  assert.equal(run.status, 0, run.stderr);
  const bound = ciRunnerBound(currentHost());
  assert.equal(readFileSync(environmentFile, 'utf8'), `IDE_CONTAINER_CPUS=${String(bound.cpus)}\nIDE_CONTAINER_MEMORY=${String(bound.memoryGiB)}g\n`);
  assert.equal(readFileSync(outputFile, 'utf8'), `cpus=${String(bound.cpus)}\nmemory=${String(bound.memoryGiB)}g\n`);
  assert.ok(run.stdout.includes(`Container bound on this runner: ${String(bound.cpus)} CPUs, ${String(bound.memoryGiB)}g memory`));
});

void test('fails naming GITHUB_ENV and GITHUB_OUTPUT when the step runs outside a GitHub Actions job', () => {
  const run = spawnSync(process.execPath, [program], {
    encoding: 'utf8',
    env: { PATH: process.env.PATH ?? '' }
  });
  assert.equal(run.status, 1);
  assert.ok(run.stderr.includes('GITHUB_ENV and GITHUB_OUTPUT'));
});
/* oxlint-enable no-restricted-syntax/no-sync */
/* oxlint-enable test-import/require-eventual-artifact */
