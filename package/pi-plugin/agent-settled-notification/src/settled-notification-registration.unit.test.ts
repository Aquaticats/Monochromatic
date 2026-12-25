/**
 Tests for the settled-agent notification registration.

 The delivery boundary is injected everywhere, so no case reaches a desktop, and every case is about what Pi's
 settlement and quit hooks do and do not wait for.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  createFakeExtensionHost,
  type FakeExtensionHostOptions,
} from '@monochromatic-dev/pi-shared-extension-verification/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import agentSettledNotification, {
  DesktopNotificationError,
  registerAgentSettledNotification,
  settledNotification,
  type AgentSettledNotificationRegistration,
  type DesktopNotification,
  type DesktopNotificationFailure,
  type SettledNotificationDeliverer,
} from '../dist/final/node/index.mjs';
import {
  createAgentSettledEvent,
  createExtensionContext,
  createRecordingLogger,
  createSessionShutdownEvent,
  type AgentSettledHandler,
  type SessionShutdownHandler,
} from './test-fixtures.ts';

//region Fixtures

/**
 Working folder the fixture context reports for the settled agent.
 */
const AGENT_FOLDER = '/var/mnt/encrypted/repository/example/.claude/worktrees/agent-7';

/**
 What the shared fake host is told about points no shared behaviour decides.

 `agent-settled-notification`'s own fake declared no thinking level at all and
 this extension reads none while it registers, so the shared default applies.
 */
const HOST_OPTIONS = {
  thinkingLevel: 'off',
} as const satisfies FakeExtensionHostOptions;

/**
 Quit wait of the cases that let it run out, short so that they sit through it.
 */
const SHORT_QUIT_WAIT_MS = 100;

/**
 Share of a wait a measured wait may fall short of, since Node's timers count whole milliseconds.
 */
const TIMER_TOLERANCE_MS = 5;

/**
 Failures of the install or of this package, which are reported every time.
 */
const DEFECT_REASONS: readonly DesktopNotificationFailure[] = [
  'library-unavailable',
  'bad-request',
  'panic',
  'unreadable-answer',
];

/**
 Failures of the desktop, which are warned about once.
 */
const DESKTOP_REASONS: readonly DesktopNotificationFailure[] = [
  'no-service',
  'refused',
  'no-answer',
  'other',
];

/**
 Boundary failure whose diagnostic text cannot be read.

 The extension builds its log line from the failure it caught, so a failure that
 refuses to describe itself breaks that construction rather than the delivery,
 which is the state this suite needs to reach.
 */
class UnreadableBoundaryFailureError extends Error {
  /**
   Stable error classification independent of minification.
   */
  override readonly name = 'UnreadableBoundaryFailureError';

  /**
   Refuses the diagnostic text every log line reads when describing a failure.

   @throws Error naming the refusal, which is what reaches the registration
   */
  override get message(): string {
    throw new Error('unreadable boundary failure',);
  }
}

/**
 Registration plus the pieces a case drives it with.
 */
type RegistrationHarness = {
  /**
   Settlement handler the registration installed in the fake Pi API.
   */
  readonly settle: AgentSettledHandler;

  /**
   Session shutdown handler the registration installed in the fake Pi API.
   */
  readonly shutDown: SessionShutdownHandler;

  /**
   Tracker the registration returned.
   */
  readonly registration: ReturnType<typeof registerAgentSettledNotification>;

  /**
   Logger handed to the registration.
   */
  readonly recording: ReturnType<typeof createRecordingLogger>;
};

/**
 Registers the extension against an injected delivery and captures what it logged.

 @param deliver - delivery boundary the registration starts for one settlement

 @param quitWaitLimitMs - longest Pi's quit is held, when a case sets one

 @returns installed handlers, registration tracker and recorded log calls

 @example
 ```ts
 const harness = registrationWith({ deliver: async () => {}, });
 ```
 */
function registrationWith({
  deliver,
  quitWaitLimitMs,
}: {
  readonly deliver: SettledNotificationDeliverer;
  readonly quitWaitLimitMs?: AgentSettledNotificationRegistration['quitWaitLimitMs'];
},): RegistrationHarness {
  /**
   Fake Pi host receiving the lifecycle subscriptions.
   */
  const host = createFakeExtensionHost(HOST_OPTIONS,);
  /**
   Recording logger standing in for the module root logger.
   */
  const recording = createRecordingLogger();
  const registration = registerAgentSettledNotification({
    pi: host.api,
    l: recording.logger,
    deliver,
    ...(quitWaitLimitMs === undefined ? {} : { quitWaitLimitMs, }),
  },);
  return {
    recording,
    registration,
    settle: host.handlerFor<AgentSettledHandler>({ event: 'agent_settled', },),
    shutDown: host.handlerFor<SessionShutdownHandler>({ event: 'session_shutdown', },),
  };
}

/**
 Delivers one settlement to a registration and waits until it has reported.

 @param harness - registration under test

 @param times - settlements to deliver, one after another

 @returns once every delivery has reported
 */
async function settleTimes({
  harness,
  times,
}: {
  readonly harness: RegistrationHarness;
  readonly times: number;
},): Promise<void> {
  for (let count = 0; count < times; count += 1) {
    void harness.settle(
      createAgentSettledEvent({ aborted: false, },),
      createExtensionContext(),
    );
  }
  await harness.registration.settled();
}

/**
 A delivery that stays under way until it is released.

 @returns the delivery, its release and whether it has ended
 */
function heldDelivery(): {
  readonly deliver: SettledNotificationDeliverer;
  readonly release: () => void;
  readonly delivered: () => boolean;
} {
  /**
   Releases the delivery.
   */
  const released = Promise.withResolvers<void>();
  /** One entry once the delivery has ended. */
  const ended: true[] = [];
  return {
    deliver: async function holdDelivery(): Promise<void> {
      await released.promise;
      ended.push(true,);
    },
    release: function release(): void {
      released.resolve();
    },
    delivered: function delivered(): boolean {
      return ended.length > 0;
    },
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    //region Extension registration

    describe({
      name: agentSettledNotification.name,
      children: [
        it({
          name: 'registers the settled agent and the end of a session, and nothing else',
          fn: async () => {
            /** Fake Pi host receiving the extension's registrations. */
            const host = createFakeExtensionHost(HOST_OPTIONS,);

            agentSettledNotification(host.api,);

            expect(host.registrations(),).toEqual([
              'event:agent_settled',
              'event:session_shutdown',
            ],);
          },
        },),
      ],
    },),

    //endregion Extension registration

    describe({
      name: registerAgentSettledNotification.name,
      children: [
        //region Settlement path

        it({
          name: 'returns from the settlement hook while the delivery is still running',
          fn: async () => {
            const held = heldDelivery();
            const harness = registrationWith({ deliver: held.deliver, },);

            /**
             Value the settlement hook returned to Pi.
             */
            const hookResult = harness.settle(
              createAgentSettledEvent({ aborted: false, },),
              createExtensionContext(),
            );

            // A hook that returned a promise would make Pi wait for the desktop;
            // undefined is the whole point of starting the delivery instead.
            expect(hookResult,).toBeUndefined();
            expect(held.delivered(),).toBe(false,);
            held.release();
            await harness.registration.settled();
            expect(held.delivered(),).toBe(true,);
          },
        },),

        it({
          name: 'delivers the notification that names the settled agent working folder',
          fn: async () => {
            /** Notifications the injected delivery boundary received. */
            const delivered: DesktopNotification[] = [];
            const harness = registrationWith({
              deliver: async function capture({ notification, },): Promise<void> {
                delivered.push(notification,);
              },
            },);

            await harness.settle(
              createAgentSettledEvent({ aborted: false, },),
              createExtensionContext({ cwd: AGENT_FOLDER, },),
            );
            await harness.registration.settled();

            expect(delivered,).toStrictEqual([settledNotification({ folder: AGENT_FOLDER, },),],);
          },
        },),

        it({
          name: 'delivers one notification per settlement whether or not it was aborted',
          fn: async () => {
            /** Notifications the injected delivery boundary received. */
            const delivered: DesktopNotification[] = [];
            const harness = registrationWith({
              deliver: async function capture({ notification, },): Promise<void> {
                delivered.push(notification,);
              },
            },);

            await harness.settle(
              createAgentSettledEvent({ aborted: false, },),
              createExtensionContext(),
            );
            await harness.settle(
              createAgentSettledEvent({ aborted: true, },),
              createExtensionContext(),
            );
            await harness.registration.settled();

            expect(delivered,).toHaveLength(2,);
            expect(delivered[1],).toStrictEqual(delivered[0],);
          },
        },),

        it({
          name: 'logs delivered settlements at debug without warning',
          fn: async () => {
            const harness = registrationWith({
              deliver: async function accept(): Promise<void> {},
            },);

            await settleTimes({ harness, times: 1, },);

            expect(harness.recording.calls.warn,).toEqual([],);
            expect(harness.recording.calls.error,).toEqual([],);
            expect(harness.recording.calls.debug,).toHaveLength(1,);
            expect(harness.recording.calls.debug[0],).toContain('sent settled-agent desktop notification',);
          },
        },),

        //endregion Settlement path

        //region Delivery failures

        ...DESKTOP_REASONS.map(function warnedOnce(reason,) {
          return it({
            name: `warns once and then logs at debug when the desktop fails with ${reason}`,
            fn: async () => {
              /** What the desktop answered. */
              const failure = new DesktopNotificationError({ reason, words: 'stand-in words', },);
              const harness = registrationWith({
                deliver: async function fail(): Promise<void> {
                  throw failure;
                },
              },);

              await settleTimes({ harness, times: 2, },);

              expect(harness.recording.calls.error,).toEqual([],);
              expect(harness.recording.calls.warn,).toHaveLength(1,);
              expect(harness.recording.calls.warn[0],).toContain('settled-agent desktop notification unavailable',);
              expect(harness.recording.calls.warn[0],).toContain(failure.message,);
              expect(harness.recording.calls.debug,).toHaveLength(1,);
              expect(harness.recording.calls.debug[0],).toContain(
                'settled-agent desktop notification remains unavailable',
              );
            },
          },);
        },),

        ...DEFECT_REASONS.map(function reportedEveryTime(reason,) {
          return it({
            name: `logs ${reason} at error level every time`,
            fn: async () => {
              const harness = registrationWith({
                deliver: async function fail(): Promise<void> {
                  throw new DesktopNotificationError({ reason, words: 'stand-in words', },);
                },
              },);

              await settleTimes({ harness, times: 2, },);

              expect(harness.recording.calls.warn,).toEqual([],);
              expect(harness.recording.calls.error,).toHaveLength(2,);
              expect(harness.recording.calls.error[0],).toContain('stand-in words',);
            },
          },);
        },),

        it({
          name: 'logs a failure that is not the notification package\'s at error level',
          fn: async () => {
            const harness = registrationWith({
              deliver: async function fail(): Promise<void> {
                throw new TypeError('stand-in defect',);
              },
            },);

            await settleTimes({ harness, times: 1, },);

            expect(harness.recording.calls.warn,).toEqual([],);
            expect(harness.recording.calls.error,).toHaveLength(1,);
            expect(harness.recording.calls.error[0],).toContain('stand-in defect',);
          },
        },),

        it({
          name: 'reports a failure this package cannot describe without escaping the hook',
          fn: async () => {
            /**
             Delivery failure whose own diagnostic text throws.
             */
            const unreadable = new UnreadableBoundaryFailureError();
            const harness = registrationWith({
              deliver: async function fail(): Promise<void> {
                throw unreadable;
              },
            },);

            await settleTimes({ harness, times: 1, },);

            expect(harness.recording.calls.error,).toHaveLength(1,);
            expect(harness.recording.calls.error[0],).toContain('unreadable boundary failure',);
          },
        },),

        //endregion Delivery failures

        //region Pi quitting

        it({
          name: 'holds Pi\'s quit until the delivery under way has ended',
          fn: async () => {
            const held = heldDelivery();
            const harness = registrationWith({ deliver: held.deliver, },);
            void harness.settle(
              createAgentSettledEvent({ aborted: false, },),
              createExtensionContext(),
            );
            /** Whether the quit hook has returned. */
            let quit = false;
            /**
             Pi awaiting the quit hook.
             */
            const quitting = (async function awaitQuitHook(): Promise<void> {
              await harness.shutDown(
                createSessionShutdownEvent({ reason: 'quit', },),
                createExtensionContext(),
              );
              quit = true;
            })();

            await wait(SHORT_QUIT_WAIT_MS,);
            expect(quit,).toBe(false,);
            held.release();
            await quitting;
            expect(held.delivered(),).toBe(true,);
            expect(harness.recording.calls.warn,).toEqual([],);
          },
        },),

        it({
          name: 'lets Pi quit at the limit when the desktop has not answered, and says so',
          fn: async () => {
            const held = heldDelivery();
            const harness = registrationWith({
              deliver: held.deliver,
              quitWaitLimitMs: SHORT_QUIT_WAIT_MS,
            },);
            void harness.settle(
              createAgentSettledEvent({ aborted: false, },),
              createExtensionContext(),
            );
            /** When the quit began. */
            const started = performance.now();

            await harness.shutDown(
              createSessionShutdownEvent({ reason: 'quit', },),
              createExtensionContext(),
            );

            expect(performance.now() - started,).toBeGreaterThanOrEqual(SHORT_QUIT_WAIT_MS - TIMER_TOLERANCE_MS,);
            expect(held.delivered(),).toBe(false,);
            expect(harness.recording.calls.warn,).toHaveLength(1,);
            expect(harness.recording.calls.warn[0],).toContain(`${String(SHORT_QUIT_WAIT_MS,)} ms`,);
            held.release();
            await harness.registration.settled();
          },
        },),

        ...(['reload', 'new', 'resume', 'fork',] as const).map(function notHeld(reason,) {
          return it({
            name: `does not wait when the session ends for ${reason}, since Pi goes on`,
            fn: async () => {
              const held = heldDelivery();
              const harness = registrationWith({ deliver: held.deliver, },);
              void harness.settle(
                createAgentSettledEvent({ aborted: false, },),
                createExtensionContext(),
              );

              await harness.shutDown(
                createSessionShutdownEvent({ reason, },),
                createExtensionContext(),
              );

              expect(held.delivered(),).toBe(false,);
              held.release();
              await harness.registration.settled();
            },
          },);
        },),

        //endregion Pi quitting
      ],
    },),
  ],
},);
