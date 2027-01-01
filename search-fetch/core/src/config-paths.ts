/**
 Global configuration files for the search clients.
 The active profile can change after loading this module.

 @module
 */

import {
  piExtensionConfigPath,
  type PiLocation,
} from '@monochromatic-dev/agent-harness-shared-config-file/ts';

import {
  PI_SEARCH_FETCH_CONFIG_FILE,
  LEGACY_PI_LINKUP_CONFIG_FILE,
} from './config-constants.ts';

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
    fileName: PI_SEARCH_FETCH_CONFIG_FILE,
  },);
}

/**
 Resolve the legacy Linkup file for this invocation.

 @param location - explicit home or environment for an isolated reader

 @returns configuration path beneath the active Pi agent directory

 @example
 ```ts
 const path = legacyConfigPathForHome();
 ```
 */
export function legacyConfigPathForHome(location: PiLocation = {},): string {
  return piExtensionConfigPath({
    ...location,
    fileName: LEGACY_PI_LINKUP_CONFIG_FILE,
  },);
}
