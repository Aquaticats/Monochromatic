#!/usr/bin/env node

/**
 The plugin-bundle check of `.github/workflows/push-checks.yml`: builds every committed plugin bundle from what Git tracks
 and compares the result with the file the commit holds.

 The discovery, comparison and report lines are `ci-push-checks-plugin-bundles.ts` beside this file; this entry reads the
 plan's `SINCE` value, gives the check the real programs and filesystem, and turns its status into the step's. Imports
 only `node:` modules and sibling files that do, because the job runs it with the runner's Node.

 @example
 ```bash
 SINCE=whole-tree node package/monorepo-task/core-exec/src/ci-push-checks-plugin-bundles-changed.ts
 ```
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  checkCommittedPluginBundles,
  type PluginBundleProgramAnswer,
  type PluginBundleProgramRequest,
} from './ci-push-checks-plugin-bundles.ts';
import { WHOLE_TREE_START, } from './ci-push-checks-types.ts';
import {
  clearPluginBundleArtifact,
  keepBuiltBundleFiles,
  PLUGIN_BUNDLES_ARTIFACT_FOLDER,
} from './plugin-bundles-built-artifact.ts';
import {
  runProgram,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Runs Git's listing commands with standard output captured.

 @param request - the program, its args and its working folder

 @returns its status and captured standard output
 */
async function runGit(request: PluginBundleProgramRequest,): Promise<PluginBundleProgramAnswer> {
  /**
   What Git left.
   */
  const outcome = await runProgram({
    file: request.file,
    args: request.args,
    cwd: request.cwd,
    captureStdout: true,
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
  };
}

/**
 Runs one plugin's build task with its output passing through to the step log.

 @param request - the program, its args and its working folder

 @returns its status
 */
async function runBuild(request: PluginBundleProgramRequest,): Promise<PluginBundleProgramAnswer> {
  /**
   What the task runner left; its output already reached the step log.
   */
  const outcome = await runProgram({
    file: request.file,
    args: request.args,
    cwd: request.cwd,
  },);
  return {
    status: outcome.status,
    stdout: '',
  };
}

/**
 Runs the plugin-bundle check for this step.

 @throws {@link StepExitError} With status 1 when a bundle failed or differs
 */
async function runPluginBundleCheck(): Promise<void> {
  /**
   The checkout root every read and build runs in.
   */
  const cwd = process.cwd();
  /**
   The check chooser's own range start for this check, or the whole tree when the step was given none.
   */
  const since = process.env
    .SINCE
    ?? WHOLE_TREE_START;
  // A green run keeps nothing: any artifact folder an earlier local run left is removed before the check starts.
  await clearPluginBundleArtifact({
    cwd,
    artifactFolder: PLUGIN_BUNDLES_ARTIFACT_FOLDER,
  },);
  /**
   The status the check ended with.
   */
  const status = await checkCommittedPluginBundles({
    cwd,
    since,
    readText: async function readTrackedText(path,): Promise<string> {
      return await readFile(
        join(
          cwd,
          path,
        ),
        'utf8',
      );
    },
    runGit,
    runBuild,
    keepBuilt: async function keepBuilt({
      bundle,
      entries,
    },): Promise<void> {
      await keepBuiltBundleFiles({
        cwd,
        artifactFolder: PLUGIN_BUNDLES_ARTIFACT_FOLDER,
        bundle,
        entries,
      },);
    },
    print: say,
    printError: sayOnStandardError,
  },);
  if (status !== 0) throw new StepExitError(status,);
}

await runStep(runPluginBundleCheck,);
