/**
 Controls for the Gradle init script `mvm run-commit` writes on a machine it
 prepares for Gradle or Android work: the generated shell lines run in a
 throwaway home, as a machine booted from a prepared template runs them, and
 the file they wrote is read back.

 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  readToolchainPins,
  runCommitPreparationScriptOf,
} from '../dist/final/node/index.mjs';

/**
 Workspace root holding the lock the preparation script is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 Runs the Android and Gradle part of the preparation script in a throwaway home
 whose template already holds the locked SDK, so nothing is downloaded.

 @param gradleUserHome - folder below the throwaway home named as `GRADLE_USER_HOME`, or empty to leave it unset

 @param gradleHome - folder below the throwaway home where Gradle then looks

 @returns the init script the lines wrote

 @example
 ```ts
 const script = await initScriptWrittenBy({ gradleUserHome: '', gradleHome: '.gradle' });
 ```
 */
async function initScriptWrittenBy({
  gradleUserHome,
  gradleHome,
}: {
  readonly gradleUserHome: string;
  readonly gradleHome: string;
},): Promise<string> {
  await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-gradle-mirror-home-',),);
  const { androidDigest, pins, } = await readToolchainPins({ root: REPO_ROOT, },);
  const lines = await runCommitPreparationScriptOf({
    androidDigest,
    needsAndroidSdk: true,
    needsWorkspace: false,
    pins,
    root: REPO_ROOT,
  },);
  const marker = join(home.path, 'prepared-android-sdk',);
  await writeFile(marker, `${androidDigest}\n`,);
  const androidLines = lines
    .slice(lines.indexOf(`android_sdk_digest='${androidDigest}'`,),)
    .join('\n',)
    .replaceAll('/root/.mvm/prepared-android-sdk', marker,);
  execFileSync(
    'sh',
    ['-eu', '-c', androidLines,],
    {
      env: {
        HOME: home.path,
        PATH: process.env['PATH'],
        ...((gradleUserHome === '') ? {} : { GRADLE_USER_HOME: join(home.path, gradleUserHome,), }),
      },
      stdio: 'pipe',
    },
  );
  return await readFile(
    join(home.path, gradleHome, 'init.d', 'mvm-maven-central-mirror.init.gradle.kts',),
    'utf8',
  );
}

await describe({
  name: 'run-commit Gradle mirror of Maven Central',
  children: [
    it({
      name: 'writes the init script under the home on a machine whose template is already prepared',
      fn: async () => {
        const script = await initScriptWrittenBy({ gradleUserHome: '', gradleHome: '.gradle', },);
        expect(script,).toContain('uri("https://maven-central.storage-download.googleapis.com/maven2/")',);
        expect(script,).toContain('uri("https://repo.maven.apache.org/maven2/")',);
        expect(script,).toContain('setOf("repo.maven.apache.org", "repo1.maven.org")',);
      },
    },),
    it({
      name: 'writes the init script under GRADLE_USER_HOME when one is set',
      fn: async () => {
        const script = await initScriptWrittenBy({ gradleUserHome: 'gradle-user-home', gradleHome: 'gradle-user-home', },);
        expect(script,).toContain('uri("https://maven-central.storage-download.googleapis.com/maven2/")',);
      },
    },),
  ],
},);
