#!/usr/bin/env node

/**
 The `linter-kotlin` step of the `music-player-android-app` job of `.github/workflows/push-checks.yml`: the Kotlin
 linter's own tests, through `//package/linter/kotlin:test`, in the job that already holds the JDK and a Gradle cache.

 It ends red unless the task ended green, a test ran for each test source file and none failed, and it names each failed
 test in an annotation.

 Reads `GITHUB_STEP_SUMMARY`; `JAVA_HOME` reaches the task from the job's toolchain step. Imports only `node:` modules and
 sibling files that do, because the job runs it with the runner's Node and no dependency installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-linter-kotlin.ts
 ```
 */

import { join, } from 'node:path';

import { testFilesIn, } from './ci-push-checks-android-app-junit.ts';
import { watchedRun, } from './ci-push-checks-android-app-run.ts';
import {
  LINTER_KOTLIN_TASK,
  LINTER_KOTLIN_TEST_FOLDER,
  linterKotlinReportOf,
} from './ci-push-checks-linter-kotlin-logic.ts';
import {
  appendToRunnerFile,
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  PANTS_PROGRAM,
  pantsTaskInvocationOf,
} from './pants-task-invocation.ts';

await runStep(async function linterKotlinTests(): Promise<void> {
  /**
   The repository, which the job runs the step in.
   */
  const checkout = process.cwd();
  /**
   What the task left.
   */
  const {
    status,
    lines,
  } = await watchedRun({
    file: PANTS_PROGRAM,
    args: pantsTaskInvocationOf({ words: [LINTER_KOTLIN_TASK,], },)
      .args,
    cwd: checkout,
  },);
  /**
   What the run came to.
   */
  const report = linterKotlinReportOf({
    status,
    lines,
    testFiles: await testFilesIn(join(
      checkout,
      LINTER_KOTLIN_TEST_FOLDER,
    ),),
  },);
  for (const line of report.lines) say(line,);
  for (const notice of report.notices) say(notice,);
  await appendToRunnerFile({
    variable: 'GITHUB_STEP_SUMMARY',
    text: `### Kotlin linter tests\n\n\`\`\`text\n${report.lines
      .join('\n',)}\n\`\`\`\n`,
  },);
  for (const error of report.errors) sayOnStandardError(error,);
  if (!report.passed) throw new StepExitError(1,);
},);
