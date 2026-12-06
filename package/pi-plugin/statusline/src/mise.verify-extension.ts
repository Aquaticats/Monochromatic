/**
 Verifies built pi-statusline extension registration and footer warning behavior.

 The extension half used to fake Pi's extension interface in this package's test
 harness; it now calls the shared runner, which records what the built factory
 registered and hands back the host it registered against. The footer half keeps
 this package's own shape: `Date.now` frozen at one instant, the provider headers
 that instant produces, and the warning the handler writes for them.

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
  createAfterProviderResponseEvent,
  createExtensionContext,
  type AfterProviderResponseHandler,
} from './test-fixtures.ts';

//region Constants

/**
 What the built extension is, named by the answer and by every failure.
 */
const SUBJECT = 'pi-statusline extension';

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 Provider response event this extension registers a handler for.
 */
const AFTER_PROVIDER_RESPONSE_EVENT = 'after_provider_response';

/**
 Session-start event this extension registers a handler for.
 */
const SESSION_START_EVENT = 'session_start';

/**
 Session-shutdown event this extension registers a handler for.
 */
const SESSION_SHUTDOWN_EVENT = 'session_shutdown';

/**
 Registrations the built extension must make, in the names a verification compares:
 every registration it makes, in the order it makes them.
 */
const EXPECTED_REGISTRATIONS = [
  `event:${SESSION_START_EVENT}`,
  `event:${SESSION_SHUTDOWN_EVENT}`,
  `event:${AFTER_PROVIDER_RESPONSE_EVENT}`,
] as const;

/**
 Status key owned by built extension.
 */
const EXPECTED_STATUS_KEY = 'pi-statusline.usage';

/**
 Footer warning the projected-overflow headers must produce.
 */
const EXPECTED_STATUS_TEXT = 'anthropic tokens <error>60% left →120%</error> (40s)';

/**
 Verification clock used for deterministic reset formatting.
 */
const NOW_MS = Date.parse('2026-06-01T12:00:00Z',);

/**
 Milliseconds in forty seconds for projected-overflow fixture.
 */
const FORTY_SECONDS_MS = 40_000;

/**
 What the fake host is told about points no shared behaviour decides.

 This package's fake answered the thinking level with `'off'`, and this
 verification reads no thinking level.
 */
const HOST_OPTIONS = {
  thinkingLevel: 'off',
} as const satisfies FakeExtensionHostOptions;

//endregion Constants

//region Types

/**
 Date.now restore handle.
 */
type DateNowRestore = {
  /**
   Restores original Date.now implementation.
   */
  readonly [Symbol.dispose]: () => void;
};

//endregion Types

//region Helpers

/**
 Freezes Date.now for deterministic built-extension verification.

 @param nowMs - timestamp returned by Date.now

 @returns restore handle used by `using`

 @example
 ```ts
 using frozen = freezeDateNow(Date.now());
 ```
 */
function freezeDateNow(nowMs: number,): DateNowRestore {
  /**
   Original Date.now implementation restored after verification.
   */
  const originalDateNow = Date.now;
  Date.now = function now(): number {
    return nowMs;
  };

  return {
    [Symbol.dispose]: function restoreDateNow(): void {
      Date.now = originalDateNow;
    },
  };
}

/**
 Creates Anthropic token rate-limit headers for verification.

 @returns deterministic projected-overflow token header group

 @example
 ```ts
 const headers = verificationHeaders();
 ```
 */
function verificationHeaders(): Record<string, string> {
  return {
    'anthropic-ratelimit-tokens-limit': '100',
    'anthropic-ratelimit-tokens-remaining': '60',
    'anthropic-ratelimit-tokens-reset': new Date(NOW_MS + FORTY_SECONDS_MS,).toISOString(),
  };
}

//endregion Helpers

//region Verification

/**
 Drives the provider response handler the built extension registered and checks the footer it writes.

 @param host - the fake host the built factory registered against

 @throws when the footer the handler writes is not the warning these headers produce

 @example
 ```ts
 await assertsTheFooter({ host, module, registrations: [] });
 ```
 */
async function assertsTheFooter(
  {
    host,
  }: RegistrationOutcome,
): Promise<void> {
  /**
   Captured provider response handler, read the way this package's fake read it.
   */
  const handler = host.handlerFor<AfterProviderResponseHandler>({
    event: AFTER_PROVIDER_RESPONSE_EVENT,
  },);
  /**
   Fake context capturing footer status writes.
   */
  const {
    ctx,
    statuses,
  } = createExtensionContext();

  await handler(
    createAfterProviderResponseEvent(verificationHeaders(),),
    ctx,
  );

  /**
   Captured footer status text.
   */
  const status = statuses.get(EXPECTED_STATUS_KEY,);
  if (status !== EXPECTED_STATUS_TEXT) {
    throw new Error(
      `unexpected pi-statusline status: ${String(status,)}`,
    );
  }
}

/**
 Verifies built pi-statusline extension registers and renders usage warning status.

 @returns verification result text naming the registration and the footer this package checks

 @throws when the built module is not an extension, a registration is missing, the
 extension registers one the list does not name, or the handler writes another
 footer

 @example
 ```ts
 console.log(await verifyExtension());
 ```
 */
async function verifyExtension(): Promise<string> {
  /**
   Date.now restore handle scoped to this verification run.
   */
  using frozenDateNow = freezeDateNow(NOW_MS,);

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
    // This verification sets no `HOME` and changes no working folder; the clock
    // it freezes is restored by this function's own disposal.
    processState: 'unchanged',
    host: HOST_OPTIONS,
    afterRegistration: assertsTheFooter,
  },);

  return `${message}; ${EXPECTED_STATUS_TEXT}`;
}

//endregion Verification

console.log(await verifyExtension(),);
