/**
 The waits a capture session makes: for a state of the app, for a line of its log, and for the proof that its audio goes
 to the private sink and nowhere else.

 @example
 ```ts
 import { waitForState, } from './capture-waits.ts';

 await waitForState({ condition: 'playing', session, },);
 ```

 @packageDocumentation
 */

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import {
  currentRouting,
  type NullSink,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/pipewire.ts';
import { pollUntilDeadline, } from '@monochromatic-dev/music-player-desktop-e2e/ts/poll.ts';
import type { Session, } from '@monochromatic-dev/music-player-desktop-e2e/ts/session.ts';

import {
  stateConditionHolds,
  type StateCondition,
} from './capture-plan.ts';
import {
  LOG_POLL_MS,
  LOG_WAIT_MS,
  ROUTING_POLL_MS,
  ROUTING_WAIT_MS,
} from './capture-run.ts';

/**
 Waits for one state of the app, through the session's own `ui_state` reader.

 @param condition - the state to wait for

 @param session - the running session

 @param after - sequence number that a waiting state must be newer than; absent accepts any state in the log

 @example
 ```ts
 await waitForState({ condition: 'playing', session, },);
 ```
 */
export async function waitForState(
  {
    after,
    condition,
    session,
  }: {
    readonly after?: number;
    readonly condition: StateCondition;
    readonly session: Session;
  },
): Promise<void> {
  await session.waitState({
    ...after === undefined ? {} : { after, },
    what: `the app to be ${condition}`,
    predicate: function isThere(state,): boolean {
      return stateConditionHolds({
        condition,
        state,
      },);
    },
  },);
}

/**
 How many of the log's last lines a timeout message quotes.
 */
const LOG_TAIL_LINES = 6;

/**
 Waits for a line of the app's log, which is how a capture knows the analysis of the library finished.

 @param marker - text the log must hold

 @param session - the running session

 @throws CheckFailureError when the marker never arrives within `LOG_WAIT_MS`

 @example
 ```ts
 await waitForLog({ marker: 'warming sweep finished', session, },);
 ```
 */
export async function waitForLog(
  {
    marker,
    session,
  }: {
    readonly marker: string;
    readonly session: Session;
  },
): Promise<void> {
  await waitForAnyLog({
    markers: [marker,],
    session,
  },);
}

/**
 Waits for any one of several lines of the app's log, so a dialog that logs one line when it opens fast and another
 when it opens slow is caught in either case.

 @param markers - texts the log may hold; the wait ends when any one arrives

 @param session - the running session

 @throws CheckFailureError when none of the markers arrives within `LOG_WAIT_MS`

 @example
 ```ts
 await waitForAnyLog({ markers: ['file details shown', 'file details reading'], session, },);
 ```
 */
export async function waitForAnyLog(
  {
    markers,
    session,
  }: {
    readonly markers: readonly string[];
    readonly session: Session;
  },
): Promise<void> {
  /**
   One look at the log for any marker.

   @returns whether one marker is there
   */
  async function look(): Promise<boolean> {
    return (await session.lines())
      .some(function holds(candidate,): boolean {
        return markers.some(function matches(marker,): boolean {
          return candidate.includes(marker,);
        },);
      },);
  }
  /**
   Whether one marker arrived in time.
   */
  const arrived = await pollUntilDeadline({
    timeoutMs: LOG_WAIT_MS,
    intervalMs: LOG_POLL_MS,
    check: look,
  },);
  if (arrived)
    return;
  throw new CheckFailureError(
    `the log of ${session.label} held none of "${markers.join('", "',)}" within ${
      String(LOG_WAIT_MS,)
    } ms; its last lines:\n   ${
      (await session.lines()).slice(-LOG_TAIL_LINES,)
        .join('\n   ',)
    }`,
  );
}

/**
 Proves, once per run, that the app's audio goes to the private null sink and nowhere else, as the capture rules
 require. The proof waits for the app's stream to exist, because a stream that has not appeared yet proves nothing.

 @param routing - the run's record of whether the proof has run

 @param session - the running session, with a track playing

 @param sink - the run's private null sink

 @throws CheckFailureError when the app process or its stream cannot be found

 @throws SafetyStopError when a stream of the app links to another node

 @example
 ```ts
 await proveRouting({ routing, session, sink, },);
 ```
 */
export async function proveRouting(
  {
    routing,
    session,
    sink,
  }: {
    readonly routing: { proved: boolean };
    readonly session: Session;
    readonly sink: NullSink;
  },
): Promise<void> {
  /**
   Tagged logger naming the proof.
   */
  const rl = tagged({
    tag: proveRouting.name,
    l: logger,
  },);
  /**
   The app process of this session's own unit.
   */
  const appPid = await session.findAppPid();
  expect({
    condition: appPid !== '',
    message: `no music-player process was found in the unit of ${session.label}`,
  },);

  /**
   The last reading of the app's routing.
   */
  const proof = {
    detail: '',
    linked: 0,
  };
  /**
   One reading of the app's streams and links.
   
   @returns whether the app has a linked stream
   */
  async function look(): Promise<boolean> {
    /**
     What PipeWire says about the app's streams and links right now.
     */
    const reading = await currentRouting({
      appPid,
      sink,
    },);
    proof.detail = reading.detail;
    proof.linked = reading.linked;
    return reading.linked > 0;
  }
  /**
   Whether the app's stream appeared in time.
   */
  const appeared = await pollUntilDeadline({
    timeoutMs: ROUTING_WAIT_MS,
    intervalMs: ROUTING_POLL_MS,
    check: look,
  },);
  expect({
    condition: appeared,
    message: `the app played no stream into ${sink.name} within ${String(ROUTING_WAIT_MS,)} ms: ${proof.detail}`,
  },);
  rl.info(`routing: ${proof.detail}`,);
  routing.proved = true;
}
