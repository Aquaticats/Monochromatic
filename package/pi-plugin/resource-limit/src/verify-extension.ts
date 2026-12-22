/**
 Verify the distribution exposes only the fixed Bash replacement and the
 event handlers that guard user commands and managed process configuration.
 */

import { verifyBuiltExtension, } from '@monochromatic-dev/pi-shared-extension-verification/ts';

/**
 Permission to adjust resource ceilings is never part of the model interface.
 */
const { message, } = await verifyBuiltExtension({
  subject: 'pi-resource-limit extension',
  builtExtensionUrl: new URL(
    '../dist/final/node/index.mjs',
    import.meta.url,
  ).href,
  expectedRegistrations: [
    'tool:bash',
    'event:user_bash',
    'event:session_start',
    'event:tool_call',
    'event:tool_result',
    'event:session_shutdown',
  ],
  requires: [
    'commandOperations',
    'activeProcessAdapter',
    'piIdentity',
    'installSettings',
    'rollbackSettings',
  ],
  unexpectedRegistrations: 'refused',
  processState: 'unchanged',
  host: { thinkingLevel: 'off', },
},);

console.log(message,);
