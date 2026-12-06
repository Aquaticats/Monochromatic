/**
 Verifies repository-owned goal extension at built-artifact registration boundary.

 The extension half used to fake Pi's extension interface in this file; it now
 calls the shared runner, which records what the built factory registered, and
 counts the handlers the extension registered for each lifecycle event.

 The registration list is its command, its two human-only entry renderers, and
 one event name per entry of the handler-count table. Nothing else is a
 registration this verification expects, so a tool, a forbidden `tool_call`
 blocker, or an event the table does not name fails the comparison. A second
 handler on a counted event adds no new registration name, so the per-event
 counts are read from the host beside the comparison.

 @module
 */

import {
  type ExtensionEventName,
  type RegistrationOutcome,
  verifyBuiltExtension,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

//region Contracts

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 Export the goal default factory's module promises consumers and verifiers.
 */
const REQUIRED_EXPORTS = [
  'parseGoalCommand',
  'registerGoalSettlementReview',
  'registerGoalLifecycle',
] as const;

/**
 Exact lifecycle handler counts installed by goal default factory.
 */
const EXPECTED_EVENT_HANDLER_COUNTS: ReadonlyMap<ExtensionEventName, number> = new Map<ExtensionEventName, number>([
  [
    'agent_end',
    1,
  ],
  [
    'agent_settled',
    1,
  ],
  [
    'before_agent_start',
    1,
  ],
  [
    'message_end',
    1,
  ],
  [
    'session_compact',
    1,
  ],
  [
    'session_shutdown',
    1,
  ],
  [
    'session_start',
    1,
  ],
  [
    'session_tree',
    1,
  ],
  [
    'tool_result',
    1,
  ],
],);

/**
 Registrations the built extension must make: its command, its two human-only
 entry renderers, and the event name of every counted handler.
 */
const EXPECTED_REGISTRATIONS: readonly string[] = [
  'command:goal',
  'entry-renderer:goal:completion',
  'entry-renderer:goal:review-unavailable',
  ...[...EXPECTED_EVENT_HANDLER_COUNTS.keys(),].map(function asAnEventRegistration(event,) {
    return `event:${event}`;
  },),
];

//endregion Contracts

//region The per-event count check

/**
 Refuses a counted event that carries another number of handlers.

 A second handler on a counted event adds another `event:<name>` to the
 registration list, which the expected list already names, so the comparison
 cannot see it; this check is what notices.

 @param host - the fake host the built extension registered against

 @throws when a counted event carries another number of handlers

 @example
 ```ts
 // the runner calls it with the outcome of the registration it recorded
 afterRegistration: countsEachEventsHandler;
 ```
 */
function countsEachEventsHandler(
  {
    host,
  }: RegistrationOutcome,
): Promise<void> {
  for (const [
    event,
    expectedCount,
  ] of EXPECTED_EVENT_HANDLER_COUNTS) {
    /**
     Handlers the built extension registered for this event.
     */
    const actualCount = host.handlersFor(event,)
      .length;
    if (actualCount !== expectedCount)
      throw new Error(`unexpected ${event} handler count: expected ${expectedCount}, received ${actualCount}`,);
  }
  // The runner awaits this check; the work itself is synchronous.
  return Promise.resolve();
}

//endregion The per-event count check

//region Verification

/**
 What the verification proved.
 */
const { message, } = await verifyBuiltExtension({
  subject: 'pi-goal built extension',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  expectedRegistrations: EXPECTED_REGISTRATIONS,
  requires: REQUIRED_EXPORTS,
  // This package's fake refused an event it had not listed, and its expected
  // inventory names no tool and no `tool_call` event, so both are refused here
  // by the same comparison.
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
  afterRegistration: countsEachEventsHandler,
},);

console.log(`${message}; one handler per counted event`,);

//endregion Verification
