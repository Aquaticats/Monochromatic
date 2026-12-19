#!/usr/bin/env node

/**
 Requests a fresh runner for the Android build when Gradle reports an unresolved plugin or a failed repository request.
 The first diagnostic stays visible. A failed replacement job stops the release.
 Uses Node built-ins and sibling programs so it runs before a workspace install.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { createInterface, } from 'node:readline';
import type {
  Readable,
  Writable,
} from 'node:stream';

import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsExportCodegenArgsOf,
} from './pants-task-invocation.ts';

//region Inspect the first task's diagnostics without keeping a build log in memory

/**
 Copies a stream to its original destination and remembers Gradle's repository diagnostics.
 Run 49964574402 reported the plugin marker on its own line after the list of repositories failed.

 @param source - Task output to inspect across chunk boundaries

 @param destination - Original log channel

 @returns Whether Gradle reported a plugin or dependency fetch failure
 */
async function monitor({
  source,
  destination,
}: {
  readonly source: Readable;
  readonly destination: Writable;
},): Promise<boolean> {
  /**
   True after a repository lookup failed on this channel.
   */
  let unresolved = false;
  /**
   Line boundaries keep a diagnostic recognizable across writes.
   */
  const lines = createInterface({
    input: source,
    crlfDelay: Infinity,
  },);
  source.pipe(
    destination,
    { end: false, },
  );
  for await (const line of lines) {
    /**
     Gradle indents each nested failure.
     */
    const message = line.trimStart();
    if (message.startsWith('- Plugin Repositories (could not resolve plugin artifact ',)
      || message.startsWith("> Could not GET 'https://",)
      || message.startsWith("> Could not HEAD 'https://",)) {
      unresolved = true;
    }
  }
  return unresolved;
}

//endregion Inspect the first task's diagnostics without keeping a build log in memory

//region A single retry preserves the same task, environment and signing checks

await runStep(async function androidReleaseTask() {
  /**
   Only the release workflow's two Gradle tasks can run here.
   */
  const task = requiredEnvironment('ANDROID_RELEASE_TASK',);
  if ((task !== 'notices') && (task !== 'build:release')) {
    failWith({
      status: 1,
      message: '::error::Expected the Android notices or build:release task.',
    },);
  }
  /**
   Both attempts run the same task with its inherited environment.
   */
  const request = {
    file: PANTS_PROGRAM,
    args: pantsExportCodegenArgsOf({ task: `//package/music-player/android-app:${task}`, },),
    cwd: process.cwd(),
  };
  /**
   First attempt, with both channels forwarded and inspected.
   */
  const child = spawn(
    request.file,
    request.args,
    { stdio: [
      'ignore',
      'pipe',
      'pipe',
    ], },
  );
  /**
   Wait for process exit and for the final diagnostic on each pipe.
   */
  const [, stdout, stderr,] = await Promise.all([
    once(
      child,
      'close',
    ),
    monitor({
      source: child.stdout,
      destination: process.stdout,
    },),
    monitor({
      source: child.stderr,
      destination: process.stderr,
    },),
  ],);
  if (child.exitCode === 0)
    return;
  // A second process in the same job reused the failing runner in run 49976778274.
  // A replacement job must propagate any failure. A signal or an unrelated error must never request a retry.
  if ((child.exitCode === null) || (!(stdout || stderr))
    || (process.env
      .GITHUB_JOB
      !== 'build-android'))
    throw new StepExitError(child.exitCode ?? 1,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: 'fresh_runner=true\n',
  },);
  sayOnStandardError(`::warning::Gradle could not fetch a dependency during ${task}. Requesting a fresh Android runner.`,);
},);

//endregion A single retry preserves the same task, environment and signing checks
