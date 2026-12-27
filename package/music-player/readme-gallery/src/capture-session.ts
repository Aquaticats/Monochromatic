/**
 One capture session: the compositor and app at one window shape and colour scheme, the steps its views need, and the
 PNG each shot is checked against.

 @example
 ```ts
 import { runOneSession, } from './capture-session.ts';
 ```

 @packageDocumentation
 */

import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { resolveDisplay, } from '@monochromatic-dev/music-player-desktop-e2e/ts/gpu-choice.ts';
import {
  CheckFailureError,
  expect,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import {
  currentRouting,
  type NullSink,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/pipewire.ts';
import { pollUntilDeadline, } from '@monochromatic-dev/music-player-desktop-e2e/ts/poll.ts';
import {
  startSession,
  type Session,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/session.ts';
import type { DisplayMode, } from '@monochromatic-dev/music-player-desktop-e2e/ts/session-launch.ts';

import { captureAddressesFromProcess, } from './capture-environment.ts';
import { stripPng, } from './capture-files.ts';
import type { RunConfig, } from '@monochromatic-dev/music-player-desktop-e2e/ts/config.ts';

import {
  captureScale,
  pixelWidth,
  stateConditionHolds,
  type StateCondition,
  type ViewName,
} from './capture-plan.ts';
import type { CaptureStep, } from './capture-steps.ts';
import {
  type CaptureSession,
  expectedImages,
  type ExpectedImage,
  type LibraryName,
} from './capture-sessions.ts';

import {
  proveRouting,
  waitForLog,
  waitForState,
} from './capture-waits.ts';
import { readPngFacts, } from './png.ts';

import {
  type CapturedPng,
  LOG_POLL_MS,
  LOG_WAIT_MS,
  PNG_DIRECTORY,
  ROUTING_POLL_MS,
  ROUTING_WAIT_MS,
} from './capture-run.ts';

/**
 Marks the time before a session's first action, whose state wait accepts any state already in the log.
 */
const NO_ACTION_YET: unique symbol = Symbol('time before the first input, when a wait may read any status already logged');

/**
 Everything one session needs from the run.
 */
type SessionContext = {
  readonly base: string;
  readonly bindPaths: readonly string[];
  readonly config: RunConfig;
  readonly display: DisplayMode;
  readonly libraries: Readonly<Record<LibraryName, string>>;
  readonly pngDirectory: string;
  /**
   Whether the routing proof has run, which the first session sets.
   */
  readonly routing: { proved: boolean };
  readonly sessionEntry: CaptureSession;
  readonly sharedData: string;
  readonly sink: NullSink;
};

/**
 Starts one session, runs its steps, and returns the PNGs it wrote.

 @param context - the run and the session to capture

 @returns the PNGs this session wrote, in the order it shot them

 @throws CheckFailureError when a step fails or a PNG is not what the table promises

 @example
 ```ts
 await runOneSession({ config, display, sessionEntry, ...rest, },);
 ```
 */
export async function runOneSession(context: SessionContext,): Promise<readonly CapturedPng[]> {
  /**
   Tagged logger naming the session.
   */
  const rl = tagged({
    tag: runOneSession.name,
    l: logger,
  },);
  /**
   The session's entry of the table.
   */
  const { sessionEntry, } = context;
  /**
   The compositor scale this shape is rendered at.
   */
  const scale = captureScale({ widthCss: sessionEntry.widthCss, },);
  rl.info(
    `session ${sessionEntry.label}: ${String(sessionEntry.widthCss,)}x${String(sessionEntry.heightCss,)} at scale ${
      String(scale,)
    }, ${sessionEntry.scheme}, accent ${sessionEntry.accent}`,
  );

  /**
   The four private addresses this capture run gave every program.
   */
  const addresses = captureAddressesFromProcess();
  /**
   The running session; leaving this function stops the unit.
   */
  await using session = await startSession({
    base: context.base,
    config: context.config,
    display: context.display,
    options: {
      accent: sessionEntry.accent,
      bindPaths: context.bindPaths,
      extraEnv: {
        DBUS_SESSION_BUS_ADDRESS: addresses.DBUS_SESSION_BUS_ADDRESS,
        PULSE_SERVER: process.env
          .PULSE_SERVER
          ?? '',
        XDG_DATA_HOME: context.sharedData,
      },
      height: sessionEntry.heightCss,
      keepSettingsDefaults: true,
      label: sessionEntry.label,
      library: context.libraries[sessionEntry.library],
      privateEnvironment: true,
      scale,
      scheme: sessionEntry.scheme,
      width: sessionEntry.widthCss,
    },
    runId: process.pid,
    sinkName: context.sink
      .name,
  },);

  // A warm cache can finish analysis before the window receives input.
  // focus_surface in nested-wayland-session/cli/src/focus.rs logs this after assigning keyboard focus.
  await waitForLog({
    session,
    marker: 'keyboard focus moved to a toplevel',
  },);

  /**
   Every PNG this session wrote.
   */
  const written: CapturedPng[] = [];
  /**
   Sequence number of the last state read before the most recent action, which a wait for a state after it compares
   against so a repeated page visit waits for the new line rather than an earlier one.
   */
  let afterAction: number | typeof NO_ACTION_YET = NO_ACTION_YET;
  for (const step of sessionEntry.steps) {
    /**
     Sequence number before this step, read only when this step is an action that can make the app write a state.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- a capture's steps reach the app in the order it needs them
    const beforeStep: number | typeof NO_ACTION_YET = isActionStep(step) ? await session.seq() : afterAction;
    // oxlint-disable-next-line eslint/no-await-in-loop -- a capture's steps reach the app in the order it needs them
    await runStep({
      ...afterAction === NO_ACTION_YET ? {} : { after: afterAction, },
      context,
      scale,
      session,
      step,
      written,
    },);
    afterAction = beforeStep;
  }
  return written;
}

/**
 Tells whether a capture step sends input that can make the app write a `ui_state` line.

 @param step - the step

 @returns whether the step is an action rather than a wait or a shot

 @example
 ```ts
 isActionStep({ does: 'tap', key: 'enter', },); // true
 ```
 */
function isActionStep(step: CaptureStep,): boolean {
  return (step.does === 'chord')
    || (step.does === 'tap')
    || (step.does === 'down')
    || (step.does === 'up')
    || (step.does === 'type')
    || (step.does === 'click');
}

/**
 Runs one step of a session: a wait, an action, or a shot.

 @param context - the run and the session

 @param scale - the session's output scale, which a shot's expected size needs

 @param session - the running session

 @param step - the step

 @param written - the PNGs of this session, which a shot adds to

 @param after - sequence number before the last action, which a state wait ignores earlier lines for; absent before any
 action of the session

 @throws CheckFailureError when a wait times out or a shot is not the size the table promises

 @example
 ```ts
 await runStep({ context, scale, session, step, written, },);
 ```
 */
async function runStep(
  {
    after,
    context,
    scale,
    session,
    step,
    written,
  }: {
    readonly after?: number;
    readonly context: SessionContext;
    readonly scale: number;
    readonly session: Session;
    readonly step: CaptureStep;
    readonly written: CapturedPng[];
  },
): Promise<void> {
  if (step.does === 'wait') {
    await wait(step.ms,);
    return;
  }
  if (step.does === 'waitForState') {
    await waitForState({
      ...after === undefined ? {} : { after, },
      condition: step.condition,
      session,
    },);
    if ((step.condition === 'playing') && (!context.routing
      .proved))
      await proveRouting({
        routing: context.routing,
        session,
        sink: context.sink,
      },);
    return;
  }
  if (step.does === 'waitForLog') {
    await waitForLog({
      marker: step.marker,
      session,
    },);
    return;
  }
  if (step.does === 'chord') {
    await session.chord({
      key: step.key,
      mods: step.mods,
    },);
    return;
  }
  if (step.does === 'tap') {
    await session.tap(step.key,);
    return;
  }
  if (step.does === 'down') {
    await session.down(step.key,);
    return;
  }
  if (step.does === 'up') {
    await session.up(step.key,);
    return;
  }
  if (step.does === 'type') {
    await session.type(step.text,);
    return;
  }
  if (step.does === 'click') {
    await session.click({
      x: step.x,
      y: step.y,
    },);
    return;
  }
  written.push(await shoot({
    context,
    scale,
    session,
    view: step.view,
  },),);
}

/**
 Shoots one view, strips its metadata, and checks it is the size and shape the table promises.

 @param context - the run and the session

 @param scale - the session's output scale

 @param session - the running session

 @param view - the view to shoot

 @returns the PNG that was written, with the image it belongs to

 @throws CheckFailureError when the PNG is not the promised size or holds a chunk other than the three a stripped PNG
 has

 @example
 ```ts
 const png = await shoot({ context, scale, session, view: 'library', },);
 ```
 */
async function shoot(
  {
    context,
    scale,
    session,
    view,
  }: {
    readonly context: SessionContext;
    readonly scale: number;
    readonly session: Session;
    readonly view: ViewName;
  },
): Promise<CapturedPng> {
  /**
   The raw screenshot the compositor wrote.
   */
  const raw = await session.shot(view,);
  /**
   The width this session's PNG must have.
   */
  const width = pixelWidth({
    widthCss: context.sessionEntry
      .widthCss,
    scale,
  },);
  /**
   The table's promise about this shot.
   */
  const image = expectedImages()
    .find(function isThisShot(candidate,): boolean {
      return (candidate.view === view)
        && (candidate.scheme === session.scheme)
        && (candidate.shape
          === context.sessionEntry
            .shape)
        && (candidate.accent
          === context.sessionEntry
            .accent)
        && (candidate.pixelWidth === width);
    },);
  if (image === undefined)
    throw new CheckFailureError(`the table promises no image for ${view} of ${context.sessionEntry
      .label}`,);

  /**
   The stripped PNG the README links to.
   */
  const file = join(
    context.pngDirectory,
    `${image.name}.png`,
  );
  await stripPng({
    input: raw,
    output: file,
  },);
  /**
   What the stripped file holds, which is what the checks read.
   */
  const facts = await readPngFacts(file,);
  expect({
    condition: (facts.width === image.pixelWidth) && (facts.height === image.pixelHeight),
    message: `${file} is ${String(facts.width,)} by ${String(facts.height,)} but the table promises ${
      String(image.pixelWidth,)
    } by ${String(image.pixelHeight,)}`,
  },);
  expect({
    condition: facts.chunks
      .every(function isKept(chunk,): boolean {
        return [
          'IHDR',
          'IDAT',
          'IEND',
        ].includes(chunk,);
      },),
    message: `${file} holds more than IHDR, IDAT and IEND: ${facts.chunks
      .join(', ',)}`,
  },);
  return {
    file,
    name: image.name,
  };
}
