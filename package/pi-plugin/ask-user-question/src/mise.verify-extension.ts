/**
 Verifies the built ask-user-question extension: its one model tool, its one
 lifecycle event, and the detached answer helper beside the built module.

 The extension half used to fake Pi's extension interface in this file; it now
 calls the shared runner, which records what the built factory registered, and
 reads the tool it registered back out of the host. The helper artifact is not a
 registration, so its check stays here, beside the runner call.

 @module
 */

import { access, } from 'node:fs/promises';

import {
  type RegistrationOutcome,
  verifyBuiltExtension,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

//region Constants

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 URL of the built helper launched in a detached terminal.
 */
const BUILT_HELPER_URL = new URL(
  '../dist/final/node/answer-helper.mjs',
  import.meta.url,
);

/**
 Expected model-facing tool identity.
 */
const EXPECTED_TOOL_NAME = 'ask_user_question';

/**
 Registrations the built extension must make: its one model tool and its one
 lifecycle event.
 */
const EXPECTED_REGISTRATIONS = [
  `tool:${EXPECTED_TOOL_NAME}`,
  'event:session_shutdown',
] as const;

//endregion Constants

//region Types

/**
 Tool metadata this verification reads out of the host's recording.
 */
type RegisteredTool = {
  readonly name: string;
  readonly executionMode?: string;
  readonly parameters: {
    readonly properties?: Readonly<Record<string, unknown>>;
  };
};

//endregion Types

//region Guards

/**
 Narrows the host's recorded tool to the metadata this verification asserts.

 The host keeps the definition Pi was given and reads only its name, so the
 parameter schema arrives as `unknown` and is narrowed here.

 @param value - recorded tool candidate

 @returns whether the required metadata exists

 @example
 ```ts
 isRegisteredTool({ name: 'ask_user_question', parameters: { properties: { question: {} } } });
 ```
 */
function isRegisteredTool(value: unknown,): value is RegisteredTool {
  if (value === null)
    return false;
  if ((typeof value) !== 'object')
    return false;
  return ('name' in value)
    && ((typeof value.name) === 'string')
    && ('parameters' in value)
    && (value.parameters !== null)
    && ((typeof value.parameters) === 'object');
}

//endregion Guards

//region The registered inventory check

/**
 Asserts the tool and the lifecycle handler the built extension registered.

 A second handler on `session_shutdown` adds another `event:session_shutdown` to
 the registration list, which the expected list already names, so the comparison
 cannot see it; the count read here is what notices.

 @param host - the fake host the built extension registered against

 @throws when the tool's registration differs from the contract, or when the
 extension registers another lifecycle event

 @example
 ```ts
 // the runner calls it with the outcome of the registration it recorded
 afterRegistration: assertsTheRegisteredInventory;
 ```
 */
function assertsTheRegisteredInventory(
  {
    host,
  }: RegistrationOutcome,
): Promise<void> {
  /**
   Tools the built extension registered, in registration order.
   */
  const tools = host.tools();
  if (tools.length !== 1)
    throw new Error(`Expected one registered tool, received ${String(tools.length,)}`,);
  /**
   Sole registered tool.
   */
  const [tool,] = tools;
  if (tool === undefined)
    throw new Error('Built extension did not register tool.',);
  if (!isRegisteredTool(tool,))
    throw new Error('Built extension registered malformed tool.',);
  if (tool.name !== EXPECTED_TOOL_NAME)
    throw new Error(`Expected ${EXPECTED_TOOL_NAME}, received ${tool.name}`,);
  if (tool.executionMode !== 'sequential')
    throw new Error('Ask-user tool must execute sequentially.',);
  if (tool.parameters
    .properties
    ?.question
    === undefined)
    throw new Error('Ask-user tool schema must expose question string.',);
  /**
   Handlers the built extension registered for `session_shutdown`.
   */
  const shutdownHandlers = host.handlersFor('session_shutdown',);
  if (shutdownHandlers.length !== 1)
    throw new Error('Built extension must register only session_shutdown cleanup.',);
  // The runner awaits this check; the work itself is synchronous.
  return Promise.resolve();
}

//endregion The registered inventory check

//region Verification

await access(BUILT_HELPER_URL,);

/**
 What the extension half proved.
 */
const { message, } = await verifyBuiltExtension({
  subject: 'ask-user-question extension',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  expectedRegistrations: EXPECTED_REGISTRATIONS,
  // This package's fake kept every tool definition whole and refused an event it
  // had not listed; the expected list above names both, so anything else is
  // refused by the same comparison.
  unexpectedRegistrations: 'refused',
  // This package's fake set no `HOME` and changed no working folder.
  processState: 'unchanged',
  host: {
    // The built extension calls neither `getThinkingLevel()` nor
    // `registerProvider()`; the host still requires each point to be stated,
    // and these are the values this package's own fake answered.
    recordsProviderAs: 'name-or-provider-id',
    thinkingLevel: 'off',
  },
  afterRegistration: assertsTheRegisteredInventory,
},);

console.log(
  `${message}; sequential question tool with a question parameter, and the detached helper artifact`,
);

//endregion Verification
