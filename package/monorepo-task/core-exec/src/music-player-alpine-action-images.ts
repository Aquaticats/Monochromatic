/**
 The image, toolchain and cache-report steps of `.github/actions/music-player-alpine/action.yml`.

 @module
 */

import { createHash, } from 'node:crypto';
import { mkdtemp, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
  StepExitError,
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
import { boundsOf, } from './music-player-alpine-action-podman.ts';
import { runInOrder, } from './music-player-release-action-support.ts';
import { rustcHost, } from './rustc-host.ts';
import { wordsOf, } from './shell-word-splitting.ts';

/**
 The number of hex digits the toolchain cache key takes from the package hash.
 */
const TOOLCHAIN_HASH_DIGITS = 12;

/**
 Builds the build, runtime and smoke Alpine images, the "Build the Alpine images" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await buildAlpineImages();
 ```
 */
export async function buildAlpineImages(): Promise<void> {
  await runProgramOrEnd({
    file: 'podman',
    args: ['--version',],
    cwd: process.cwd(),
  },);
  /**
   The empty build context the old step created with `mktemp -d`.
   */
  const context = await mkdtemp(join(
    requiredEnvironment('RUNNER_TEMP',),
    'tmp.',
  ),);
  await runInOrder([
    'build',
    'runtime',
    'smoke',
  ].map(function stepOf(target: string,) {
    return async function buildImage(): Promise<void> {
      await runProgramOrEnd({
        file: 'podman',
        args: [
          'build',
          `--memory=${requiredEnvironment('BUILD_MEMORY',)}`,
          '--cpu-period=100000',
          `--cpu-quota=${requiredEnvironment('BUILD_CPU_QUOTA',)}`,
          '--target',
          target,
          '--tag',
          `music-player-alpine-${target}`,
          '--file',
          'package/music-player/desktop-app/Containerfile.alpine',
          context,
        ],
        cwd: process.cwd(),
      },);
    };
  },),);
}

/**
 Checks the Alpine image's rustc host is the one the matrix leg names, the "Check the toolchain builds for musl
 natively" step.

 @throws {@link StepExitError} With the podman status or 1 when the host differs

 @example
 ```ts
 await checkAlpineToolchainHost();
 ```
 */
export async function checkAlpineToolchainHost(): Promise<void> {
  /**
   The build bounds and extra option words.
   */
  const bounds = boundsOf();
  /**
   What `rustc --version --verbose` printed.
   */
  const result = await runProgram({
    file: 'podman',
    args: [
      'run',
      '--rm',
      `--memory=${bounds.memory}`,
      `--cpus=${bounds.cpus}`,
      ...wordsOf(requiredEnvironment('CONTAINER_EXTRA_OPTIONS',),),
      'music-player-alpine-build',
      'rustc',
      '--version',
      '--verbose',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (result.status !== 0)
    throw new StepExitError(result.status,);
  /**
   The captured output with the trailing newlines `$(...)` removes.
   */
  const info = withoutTrailingLineBreaks(result.stdout,);
  say(info,);
  /**
   The host triple the verbose version names.
   */
  const host = rustcHost(info,);
  /**
   The host triple this matrix leg expects.
   */
  const expected = requiredEnvironment('ALPINE_HOST',);
  if (host !== expected) {
    say(`::error::The Alpine toolchain host is '${host}', expected '${expected}'.`,);
    throw new StepExitError(1,);
  }
}

/**
 Reads the rustc and apk package versions that make the toolchain cache key, the "Read the toolchain" step.

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 await readAlpineToolchainKey();
 ```
 */
export async function readAlpineToolchainKey(): Promise<void> {
  /**
   The build bounds and extra option words.
   */
  const bounds = boundsOf();
  /**
   The `rustc --version` output, before the `tr` transforms.
   */
  const versionRun = await runProgram({
    file: 'podman',
    args: [
      'run',
      '--rm',
      `--memory=${bounds.memory}`,
      `--cpus=${bounds.cpus}`,
      ...wordsOf(requiredEnvironment('CONTAINER_EXTRA_OPTIONS',),),
      'music-player-alpine-build',
      'rustc',
      '--version',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (versionRun.status !== 0)
    throw new StepExitError(versionRun.status,);
  /**
   The rustc version with spaces as underscores and parentheses removed, as the two `tr` calls do.
   */
  const rustcVersion = withoutTrailingLineBreaks(versionRun.stdout,)
    .replaceAll(
    ' ',
    '_',
    )
    .replaceAll(
    '(',
    '',
    )
    .replaceAll(
    ')',
    '',
    );
  /**
   The `apk info` output whose sorted lines are hashed.
   */
  const packagesRun = await runProgram({
    file: 'podman',
    args: [
      'run',
      '--rm',
      `--memory=${bounds.memory}`,
      `--cpus=${bounds.cpus}`,
      ...wordsOf(requiredEnvironment('CONTAINER_EXTRA_OPTIONS',),),
      'music-player-alpine-build',
      'apk',
      'info',
      '--installed',
      '--verbose',
      'rust',
      'cargo',
      'pipewire-dev',
      'alsa-lib-dev',
      'fontconfig-dev',
      'freetype-dev',
    ],
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (packagesRun.status !== 0)
    throw new StepExitError(packagesRun.status,);
  /**
   The same package lines in `sort` order.
   */
  const sorted = await runProgram({
    file: 'sort',
    args: [],
    input: packagesRun.stdout,
    captureStdout: true,
    cwd: process.cwd(),
  },);
  if (sorted.status !== 0)
    throw new StepExitError(sorted.status,);
  /**
   The first 12 hex digits of the sorted package lines' SHA-256, as `sha256sum | cut -c1-12` prints.
   */
  const packages = createHash('sha256',)
    .update(sorted.stdout,)
    .digest('hex',)
    .slice(
    0,
    TOOLCHAIN_HASH_DIGITS,
    );
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `key=${rustcVersion}-${packages}\n`,
  },);
  say(`toolchain: ${rustcVersion} packages ${packages}`,);
}

/**
 Reports the cache hit and the sizes of the restored cache folders, the "Show what the cache restored" step.

 @throws {@link StepExitError} With the `du` status

 @example
 ```ts
 await showAlpineCacheRestored();
 ```
 */
export async function showAlpineCacheRestored(): Promise<void> {
  /**
   The exact-hit string, empty when the cache step gave none.
   */
  const cacheHit = process.env
    .CACHE_HIT
    ?? '';
  /**
   The matched cache key, empty when the cache step gave none.
   */
  const matchedKey = process.env
    .CACHE_MATCHED_KEY
    ?? '';
  say(`cache-hit=${cacheHit} matched-key=${matchedKey}`,);
  /**
   The cache root, relative to the filesystem root when unset, as the unquoted shell variable resolves.
   */
  const cache = process.env
    .CI_CACHE
    ?? '';
  await runProgramOrEnd({
    file: 'du',
    args: [
      '--summarize',
      '--human-readable',
      `${cache}/cargo`,
      `${cache}/target-app`,
      `${cache}/target-nws`,
    ],
    cwd: process.cwd(),
  },);
}
