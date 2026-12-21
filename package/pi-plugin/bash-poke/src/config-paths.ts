/**
 Global configuration file for bash-poke.
 The active profile can change after loading this module.

 @module
 */

import {
  piExtensionConfigPath,
  type PiLocation,
} from '@monochromatic-dev/agent-harness-shared-config-file/ts';

import { CONFIG_FILE_NAME, } from './constants.ts';

/**
 Resolve the extension file for this invocation.

 @param location - explicit home or environment for an isolated reader

 @returns configuration path beneath the active Pi agent directory

 @example
 ```ts
 const path = configPathForHome();
 ```
 */
export function configPathForHome(location: PiLocation = {},): string {
  return piExtensionConfigPath({
    ...location,
    fileName: CONFIG_FILE_NAME,
  },);
}
