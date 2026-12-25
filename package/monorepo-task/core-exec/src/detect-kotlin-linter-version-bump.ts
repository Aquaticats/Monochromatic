#!/usr/bin/env node

/**
 The "Detect version change" step of `.github/workflows/kotlin-linter-publish.yml`: reads the linter's version from
 `package/linter/kotlin/gradle.properties` and decides whether this run publishes it.

 Reads `EVENT_NAME` and `BEFORE_SHA` (the push event's `before`, empty on a dispatch); appends `should_publish` and
 `version` to `GITHUB_OUTPUT`. A dispatch publishes (its own `dry-run` input holds the upload back); a push publishes
 only when the version differs from the one at `BEFORE_SHA`. A push whose earlier version cannot be read publishes
 nothing and says so in a warning, because what is uploaded to Maven Central cannot be taken back. A version file
 without a version ends the step with status 1.

 Imports only `node:` modules and sibling files that do, because the workflow runs it right after checkout, before any
 dependency is installed, on the runner's own Node.

 @example
 ```bash
 EVENT_NAME=workflow_dispatch node package/monorepo-task/core-exec/src/detect-kotlin-linter-version-bump.ts
 ```
 */

import { readFile, } from 'node:fs/promises';

import {
  appendToRunnerFile,
  runProgram,
  runStep,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';
import {
  isComparablePush,
  KOTLIN_LINTER_VERSION_FILE,
  versionOfProperties,
} from './kotlin-linter-release-rules.ts';

/**
 The version the file held at the commit before a push.

 @param beforeSha - That commit

 @returns The version, or the empty string with a warning when it cannot be read

 @example
 ```ts
 const before = await versionBefore('0123456789012345678901234567890123456789',);
 ```
 */
async function versionBefore(beforeSha: string,): Promise<string> {
  /**
   What `git` printed of the file at that commit.
   */
  const shown = await runProgram({
    file: 'git',
    args: [
      'show',
      `${beforeSha}:${KOTLIN_LINTER_VERSION_FILE}`,
    ],
    cwd: process.cwd(),
    captureStdout: true,
    discardStderr: true,
  },);
  try {
    if (shown.status !== 0)
      throw new Error(`git show ended with status ${String(shown.status,)}`,);
    return versionOfProperties(shown.stdout,);
  }
  catch (error) {
    sayOnStandardError(`::warning::Could not read the previous version; automatic publication is disabled. ${String(error,)}`,);
    return '';
  }
}

/**
 Reads the versions, decides and publishes the outputs.

 @throws {@link Error} When the version file cannot be read or holds no version

 @example
 ```ts
 await detect();
 ```
 */
async function detect(): Promise<void> {
  /**
   The version the checkout holds.
   */
  const current = versionOfProperties(await readFile(
    KOTLIN_LINTER_VERSION_FILE,
    'utf8',
  ),);
  /**
   The event that started the run.
   */
  const eventName = process.env
    .EVENT_NAME
    ?? '';
  /**
   The commit before a push.
   */
  const beforeSha = process.env
    .BEFORE_SHA
    ?? '';
  /**
   The version before the push, empty when there is none to compare with.
   */
  const previous = isComparablePush({
    eventName,
    beforeSha,
  },)
    ? await versionBefore(beforeSha,)
    : '';
  /**
   Whether this run publishes.
   */
  const shouldPublish = (eventName === 'workflow_dispatch')
    || ((previous !== '') && (previous !== current));
  say(`previous=${previous === '' ? '<unavailable>' : previous}`,);
  say(`current=${current}`,);
  say(`should-publish=${String(shouldPublish,)}`,);
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `should_publish=${String(shouldPublish,)}\nversion=${current}\n`,
  },);
}

await runStep(detect,);
