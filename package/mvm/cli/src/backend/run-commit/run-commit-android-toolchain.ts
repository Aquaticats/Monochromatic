/**
 The environment lines `mvm run-commit` embeds after the recipe installs the
 JDK and Android SDK for a command that needs them, and the Gradle init script
 the repository's builds read.

 @module
 */

import {
  androidEnvironmentLinesOf,
  type DevToolsAndroidPins,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-android.ts';
import type { DevToolsRecipeNeed, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import { gradleMirrorLinesOf, } from './run-commit-gradle-mirror.ts';

//region Lines

/**
 The shell lines that export the installed JDK and Android SDK and write the
 Gradle switch of library sites.

 @param needs - recipe need groups the image was asked for

 @param pins - Java and Android pins from the lock

 @returns the shell lines, in order

 @example
 ```ts
 await androidToolchainLinesOf({ needs: ['android'], pins });
 ```
 */
export async function androidToolchainLinesOf({
  needs,
  pins,
}: {
  readonly needs: readonly DevToolsRecipeNeed[];
  readonly pins: DevToolsAndroidPins;
},): Promise<readonly string[]> {
  /**
   Environment export lines for the JDK and Android SDK the recipe installed.
   */
  const environment = androidEnvironmentLinesOf({
    needs,
    pins,
  },);
  if (environment.length === 0)
    return [];
  return [
    ...environment,
    ...await gradleMirrorLinesOf(),
  ];
}

//endregion Lines
