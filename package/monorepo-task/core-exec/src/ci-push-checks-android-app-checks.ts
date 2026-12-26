#!/usr/bin/env node

/**
 The check step of the `music-player-android-app` job of `.github/workflows/push-checks.yml`: every host check of the Android
 app, each through its own task of `package/music-player/android-app/BUILD`.

 It records what the run was built with, runs each check whatever the ones before it came to, and ends red when one did
 not pass. A check that ended because a repository did not serve a download is printed apart from a failing one. It runs
 no test on a device: the instrumented APKs are built and named as built.

 Reads `ANDROID_HOME` (set by the job's toolchain step), `SHARD` (the matrix leg, `1/2`; empty means the only leg) and
 `GITHUB_STEP_SUMMARY`. Imports only `node:` modules and sibling files that do, because the job runs it with the
 runner's Node and no dependency installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-android-app-checks.ts
 ```
 */

import {
  appendFile,
  mkdir,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  aapt2PathOf,
  type CapturedRun,
} from './ci-push-checks-android-app-file-evidence.ts';
import {
  checkAndroidApp,
  summaryLinesOf,
  watchedRun,
  type WatchedRun,
} from './ci-push-checks-android-app-run.ts';
import { androidAppShardTasksOf, } from './ci-push-checks-android-app-shards.ts';
import {
  installGradleTimingInitScript,
  machineTimingLine,
} from './ci-push-checks-android-app-timing.ts';
import { parsePackageShard, } from './ci-push-checks-per-package-shards.ts';
import {
  appendToRunnerFile,
  readJsonFile,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';

/**
 The programs whose versions say what the run was built with.
 */
const VERSION_PROGRAMS: readonly {
  readonly file: string;
  readonly args: readonly string[];
}[] = [
  {
    file: 'git',
    args: [
      'rev-parse',
      'HEAD',
    ],
  },
  {
    file: 'java',
    args: ['--version',],
  },
  {
    file: 'rustc',
    args: ['--version',],
  },
  {
    file: 'cargo',
    args: [
      'ndk',
      '--version',
    ],
  },
  {
    file: 'cargo',
    args: [
      'nextest',
      '--version',
    ],
  },
];

/**
 The folders of the SDK whose entries are the installed versions.
 */
const SDK_FOLDERS: readonly string[] = [
  'platforms',
  'build-tools',
  'ndk',
];

/**
 Prints the source revision and the versions of everything the app is built with.

 @param androidHome - the Android SDK's folder

 @param run - how a program is run and read

 @example
 ```ts
 await sayInputs({ androidHome: '/sdk', run });
 ```
 */
async function sayInputs({
  androidHome,
  run,
}: {
  readonly androidHome: string;
  readonly run: CapturedRun;
},): Promise<void> {
  for (const program of VERSION_PROGRAMS) {
    /**
     What the program printed about itself.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the lines read in one order.
    const { stdout, } = await run(program,);
    say(`${program.file} ${program.args
      .join(' ',)}: ${stdout.trim()
        .split('\n',)
        .join('; ',)}`,);
  }
  for (const folder of SDK_FOLDERS) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the lines read in one order.
    say(`Android SDK ${folder}: ${(await readdir(join(
      androidHome,
      folder,
    ),)).join(', ',)}`,);
  }
}

/**
 Runs a program in the repository and reads its standard output.

 @param file - the program

 @param args - its arguments

 @returns its status and standard output

 @example
 ```ts
 await capture({ file: 'git', args: ['rev-parse', 'HEAD'] });
 ```
 */
async function capture({
  file,
  args,
}: {
  readonly file: string;
  readonly args: readonly string[];
},): Promise<{
  readonly status: number;
  readonly stdout: string;
}> {
  return await runProgram({
    file,
    args,
    cwd: process.cwd(),
    captureStdout: true,
  },);
}

/**
 Runs one task through Pants, showing what it prints.

 @param task - the task

 @returns its exit status and lines

 @example
 ```ts
 await runTaskThroughPants('//package/music-player/android-app:test:unit');
 ```
 */
async function runTaskThroughPants(task: string,): Promise<WatchedRun> {
  const startedAt = Date.now();
  const startedLine = `BENCH_WRAPPER_START ${task} ${new Date(startedAt,).toISOString()} epoch_ms=${String(startedAt,)}`;
  say(startedLine,);
  const result = await watchedRun({
    file: PANTS_PROGRAM,
    args: pantsTaskInvocationOf({ words: [task,], },)
      .args,
    cwd: process.cwd(),
  },);
  const finishedAt = Date.now();
  const finishedLine = `BENCH_WRAPPER_END ${task} ${new Date(finishedAt,).toISOString()} epoch_ms=${String(finishedAt,)} elapsed_ms=${String(finishedAt - startedAt,)}`;
  say(finishedLine,);
  const wrapperLog = join(
    process.cwd(),
    'package/music-player/android-app/build',
    'bench-wrapper.log',
  );
  await mkdir(
    join(
      process.cwd(),
      'package/music-player/android-app/build',
    ),
    { recursive: true, },
  );
  await appendFile(
    wrapperLog,
    `${startedLine}\n${finishedLine}\n`,
  );
  return result;
}

await runStep(async function androidAppChecks(): Promise<void> {
  /**
   The repository, which the job runs the step in.
   */
  const checkout = process.cwd();
  /**
   The SDK the toolchain step installed.
   */
  const androidHome = requiredEnvironment('ANDROID_HOME',);
  /**
   Runs a program and reads its standard output.
   */
  const run: CapturedRun = capture;
  await installGradleTimingInitScript();
  say(machineTimingLine(),);
  await sayInputs({
    androidHome,
    run,
  },);
  /**
   This job's matrix leg.
   */
  const shard = parsePackageShard({ text: process.env
    .SHARD
    ?? '', },);
  /**
   The tasks this leg runs.
   */
  const tasks = androidAppShardTasksOf({ shard, },);
  say(`Android app checks shard ${String(shard.index,)}/${String(shard.total,)}: ${tasks.map(function addressOf({ task, },): string {
    return task;
  },)
    .join(', ',)}`,);
  /**
   Every task's result.
   */
  const results = await checkAndroidApp({
    checkout,
    aapt2: aapt2PathOf({
      lock: await readJsonFile('chromapm.lock.json',),
      androidHome,
    },),
    run,
    runTask: runTaskThroughPants,
    say,
    tasks,
  },);
  /**
   The closing summary.
   */
  const summary = summaryLinesOf(results,);
  for (const line of summary) say(line,);
  await appendToRunnerFile({
    variable: 'GITHUB_STEP_SUMMARY',
    text: `### Android music player checks (shard ${String(shard.index,)}/${String(shard.total,)})\n\n\`\`\`text\n${summary.join('\n',)}\n\`\`\`\n`,
  },);
  /**
   The tasks that did not pass.
   */
  const red = results.filter(function isRed({ verdict, },): boolean {
    return verdict !== 'passed';
  },);
  if (red.length > 0) {
    sayOnStandardError(`::error::${String(red.length,)} of the Android app's ${String(results.length,)} checks did not pass: ${red.map(function nameOf({
      task,
      verdict,
    },): string {
      return `${task.task} (${verdict})`;
    },)
      .join(', ',)}`,);
    throw new StepExitError(1,);
  }
},);
