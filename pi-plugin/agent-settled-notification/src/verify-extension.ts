/**
 Verifies the built agent-settled notification extension at its package boundary.

 The extension half used to fake Pi's extension interface in this package's test
 fixtures; it now calls the shared runner, which records what the built factory
 registered and hands back the host it registered against. The delivery half
 keeps this package's own shape: the settlement handler is driven through an
 injected desktop boundary, so no case reaches the real notification service.

 The point this package's own fake answered before 2026-12-01 stays its answer: exactly one handler for
 `agent_settled`. The registration besides it is the one that holds Pi's quit for a notification under way.

 @module
 */

import { readFile, } from 'node:fs/promises';

import type {
  AgentSettledEvent,
  ExtensionAPI,
  ExtensionHandler,
} from '@earendil-works/pi-coding-agent';
import {
  createFakeExtensionHost,
  verifyBuiltExtension,
  type FakeExtensionHostOptions,
  type RegistrationOutcome,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';

import { lodgedImportsIn, } from './bundle-imports.ts';
import {
  createAgentSettledEvent,
  createExtensionContext,
} from './test-fixtures.ts';

//region Constants

/**
 What the built extension is, named by the answer and by every failure.
 */
const SUBJECT = 'agent-settled-notification extension';

/**
 URL of the built file Pi loads, as this package's own build wrote it.
 */
const BUILT_EXTENSION_URL = new URL(
  '../dist/final/node/index.mjs',
  import.meta.url,
).href;

/**
 The file that URL names, read as text so a specifier the bundle asks for at run time can be read out of it.
 */
const BUILT_EXTENSION_FILE = new URL(
  BUILT_EXTENSION_URL,
).pathname;

/**
 Pi lifecycle event a settled agent posts its notification on.
 */
const AGENT_SETTLED_EVENT = 'agent_settled';

/**
 Registrations the built extension must make, in the names a verification compares.
 */
const EXPECTED_REGISTRATIONS = [
  `event:${AGENT_SETTLED_EVENT}`,
  'event:session_shutdown',
] as const;

/**
 What the fake host is told about points no shared behaviour decides.

 This package's fake answered the settled-handler lookup with exactly one handler
 and no other member at all, so this value changes no assertion.
 */
const HOST_OPTIONS = {
  thinkingLevel: 'off',
} as const satisfies FakeExtensionHostOptions;

/**
 Title sent to the local desktop-notification service.
 */
const EXPECTED_TITLE = 'Pi agent finished';

/**
 Channel the notification is posted on, whose title the person reads in System Settings.
 */
const EXPECTED_CHANNEL = 'monochromatic-pi-agent-finished';

/**
 Working folder the verifier reports for the settled agent, so the payload must name it.
 */
const VERIFIED_AGENT_FOLDER = '/verification/settled-agent-folder';

//endregion Constants

//region Types

/**
 Lifecycle callback Pi registers for final agent settlement, as this verifier drives it.
 */
type AgentSettledHandler = ExtensionHandler<AgentSettledEvent>;

/**
 One notification observed at the injected desktop boundary.
 */
type ObservedNotification = {
  /**
   The bold line.
   */
  readonly title: string;

  /**
   Text under the title.
   */
  readonly body?: string;

  /**
   Kind of notification it is.
   */
  readonly channel?: {
    /**
     Name the desktop keeps the person's switches under.
     */
    readonly name: string;
  };
};

/**
 The export this package's build promises beside its factory, as the verification drives it.
 */
type SettledRegistrationModule = {
  /**
   Registration helper with an injectable delivery boundary.
   */
  readonly registerAgentSettledNotification: (
    registration: {
      readonly pi: ExtensionAPI;
      readonly deliver: (
        parts: { readonly notification: ObservedNotification },
      ) => Promise<void>;
    },
  ) => {
    /**
     Waits for the deliveries the registration started in the background.
     */
    readonly settled: () => Promise<void>;
  };
};

//endregion Types

//region The checks this package makes beside the runner

/**
 Refuses a bundle that asks for a package at run time, which Pi loads only where that package is beside it.

 @throws when the built bundle carries a run-time specifier

 @example
 ```ts
 await assertsNothingLodgedInBundle();
 ```
 */
async function assertsNothingLodgedInBundle(): Promise<void> {
  /**
   What the bundle asks for at run time and cannot answer from itself, which is what Pi fails to load.
   */
  const lodged = lodgedImportsIn({
    bundle: await readFile(
      BUILT_EXTENSION_FILE,
      'utf8',
    ),
  },);
  if (lodged.length > 0) {
    throw new Error(
      `the built bundle ${BUILT_EXTENSION_FILE} asks for ${lodged.join(', ')} at run time, so Pi loads it only where that package `
        + 'is beside it. A workspace package belongs inside the bundle: run `pnpm install --offline --frozen-lockfile` '
        + 'in the checkout, then build again.',
    );
  }
}

/**
 Narrows the imported module to the export the injected delivery boundary is built from.

 @param value - module namespace the runner imported

 @returns whether the module carries the injectable registration helper

 @example
 ```ts
 isSettledRegistrationModule(await import('../dist/final/node/index.mjs'));
 ```
 */
function isSettledRegistrationModule(
  value: unknown,
): value is SettledRegistrationModule {
  if ((value === null) || ((typeof value) !== 'object'))
    return false;
  return ('registerAgentSettledNotification' in value)
    && ((typeof value.registerAgentSettledNotification) === 'function');
}

/**
 Drives one settlement through an injected desktop boundary and checks what reached it.

 The factory's own registration is read first, for its count: `exactly-one` throws
 on a second handler, which is the duplicate this package refused on 2026-12-01.
 The handler driven below belongs to the registration that carries the injected
 boundary, because the factory's registration delivers through the real service.

 @param host - the fake host the built factory registered against

 @param module - module namespace the runner imported

 @throws when the registration is missing or duplicated, the hook waits for the desktop, or the payload is wrong

 @example
 ```ts
 await drivesTheDeliveryBoundary({ host, module, registrations: [] });
 ```
 */
async function drivesTheDeliveryBoundary(
  {
    host,
    module,
  }: RegistrationOutcome,
): Promise<void> {
  host.handlerFor<AgentSettledHandler>({
    event: AGENT_SETTLED_EVENT,
  },);

  if (!isSettledRegistrationModule(module,))
    throw new Error('built agent-settled-notification package has an unexpected export shape',);

  /**
   Host the registration carrying the injected delivery boundary registers against.
   */
  const deliveryHost = createFakeExtensionHost(HOST_OPTIONS,);
  /**
   Notifications observed at the desktop boundary.
   */
  const notifications: ObservedNotification[] = [];
  /**
   Registration whose background deliveries this verifier waits for.
   */
  const registration = module.registerAgentSettledNotification({
    pi: deliveryHost.api,
    deliver: function captureNotification(
      parts: { readonly notification: ObservedNotification },
    ): Promise<void> {
      notifications.push(parts.notification,);
      return Promise.resolve();
    },
  },);

  /**
   Built settled-event callback the injected registration answers, read the way this package's fake read it.
   */
  const handler = deliveryHost.handlerFor<AgentSettledHandler>({
    event: AGENT_SETTLED_EVENT,
  },);
  /**
   Value the settlement hook returned, which must not be a delivery promise.
   */
  const hookResult = handler(
    createAgentSettledEvent({ aborted: false, },),
    createExtensionContext({ cwd: VERIFIED_AGENT_FOLDER, },),
  );
  if (hookResult !== undefined)
    throw new Error('built settlement hook waited for the desktop instead of starting delivery in the background',);
  await registration.settled();

  /**
   Sole notification produced by one settled event.
   */
  const [notification,] = notifications;
  if (notifications.length !== 1)
    throw new Error(`expected one desktop notification, received ${notifications.length}`,);
  if (notification?.channel
    ?.name
    !== EXPECTED_CHANNEL)
    throw new Error(`expected the channel ${EXPECTED_CHANNEL}, received ${notification?.channel
      ?.name
      ?? '<none>'}`,);
  if (notification.title !== EXPECTED_TITLE)
    throw new Error(`expected notification title ${EXPECTED_TITLE}, received ${notification.title}`,);
  /**
   Body the extension sent, which must name the agent folder.
   */
  const sentBody = notification.body ?? '';
  if (!sentBody.includes(VERIFIED_AGENT_FOLDER))
    throw new Error(`expected the notification body to name ${VERIFIED_AGENT_FOLDER}, received ${sentBody === '' ? '<none>' : sentBody}`,);
}

//endregion The checks this package makes beside the runner

//region Verification

/**
 Verifies built extension registration and delivery behavior without touching the real desktop.

 @returns verification result text naming the registration and the notification this package drives

 @throws when the bundle lodges a specifier, the built export or the lifecycle registration is wrong, or the delivery payload is incorrect

 @example
 ```ts
 console.log(await verifyExtension());
 ```
 */
async function verifyExtension(): Promise<string> {
  await assertsNothingLodgedInBundle();

  /**
   What the runner proved about the built factory.
   */
  const { message, } = await verifyBuiltExtension({
    subject: SUBJECT,
    builtExtensionUrl: BUILT_EXTENSION_URL,
    expectedRegistrations: EXPECTED_REGISTRATIONS,
    // The built default extension registered the settled event and nothing else on 2026-12-01.
    unexpectedRegistrations: 'refused',
    // This verification sets no `HOME` and changes no working folder.
    processState: 'unchanged',
    host: HOST_OPTIONS,
    requires: ['registerAgentSettledNotification',],
    afterRegistration: drivesTheDeliveryBoundary,
  },);

  return `${message}; one notification on its channel naming the agent folder`;
}

//endregion Verification

console.log(await verifyExtension(),);
