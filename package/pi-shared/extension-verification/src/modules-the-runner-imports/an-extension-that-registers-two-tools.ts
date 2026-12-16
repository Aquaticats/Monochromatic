/**
 A built extension module the runner's own tests import when a registration must
 be one its verification did not expect.

 @module
 */

import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';

/**
 Registers two tools, one of which a verification may refuse.

 @param api - the extension interface Pi hands a factory

 @example
 ```ts
 default(api);
 ```
 */
export default function registersTwoTools(api: ExtensionAPI,): void {
  for (const name of [
    'fixture_tool',
    'fixture_extra_tool',
  ]) {
    api.registerTool({
      name,
      label: name,
      description: 'A tool the runner tests register.',
      parameters: {
        type: 'object',
        properties: {},
      },
      execute: neverCalled,
    },);
  }
}

/**
 Refuses a call, because a verification registers a tool and never runs it.

 @example
 ```ts
 api.registerTool({ ...tool, execute: neverCalled });
 ```
 */
function neverCalled(): Promise<never> {
  return Promise.reject(new Error('a verification never calls a registered tool',),);
}
