/**
 Controls for the Gradle init script `mvm run-commit` writes on a machine it
 prepares for Gradle or Android work: the generated shell lines run in a
 throwaway home, as a machine booted from a prepared template runs them, and
 the file they wrote is read back.

 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readdir,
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
 The switch script of the workspace package, which the machine is to hold byte for byte.
 */
const SHARED_SCRIPT = await readFile(
  join(REPO_ROOT, 'package', 'gradle', 'switch-library-sites', 'switch-library-sites.gradle.kts',),
  'utf8',
);

/**
 Runs the Android and Gradle part of the preparation script in a throwaway home
 whose template already holds the locked SDK, so nothing is downloaded, and the
 init script an earlier release wrote.

 @param gradleUserHome - folder below the throwaway home named as `GRADLE_USER_HOME`, or empty to leave it unset

 @param gradleHome - folder below the throwaway home where Gradle then looks

 @returns the names in `init.d` afterwards, and the text of the switch script there

 @example
 ```ts
 const { names } = await initFolderAfterPreparation({ gradleUserHome: '', gradleHome: '.gradle' });
 ```
 */
async function initFolderAfterPreparation({
  gradleUserHome,
  gradleHome,
}: {
  readonly gradleUserHome: string;
  readonly gradleHome: string;
},): Promise<{
  readonly names: readonly string[];
  readonly script: string;
}> {
  await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-gradle-mirror-home-',),);
  const initFolder = join(home.path, gradleHome, 'init.d',);
  await mkdir(initFolder, { recursive: true, },);
  await writeFile(join(initFolder, 'mvm-maven-central-mirror.init.gradle.kts',), '// an earlier release wrote this\n',);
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
        PATH: process.env.PATH,
        ...((gradleUserHome === '') ? {} : { GRADLE_USER_HOME: join(home.path, gradleUserHome,), }),
      },
      stdio: 'pipe',
    },
  );
  return {
    names: await readdir(initFolder,),
    script: await readFile(join(initFolder, 'switch-library-sites.init.gradle.kts',), 'utf8',),
  };
}

await describe({
  name: 'run-commit Gradle switch of library sites',
  children: [
    it({
      name: 'writes the shared switch script under the home on a machine whose template is already prepared',
      fn: async () => {
        const { script, } = await initFolderAfterPreparation({ gradleUserHome: '', gradleHome: '.gradle', },);
        expect(script,).toBe(SHARED_SCRIPT,);
      },
    },),
    it({
      name: 'writes the shared switch script under GRADLE_USER_HOME when one is set',
      fn: async () => {
        const { script, } = await initFolderAfterPreparation({
          gradleUserHome: 'gradle-user-home',
          gradleHome: 'gradle-user-home',
        },);
        expect(script,).toBe(SHARED_SCRIPT,);
      },
    },),
    it({
      name: 'removes the init script an earlier release left in a kept template',
      fn: async () => {
        const { names, } = await initFolderAfterPreparation({ gradleUserHome: '', gradleHome: '.gradle', },);
        expect(names,).toEqual(['switch-library-sites.init.gradle.kts',],);
      },
    },),
  ],
},);
