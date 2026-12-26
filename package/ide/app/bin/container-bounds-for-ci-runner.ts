#!/usr/bin/env node

/**
 The "Bound the containers to this runner" step of the IDE release's `tests` and `build` jobs: computes the bound of the
 task containers from the machine the job got and publishes it for the later steps.

 It writes `IDE_CONTAINER_CPUS` and `IDE_CONTAINER_MEMORY` to `GITHUB_ENV`, which every later container task reads through
 `container-bounds.ts`, and writes the same two values to `GITHUB_OUTPUT` as `cpus` and `memory`.
 */

import { appendFile, } from 'node:fs/promises';

import {
  ciRunnerBound,
  ciRunnerMemoryReserveGiB,
  currentHost,
} from './container-bounds.ts';

/**
 The values written for the containers of this runner.
 */
const host = currentHost();
/**
 The CPU count and memory size the containers of this runner get.
 */
const bound = ciRunnerBound(host,);
/**
 Where the runner collects environment variables for later steps.
 */
const environmentFile = process.env
  .GITHUB_ENV;
/**
 Where the runner collects outputs for later steps of this job.
 */
const outputFile = process.env
  .GITHUB_OUTPUT;
if ((environmentFile === undefined) || (outputFile === undefined)) {
  process.stderr
    .write('::error::The bound of this runner needs GITHUB_ENV and GITHUB_OUTPUT. Run this step inside a GitHub Actions job.\n',);
  process.exitCode = 1;
}
else {
  await appendFile(
    environmentFile,
    `IDE_CONTAINER_CPUS=${String(bound.cpus,)}\nIDE_CONTAINER_MEMORY=${String(bound.memoryGiB,)}g\n`,
  );
  await appendFile(
    outputFile,
    `cpus=${String(bound.cpus,)}\nmemory=${String(bound.memoryGiB,)}g\n`,
  );
  process.stdout
    .write(`Container bound on this runner: ${String(bound.cpus,)} CPUs, ${String(bound.memoryGiB,)}g memory, leaving ${String(ciRunnerMemoryReserveGiB,)} GiB to Podman and the runner\n`,);
}
