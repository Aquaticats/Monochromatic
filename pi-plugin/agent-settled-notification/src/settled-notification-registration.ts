/**
 Registration of the desktop notification Pi posts when an agent fully settles.

 Delivery is started, not awaited: Pi's settlement hook returns as soon as the notification is under way, so a
 desktop that is slow, refusing or absent never delays an agent. The posting and its repeats live in
 `./settled-notification-delivery.ts`, and every outcome is logged here.

 The notification is posted from inside Pi's own process, so a delivery still under way is lost when that process
 ends, as at `/quit` or when whatever drives Pi closes it just after the agent settled. Pi awaits
 `session_shutdown` before it ends, so that hook waits for the deliveries under way, for a limited time and only
 when Pi quits.

 @module
 */

import type {
  AgentSettledEvent,
  ExtensionAPI,
  ExtensionContext,
  SessionShutdownEvent,
} from '@earendil-works/pi-coding-agent';
import { settleWithin, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  DesktopNotificationError,
  type DesktopNotification,
  type DesktopNotificationFailure,
} from '@monochromatic-dev/desktop-notification-core/ts';
import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import { settledNotification, } from './notification-payload.ts';
import { deliverSettledNotification, } from './settled-notification-delivery.ts';

//region Constants

/**
 Longest Pi's quit is held for a notification under way.

 Twenty real deliveries on this host at load average 81 to 96 took 20 to 3 060 ms, so this covers each of them, and
 the crate's 3 s bound on a server that does not answer, so that such a failure is logged. It also stays inside the
 5 000 ms the Pi subagent driver gives Pi to leave before it signals it
 (`SHUTDOWN_GRACE_MILLISECONDS` in `package/pi-shared/subagent-driver/src/driver-constants.ts`).
 */
const QUIT_WAIT_LIMIT_MS = 4_000;

/**
 Failures of the install or of this repository's code, which are reported each time: a library that is not built,
 or one built from other sources than this extension was.
 */
const FAILURES_REPORTED_EVERY_TIME: ReadonlySet<DesktopNotificationFailure> = new Set([
  'library-unavailable',
  'bad-request',
  'panic',
  'unreadable-answer',
],);

/**
 Root logger for this extension's notification lifecycle.
 */
const logger = tagged({ tag: 'pi-agent-settled-notification', },);

//endregion Constants

//region Types

/**
 Notification boundary the registration starts for one settlement, replaceable for tests.
 */
type SettledNotificationDeliverer = (
  parts: {
    readonly notification: DesktopNotification;
  },
) => Promise<void>;

/**
 Registration inputs for the settled-agent notification event handlers.
 */
type AgentSettledNotificationRegistration = {
  /**
   Pi extension API that owns lifecycle-event registration.
   */
  readonly pi: ForeignBorrowed<ExtensionAPI>;

  /**
   Optional injectable notification boundary for deterministic tests.
   */
  readonly deliver?: SettledNotificationDeliverer;

  /**
   Optional logger receiving handler diagnostics; defaults to the module root logger.
   */
  readonly l?: Logger;

  /**
   Optional replacement of {@link QUIT_WAIT_LIMIT_MS} for tests.
   */
  readonly quitWaitLimitMs?: number;
};

/**
 Handle on the deliveries a registration started.

 Pi never receives this: it exists so a verifier can wait for the background work
 the settlement hook deliberately does not wait for.
 */
type SettledNotificationDeliveryTracker = {
  /**
   Waits for every delivery started before this call to finish logging its outcome.
   */
  readonly settled: () => Promise<void>;
};

//endregion Types

//region Failure description

/**
 What a caught failure yielded when this package tried to describe it.
 */
type FailureDescription =
  | {
    /**
     The failure described itself.
     */
    readonly kind: 'described';

    /**
     Text the failure yielded.
     */
    readonly text: string;
  }
    | {
    /**
     Reading the failure's own text threw.
     */
      readonly kind: 'undescribable';

    /**
     Text the reading failure yielded instead.
     */
      readonly text: string;
    };

/**
 Describes a caught failure, keeping the reason it could not be described.

 A failure whose own diagnostic throws must not turn a report into an unhandled
 rejection, so both outcomes travel as values.

 @param error - value a delivery threw

 @returns the failure's text plus whether reading it succeeded

 @example
 ```ts
 describeFailure(new Error('offline')); // { kind: 'described', text: 'offline' }
 ```
 */
function describeFailure(error: unknown,): FailureDescription {
  try {
    return {
      kind: 'described',
      text: caughtValueText(error,),
    };
  }
  catch (refusal) {
    return {
      kind: 'undescribable',
      text: caughtValueText(refusal,),
    };
  }
}

//endregion Failure description

//region Extension registration

/**
 Registers the handler that posts the notification of a settled agent, and the one that holds Pi's quit for it.

 @param pi - Pi API receiving the two lifecycle subscriptions

 @param deliver - optional notification boundary started by tests

 @param l - optional logger receiving handler diagnostics used by tests

 @param quitWaitLimitMs - longest Pi's quit is held for a delivery under way

 @returns tracker that waits for the deliveries this registration started

 @mutates pi - `pi.on` stores the `agent_settled` and `session_shutdown` lifecycle registrations in the Pi host

 @example
 ```ts
 const registration = registerAgentSettledNotification({ pi, });
 ```
 */
function registerAgentSettledNotification(
  {
    pi,
    deliver = deliverSettledNotification,
    l = logger,
    quitWaitLimitMs = QUIT_WAIT_LIMIT_MS,
  }: AgentSettledNotificationRegistration,
): SettledNotificationDeliveryTracker {
  /* oxlint-disable no-restricted-syntax/no-function-root-let -- Session-local failure latch prevents repeated warnings after expected host-capability failures. */
  /**
   Tracks whether the current Pi runtime already surfaced unavailable desktop capability.
   */
  let hasWarnedAboutUnavailableNotification = false;
  /* oxlint-enable no-restricted-syntax/no-function-root-let */

  /**
   Deliveries this registration started and has not finished reporting.
   */
  const unfinishedDeliveries = new Set<Promise<void>>();

  /**
   Per-registration logger carrying the lifecycle handler boundary.
   */
  const innerLogger = tagged({
    tag: 'handleAgentSettled',
    l,
  },);

  /**
   Per-registration logger of the quit handler.
   */
  const quitLogger = tagged({
    tag: 'handleSessionShutdown',
    l,
  },);

  /**
   Reports that the desktop accepted the settled-agent notification.
   */
  function reportDelivered(): void {
    innerLogger.debug('sent settled-agent desktop notification',);
  }

  /**
   Reports a delivery that did not reach the desktop, keeping the words of the bus or the server.

   A failure of the desktop is warned about once per Pi runtime and then logged at debug, because a
   desktop that stays unavailable would otherwise warn on every settlement. Anything else is a defect
   or a broken install and stays at error level.

   @param error - value the delivery threw
   */
  function reportNotShown(error: unknown,): void {
    /**
     The failure's own text, plus whether it could be read at all.
     */
    const described = describeFailure(error,);

    if (described.kind === 'undescribable') {
      innerLogger.error(
        `settled-agent desktop notification failed and could not be described: ${described.text}`,
      );
      return;
    }

    // Nothing awaits this delivery, so a defect is reported at error level instead
    // of escaping as an unhandled rejection Pi could not attribute.
    if ((!(error instanceof DesktopNotificationError)) || FAILURES_REPORTED_EVERY_TIME.has(error.reason,)) {
      innerLogger.error(`settled-agent desktop notification failed: ${described.text}`,);
      return;
    }

    if (!hasWarnedAboutUnavailableNotification) {
      hasWarnedAboutUnavailableNotification = true;
      innerLogger.warn(`settled-agent desktop notification unavailable: ${described.text}`,);
      return;
    }
    innerLogger.debug(`settled-agent desktop notification remains unavailable: ${described.text}`,);
  }

  /**
   Delivers one settlement and reports the outcome, never throwing.

   @param notification - what is posted
   */
  async function deliverAndReport(
    {
      notification,
    }: {
      readonly notification: DesktopNotification;
    },
  ): Promise<void> {
    try {
      await deliver({ notification, },);
    }
    catch (error) {
      reportNotShown(error,);
      return;
    }
    reportDelivered();
  }

  /**
   Removes one delivery from the tracked set once it has finished reporting.

   The delivery never rejects: `deliverAndReport` reports every outcome itself, so
   the floating completion started beside it cannot become an unhandled rejection.

   @param delivery - delivery whose completion is awaited
   */
  async function forgetDelivery(delivery: Promise<void>,): Promise<void> {
    await delivery;
    unfinishedDeliveries.delete(delivery,);
  }

  /**
   Starts delivering one settlement without making Pi wait for it.

   @param notification - what is posted
   */
  function startDelivery(
    {
      notification,
    }: {
      readonly notification: DesktopNotification;
    },
  ): void {
    /**
     Delivery already running in the background, tracked until it finishes reporting.
     */
    const delivery = deliverAndReport({ notification, },);
    unfinishedDeliveries.add(delivery,);
    void forgetDelivery(delivery,);
  }

  /**
   Waits for every delivery started before this call.
   */
  async function settled(): Promise<void> {
    await Promise.all(unfinishedDeliveries,);
  }

  pi.on(
    'agent_settled',
    function handleAgentSettled(
      _event: ForeignBorrowed<AgentSettledEvent>,
      context: ForeignBorrowed<ExtensionContext>,
    ): void {
      startDelivery({
        notification: settledNotification({ folder: context.cwd, },),
      },);
    },
  );

  pi.on(
    'session_shutdown',
    async function handleSessionShutdown(event: ForeignBorrowed<SessionShutdownEvent>,): Promise<void> {
      // Only a quit ends the process and takes a post under way with it; after any other reason Pi goes on.
      if (event.reason !== 'quit')
        return;
      /**
       Whether the deliveries ended inside the limit.
       */
      const ended = await settleWithin({
        promise: settled(),
        ms: quitWaitLimitMs,
      },);
      if (ended === 'expired') {
        quitLogger.warn(
          `settled-agent desktop notification may not be shown: Pi is quitting and the desktop has not answered within ${String(quitWaitLimitMs,)} ms`,
        );
      }
    },
  );

  return { settled, };
}

/**
 Registers the agent-settled desktop notification extension.

 @param pi - Pi extension API receiving the lifecycle subscriptions

 @mutates pi - `registerAgentSettledNotification` delegates lifecycle registration to `pi.on`

 @example
 ```ts
 pi -e ./package/pi-plugin/agent-settled-notification/src/index.ts
 ```
 */
export default function agentSettledNotification(pi: ForeignBorrowed<ExtensionAPI>,): void {
  registerAgentSettledNotification({ pi, },);
}

//endregion Extension registration

export {
  QUIT_WAIT_LIMIT_MS,
  registerAgentSettledNotification,
};

export type {
  AgentSettledNotificationRegistration,
  SettledNotificationDeliverer,
  SettledNotificationDeliveryTracker,
};
