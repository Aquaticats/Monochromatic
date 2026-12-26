#!/usr/bin/env node

/**
 The step of the Rust tests check that computes the GitHub Actions cache key of the nested compositor's release build,
 from its source, every path dependency, its lock file, the locked Rust toolchain, the linked system libraries and the
 runner image. It writes `key` and `digest` to `GITHUB_OUTPUT`, and prints the key so the job's log names the entry a
 restore and save step uses.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-nested-compositor-cache-key.ts
 ```
 */

import { readFile, } from 'node:fs/promises';

import {
  NESTED_COMPOSITOR_LINKED_LIBRARY_MODULES,
  NESTED_COMPOSITOR_TOOLCHAIN_LOCK_PATH,
  nestedCompositorCacheKeyOf,
  nestedCompositorCachePartsOf,
  toolchainVersionOf,
  unavailableLibraryVersionOf,
  type NestedCompositorRunnerImage,
} from './ci-push-checks-nested-compositor-cache-key-rules.ts';
import {
  appendToRunnerFile,
  runProgram,
  runStep,
  say,
} from './github-actions-step-support.ts';

/**
 The runner image labels GitHub gives a hosted runner, empty when a caller runs this program elsewhere.

 @returns The runner image the key names

 @example
 ```ts
 runnerImageOf();
 ```
 */
function runnerImageOf(): NestedCompositorRunnerImage {
  return {
    os: process.env
      .RUNNER_OS
      ?? '',
    arch: process.env
      .RUNNER_ARCH
      ?? '',
    imageOs: process.env
      .ImageOS
      ?? '',
    imageVersion: process.env
      .ImageVersion
      ?? '',
  };
}

/**
 The versions of the linked system libraries installed on this runner, asked of pkg-config.

 @param cwd - The checkout root

 @returns One version entry for each module, with a marker when pkg-config could not answer

 @example
 ```ts
 await libraryVersionsOf({ cwd: process.cwd() });
 ```
 */
async function libraryVersionsOf({ cwd, }: { readonly cwd: string; },): Promise<Readonly<Record<string, string>>> {
  /**
   Each module and what pkg-config answered for it.
   */
  const entries = await Promise.all(NESTED_COMPOSITOR_LINKED_LIBRARY_MODULES.map(
    async function versionOf(moduleName: string,): Promise<readonly [
      string,
      string,
    ]> {
      /**
       What pkg-config answered for this module.
       */
      const answer = await runProgram({
        file: 'pkg-config',
        args: [
          '--modversion',
          moduleName,
        ],
        cwd,
        captureStdout: true,
        captureStderr: true,
        reportStartFailure: false,
      },);
      /**
       What the module's version is, or why it could not be read.
       */
      /**
       What pkg-config printed for the module.
       */
      const { stdout, } = answer;
      /**
       Its version without the trailing line break.
       */
      const version = stdout.trim();
      return [
        moduleName,
        (answer.status === 0) && (version !== '')
          ? version
          : unavailableLibraryVersionOf({ status: answer.startErrorCode ?? answer.status, },),
      ];
    },
  ),);
  return Object.fromEntries(entries,);
}

/**
 Computes the cache key, prints it, and publishes it for the workflow's cache steps.

 @example
 ```ts
 await publishCompositorCacheKey();
 ```
 */
async function publishCompositorCacheKey(): Promise<void> {
  /**
   The checkout root.
   */
  const cwd = process.cwd();
  /**
   What identifies the runner image.
   */
  const runnerImage = runnerImageOf();
  /**
   The locked Rust toolchain version.
   */
  const toolchainVersion = toolchainVersionOf({ lockText: await readFile(
    NESTED_COMPOSITOR_TOOLCHAIN_LOCK_PATH,
    'utf8',
  ), },);
  /**
   The linked system library versions.
   */
  const libraryVersions = await libraryVersionsOf({ cwd, },);
  /**
   Every part the key hashes.
   */
  const parts = await nestedCompositorCachePartsOf({
    cwd,
    runnerImage,
    toolchainVersion,
    libraryVersions,
  },);
  /**
   The key and digest made from them.
   */
  const {
    key,
    digest,
  } = nestedCompositorCacheKeyOf({ parts, },);
  say(`The nested compositor cache key is ${key}`,);
  if ((process.env
    .GITHUB_OUTPUT
    ?? '') === '') return;
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `key=${key}\ndigest=${digest}\n`,
  },);
}

await runStep(publishCompositorCacheKey,);
