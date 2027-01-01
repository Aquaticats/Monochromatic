#!/usr/bin/env node

/**
 The toolchain step of the `music-player-android-app` job of `.github/workflows/push-checks.yml`: the locked JDK, Android SDK
 components, Rust toolchain with its Android targets, cargo-ndk and cargo-nextest, installed by `chromapm` (which
 the job's `repo-tools-setup` step puts on `PATH`), then handed to the later steps through `GITHUB_ENV` and
 `GITHUB_PATH`.

 Reads `TOOLS` (the space-separated tool ids the matrix leg's tasks need), `RUNNER_TEMP`, `GITHUB_ENV` and `GITHUB_PATH`.
 Imports only `node:` modules and sibling files that do.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-android-app-toolchain.ts
 ```
 */

import { join, } from 'node:path';

import { giveTheSdkGithubsNdk, } from './android-ndk-highest-on-github.ts';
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
    tools: requiredEnvironment('TOOLS',)
      .split(' ',)
      .filter(function hasText(tool: string,): boolean {
        return tool !== '';
      },),
    async chromapm({
      args,
      cwd,
      capture,
    },) {
      /**
       How chromapm ended, with its output when it was asked for.
       */
      const {
        status,
        stdout,
      } = await runProgram({
        file: 'chromapm',
        args,
        cwd,
        captureStdout: capture,
      },);
      if (status !== 0) throw new StepExitError(status,);
      return stdout;
    },
  },);
  /**
   The SDK it installed, when this leg's tasks need one.
   */
  const { ANDROID_HOME: sdk, } = toolchain.environment;
  if (sdk !== undefined) {
    await giveTheSdkGithubsNdk({
      sdk,
      environment: process.env,
    },);
  }
  /**
   One `NAME=value` line per declared name, which is what `GITHUB_ENV` takes.
   */
  const lines = Object.keys(toolchain.environment,)
    .map(function lineOf(name: string,): string {
      return `${name}=${toolchain.environment[name] ?? ''}`;
    },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: lines.map(function ended(line: string,): string {
      return `${line}\n`;
    },)
      .join('',),
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${toolchain.binFolder}\n`,
  },);
  for (const line of lines) say(line,);
},);
