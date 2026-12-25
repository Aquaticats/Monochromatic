#!/usr/bin/env node

/**
 Installs the JDK `chromapm.lock.json` records, for the later steps of a workflow job.

 The lock's `tools.java` row pins the Temurin release and the vendor archives with their SHA-256
 (`doc/decision/chromapm-adoption.md`). The archive is fetched and checked into `RUNNER_TEMP`, unpacked there, and handed
 to the job through `GITHUB_ENV` (`JAVA_HOME`) and `GITHUB_PATH`. It replaces the setup-java action, which would need an
 allow-list entry. Imports only `node:` modules and sibling files that do, because a step runs before any workspace
 dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/jdk-setup.ts
 ```
 */

import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendToRunnerFile,
  failWith,
  jsonAt,
  rawJsonTextOrEmpty,
  readJsonFile,
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  checkSha256,
  download,
} from './repo-tools-setup-release-archive.ts';

/**
 The lock platform of each runner the JDK is installed on, by `${RUNNER_OS}-${RUNNER_ARCH}`.
 */
const LOCK_PLATFORMS: Readonly<Record<string, string>> = {
  'Linux-X64': 'linux-x64',
  'Linux-ARM64': 'linux-arm64',
};

/**
 One field of the JDK archive row of a platform.

 @param lock - Parsed `chromapm.lock.json`

 @param platform - Lock platform, such as `linux-x64`

 @param field - Field of the artifact row

 @returns The field's text, or nothing when the row does not hold it

 @example
 ```ts
 const url = artifactField({ lock, platform: 'linux-x64', field: 'url', },);
 ```
 */
function artifactField(
  {
    lock,
    platform,
    field,
  }: {
    readonly lock: unknown;
    readonly platform: string;
    readonly field: string;
  },
): string {
  return rawJsonTextOrEmpty(jsonAt({
    value: lock,
    keys: [
      'tools',
      'java',
      'artifacts',
      platform,
      field,
    ],
  },),);
}

/**
 Runs the whole step.

 @throws {@link StepExitError} With status 1 when the lock has no usable row or the runner is not supported, or with the
 status of the failing download, checksum or unpacking

 @example
 ```ts
 await installLockedJdk();
 ```
 */
async function installLockedJdk(): Promise<void> {
  /**
   The parsed lock.
   */
  const lock = await readJsonFile('chromapm.lock.json',);
  /**
   The JDK release the lock records.
   */
  const version = rawJsonTextOrEmpty(jsonAt({
    value: lock,
    keys: [
      'tools',
      'java',
      'version',
    ],
  },),);
  if (version === '') {
    failWith({
      message: '::error::No Java version in chromapm.lock.json.',
      status: 1,
    },);
  }
  /**
   The runner as the lock platforms name it.
   */
  const runner = `${requiredEnvironment('RUNNER_OS',)}-${requiredEnvironment('RUNNER_ARCH',)}`;
  /**
   The lock platform of this runner.
   */
  const platform = LOCK_PLATFORMS[runner];
  if (platform === undefined) {
    sayOnStandardError(`unsupported runner ${runner}`,);
    throw new StepExitError(1,);
  }
  /**
   Address of the archive for this platform.
   */
  const url = artifactField({
    lock,
    platform,
    field: 'url',
  },);
  /**
   SHA-256 of that archive.
   */
  const sha256 = artifactField({
    lock,
    platform,
    field: 'sha256',
  },);
  if ((url === '') || (sha256 === '')) {
    failWith({
      message: `::error::chromapm.lock.json has no JDK url and sha256 for ${platform}.`,
      status: 1,
    },);
  }
  /**
   `RUNNER_TEMP`, which holds the archive and the unpacked JDK.
   */
  const temporary = requiredEnvironment('RUNNER_TEMP',);
  /**
   Folder the JDK is unpacked into.
   */
  const installDirectory = `${temporary}/${version}`;
  /**
   The downloaded archive.
   */
  const archive = `${temporary}/jdk.tar.gz`;
  await mkdir(
    installDirectory,
    { recursive: true, },
  );
  await download({
    url,
    output: archive,
  },);
  await checkSha256({
    lines: [`${sha256}  ${archive}`,],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      archive,
      '--directory',
      installDirectory,
      '--strip-components=1',
    ],
    cwd: process.cwd(),
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: `JAVA_HOME=${installDirectory}\n`,
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_PATH',
    text: `${installDirectory}/bin\n`,
  },);
  await runProgramOrEnd({
    file: join(
      installDirectory,
      'bin',
      'java',
    ),
    args: ['-version',],
    cwd: process.cwd(),
  },);
}

await runStep(installLockedJdk,);
