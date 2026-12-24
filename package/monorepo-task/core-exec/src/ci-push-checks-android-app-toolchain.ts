#!/usr/bin/env node

/**
 The toolchain step of the `music-player-android-app` job of `.github/workflows/push-checks.yml`: the locked JDK, Android SDK
 components, Rust toolchain with its Android targets, cargo-ndk, cargo-nextest and CMake, installed by `chromapm` (which
 the job's `repo-tools-setup` step puts on `PATH`), then handed to the later steps through `GITHUB_ENV` and
 `GITHUB_PATH`.

 Reads `RUNNER_TEMP`, `GITHUB_ENV` and `GITHUB_PATH`. Imports only `node:` modules and sibling files that do.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-android-app-toolchain.ts
 ```
 */

import { join, } from 'node:path';

import { installAndroidAppToolchain, } from './ci-push-checks-android-app-toolchain-logic.ts';
import {
  appendToRunnerFile,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

await runStep(async function androidAppToolchain(): Promise<void> {
  /**
   What the install left.
   */
  const toolchain = await installAndroidAppToolchain({
    checkout: process.cwd(),
    work: join(
      requiredEnvironment('RUNNER_TEMP',),
      'android-app-toolchain',
    ),
    async chromapm({
      args,
      cwd,
      capture,
    },) {
      /**
       How chromapm ended, with its output when it was asked for.
       */
      const { status, stdout, } = await runProgram({
        file: 'chromapm',
        args,
        cwd,
        captureStdout: capture,
      },);
      if (status !== 0) throw new StepExitError(status,);
      return stdout;
    },
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: Object.entries(toolchain.environment,)
      .map(function lineOf([name, value,],): string {
        return `${name}=${value}\n`;
      },)
      .join('',),
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${toolchain.binFolder}\n`,
  },);
  for (const [name, value,] of Object.entries(toolchain.environment,)) say(`${name}=${value}`,);
},);
