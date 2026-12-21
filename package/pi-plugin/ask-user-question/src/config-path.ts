/**
 Global configuration file for ask-user-question.
 The active profile can change after loading this module.

 @module
 */

import {
  piExtensionConfigPath,
  type PiLocation,
} from '@monochromatic-dev/agent-harness-shared-config-file/ts';

/**
 User-level editor preferences.
 */
const ASK_USER_QUESTION_CONFIG_FILENAME = 'pi-ask-user-question.json';

/**
 Resolve the extension file for this invocation.

 @param location - explicit home or environment for an isolated reader

 @returns configuration path beneath the active Pi agent directory

 @example
 ```ts
 const path = askUserQuestionConfigPath();
 ```
 */
export function askUserQuestionConfigPath(location: PiLocation = {},): string {
  return piExtensionConfigPath({
    ...location,
    fileName: ASK_USER_QUESTION_CONFIG_FILENAME,
  },);
}
