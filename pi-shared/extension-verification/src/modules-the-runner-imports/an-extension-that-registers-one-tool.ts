/**
 A built extension module the runner's own tests import: a factory that registers
 one tool, and a named helper beside it, the way `goal` and
 `agent-settled-notification` export helpers their verifications drive.

 @module
 */

import type { ExtensionAPI, } from '@earendil-works/pi-coding-agent';

/**
 Name the one tool this fixture registers.
 */
export const FIXTURE_TOOL_NAME = 'fixture_tool';

/**
 Answers a value, so the runner's own test can require a named export.

 @param value - the value to answer with

 @returns the value it was given

 @example
 ```ts
 FIXTURE_HELPER('a value');
 ```
 */
export function FIXTURE_HELPER<TValue>(value: TValue,): TValue {
  return value;
}

/**
 Registers one tool, as a built extension's factory does.

 @param api - the extension interface Pi hands a factory

 @example
 ```ts
 default(api);
 ```
 */
export default function registersOneTool(api: ExtensionAPI,): void {
  api.registerTool({
    name: FIXTURE_TOOL_NAME,
    label: 'Fixture tool',
    description: 'A tool the runner tests register.',
    parameters: {
      type: 'object',
      properties: {},
    },
    execute: neverCalled,
  },);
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
