/**
 Entry of one Windows dev-tools base bake: resolves the host and base folder,
 clears an older failure record, and records the reason when the bake fails.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { hostRootFolder, } from '../hosts/host-files.ts';
import { baseFolderOf, } from './base-image-facts.ts';
import {
  ignoreLine,
  oneHyperVHost,
} from './base-image-bake-on-host-helpers.ts';
import { bakeWindowsBaseDevToolsOnHost, } from './windows-base-dev-tools-bake.ts';
import {
  clearWindowsBaseBakeFailure,
  writeWindowsBaseBakeFailure,
} from './windows-base-bake-failure.ts';

export { WINDOWS_TOOLS_INSTALL_TIMEOUT_MS, } from './windows-base-dev-tools-bake-constants.ts';

//region Baking

/**
 Bakes one Windows dev-tools base disk on a Hyper-V host over the newest whole
 plain Windows base, renewing the plain base first only when none stands, it is
 older than the renewal age, or its evaluation clock ran out.

 @param alias - SSH alias of the host, or omitted for the one hyper-v host

 @param now - moment the new base is named for, defaulting to the clock

 @param onLine - one-line progress sink

 @param root - folder holding the lock file, the environment's when absent

 @returns final base path on the host

 @throws Error when no lock file stands, the plain base cannot be made, or the bake fails

 @example
 ```ts
 const path = await bakeWindowsBaseDevTools({ alias: 'x13-win', onLine: console.log });
 ```
 */
export async function bakeWindowsBaseDevTools({
  alias: givenAlias,
  now = Date.now(),
  onLine = ignoreLine,
  root: givenRoot,
}: {
  readonly alias?: string;
  readonly now?: number;
  readonly onLine?: (line: string,) => void;
  readonly root?: string;
} = {},): Promise<string> {
  /**
   Moment the bake began.
   */
  const startedAt = Date.now();
  /**
   Host alias to use.
   */
  const alias = givenAlias ?? await oneHyperVHost();
  /**
   Root folder mvm keeps its files in.
   */
  const root = hostRootFolder('windows',);
  /**
   Base folder on the host.
   */
  const folder = baseFolderOf(root,);
  await clearWindowsBaseBakeFailure({
    alias,
    folder,
    onLine,
  },);
  try {
    return await bakeWindowsBaseDevToolsOnHost({
      alias,
      folder,
      now,
      onLine,
      ...((givenRoot === undefined) ? {} : { root: givenRoot, }),
      startedAt,
    },);
  }
  catch (error: unknown) {
    await writeWindowsBaseBakeFailure({
      alias,
      folder,
      onLine,
      reason: caughtValueText(error,),
    },);
    throw error;
  }
}

//endregion Baking
