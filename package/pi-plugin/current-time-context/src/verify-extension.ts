/**
 Verifies built current-time-context extension registration and message shape.

 The extension half used to fake Pi's extension interface in this package's test
 harness; it now calls the shared runner, which records what the built factory
 registered and hands back the host it registered against. The message half keeps
 this package's own shape: the `before_agent_start` handler is driven with this
 package's events and context, and the message it returns is checked against
 {@link isTimeContextContent}.

 The point this package's own fake answered before 2026-12-01 stays its answer:
 the first handler registered for an event is the one it drives.

 @module
 */

import {
  verifyBuiltExtension,
  type FakeExtensionHostOptions,
  type RegistrationOutcome,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

import {
  createBeforeAgentStartEvent,
  createExtensionContext,
  type BeforeAgentStartHandler,
} from './test-support.ts';
import { isTimeContextContent, } from './time-context-shape.ts';

//region Constants

/**
 What the built extension is, named by the answer and by every failure.
 */
const SUBJECT = 'current-time-context extension';

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 `before_agent_start` event this extension registers a handler for.
 */
const BEFORE_AGENT_START_EVENT = 'before_agent_start';

/**
 Registrations the built extension must make, in the names a verification compares.
 */
const EXPECTED_REGISTRATIONS = [`event:${BEFORE_AGENT_START_EVENT}`,] as const;

/**
 Expected custom message type emitted by the extension.
 */
const EXPECTED_CUSTOM_TYPE = 'current-time-context';

/**
 What the fake host is told about points no shared behaviour decides.

 This package's fake answered the thinking level with `'off'`, and this
 verification reads no thinking level.
 */
const HOST_OPTIONS = {
  thinkingLevel: 'off',
} as const satisfies FakeExtensionHostOptions;

//endregion Constants

//region Verification

/**
 Drives the `before_agent_start` handler the built extension registered and checks the message it returns.

 @param host - the fake host the built factory registered against

 @throws when the handler answers no message, another custom type, content of another shape, or a visible message

 @example
 ```ts
 await assertsTheMessage({ host, module, registrations: [] });
 ```
 */
async function assertsTheMessage(
  {
    host,
  }: RegistrationOutcome,
): Promise<void> {
  /**
   Captured before-agent-start handler, read the way this package's fake read it.
   */
  const handler = host.handlerFor<BeforeAgentStartHandler>({
    event: BEFORE_AGENT_START_EVENT,
  },);

  /**
   Handler result emitted by the built extension.
   */
  const result = await handler(
    createBeforeAgentStartEvent(),
    createExtensionContext(),
  );
  if (result === undefined)
    throw new Error('before_agent_start handler returned no result',);

  /**
   Custom message returned by the extension.
   */
  const { message, } = result;
  if (message === undefined)
    throw new Error('current-time-context handler returned no message',);
  if (message.customType
    !== EXPECTED_CUSTOM_TYPE) {
    throw new Error(
      `unexpected custom type: ${message.customType}`,
    );
  }
  if ((typeof message.content) !== 'string')
    throw new Error('current-time-context content was not a string',);
  if (!isTimeContextContent(message.content,)) {
    throw new Error(
      `current-time-context content had unexpected shape: ${message.content}`,
    );
  }
  if (!Object.is(
    message.display,
    false,
  )) {
    throw new Error('current-time-context message was not hidden',);
  }
}

/**
 Verifies the built extension registers `before_agent_start` and emits hidden time context.

 @returns verification result text naming the registration and the message this package checks

 @throws when the built module is not an extension, a registration is missing,
 the extension registers one the list does not name, or the message fails a check

 @example
 ```ts
 console.log(await verifyExtension());
 ```
 */
async function verifyExtension(): Promise<string> {
  /**
   What the runner proved about the built factory.
   */
  const { message, } = await verifyBuiltExtension({
    subject: SUBJECT,
    builtExtensionUrl: BUILT_EXTENSION_URL,
    expectedRegistrations: EXPECTED_REGISTRATIONS,
    // The list names every registration the built extension makes, so a name
    // nobody reviewed and a second handler on a listed event are both refused.
    unexpectedRegistrations: 'refused',
    // This verification sets no `HOME` and changes no working folder.
    processState: 'unchanged',
    host: HOST_OPTIONS,
    afterRegistration: assertsTheMessage,
  },);

  return `${message}; hidden <time>HH:MM</time> message`;
}

//endregion Verification

console.log(await verifyExtension(),);
