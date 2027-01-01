/**
 Reads the Android SDK `chromapm install` made, from what it declared in `.cache/chromapm.env.json`, for the daily
 update's NDK step and the music player's Android job steps.

 Imports only `github-actions-step-support.ts`, whose sources import only `node:` modules, so a step program can
 import it on the runner's own Node before any workspace dependency is installed.

 @module
 */

import {
  failWith,
  jsonAt,
  readJsonFile,
} from './github-actions-step-support.ts';

/**
 What `chromapm install` writes from the lock's `env` blocks, relative to the repository root.
 */
export const CHROMAPM_ENV_DECLARATION_PATH = '.cache/chromapm.env.json';

/**
 The Android SDK `chromapm install` made, from what it declared.

 @returns the SDK's folder

 @throws {@link StepExitError} With status 1 when the declaration names none

 @example
 ```ts
 await declaredAndroidSdk(); // '/home/me/.local/share/monochromatic-dev/toolchain/android-sdk/24.0'
 ```
 */
export async function declaredAndroidSdk(): Promise<string> {
  /**
   The value the declaration holds.
   */
  const value: unknown = jsonAt({
    value: await readJsonFile(CHROMAPM_ENV_DECLARATION_PATH,),
    keys: ['ANDROID_HOME',],
  },);
  if (((typeof value) !== 'string') || (value === '')) {
    failWith({
      message: `::error::${CHROMAPM_ENV_DECLARATION_PATH} names no ANDROID_HOME. Run chromapm install --frozen-lockfile first.`,
      status: 1,
    },);
  }
  return value;
}
