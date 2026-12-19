/**
 Acting on the app's controls: the taps, the long press, the query typed into Search, the keyboard the platform must
 hide, the press that starts a stopped deck, and the refusal of the platform's music-permission dialog.

 Every action names the control by the label the app publishes and lands in the middle of its bounds, so one action set
 works on every setup. The reads and the waits live in `./labels.ts`, which this module uses and which never uses it.

 @example
 ```ts
 import { closeKeyboard, } from './actions.ts';

 await closeKeyboard({ adb, sessionLabel: 'fold-cover-light', },);
 ```

 @packageDocumentation
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  logger,
} from '@monochromatic-dev/logger-core/ts';

import {
  CheckFailureError,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import {
  type AdbTarget,
  adbShell,
  uiNodes,
} from './driver.ts';
import { waitForLabel, } from './labels.ts';
import {
  MAIN_COMPONENT,
  START_SETTLE_MS,
} from './paths.ts';
import {
  LABEL_WAIT_MS,
} from './steps.ts';

export {
  closeKeyboard,
  typeIntoSearch,
} from './actions-input.ts';
export {
  longPressNode,
  tapNode,
} from './actions-nodes.ts';

/**
 Starts playback when the deck shows its Play control, then waits for the deck to offer Pause.

 A track opened from a Search result plays at once, and the deck's own control is the proof: the two labels are
 exclusive, and a session that finds Play is looking at a stopped deck rather than a paused one it may safely press.
 The tree is read once more after the wait, and a deck that still offers Play fails the session, because the frame the
 session is about to shoot would show a stopped deck.

 @param adb - the target that reaches the emulator

 @param sessionLabel - the session's label, which a failure names

 @throws CheckFailureError when the deck offers neither control inside the bound

 @example
 ```ts
 await ensurePlaying({ adb, sessionLabel: 'fold-inner-light', },);
 ```
 */
export async function ensurePlaying(
  {
    adb,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly sessionLabel: string;
  },
): Promise<void> {
  /**
   The tree as the app publishes it right now.
   */
  const nodes = await uiNodes({ target: adb, },);
  /**
   Whether the deck offers Pause, which means the track is running.
   */
  const running = nodes.some(function isPause(node,): boolean {
    return node.description === 'Pause';
  },);
  if (!running) {
    /**
     The deck's Play control, when it offers one.
     */
    const play = nodes.find(function isPlay(node,): boolean {
      return node.description === 'Play';
    },);
    if (play === undefined) {
      throw new CheckFailureError(
        `session ${sessionLabel}: the deck offers neither Play nor Pause, so the track's state cannot be read`,
      );
    }
    await adbShell({
      target: adb,
      args: [
        'input',
        'tap',
        String(Math.round((play.rect
          .left
          + play.rect
            .right) / 2,),),
        String(Math.round((play.rect
          .top
          + play.rect
            .bottom) / 2,),),
      ],
    },);
  }
  await waitForLabel({
    adb,
    label: {
      kind: 'description',
      match: 'exact',
      value: 'Pause',
    },
    sessionLabel,
    timeoutMs: LABEL_WAIT_MS,
  },);
  /**
   The tree as the deck last drew it, which is what the frame about to be shot will show.
   */
  const settled = await uiNodes({ target: adb, },);
  /**
   The deck's centre button, read by its own description: Play and Pause are exclusive, so a tree that offers both, or
   one that still offers Play, is a frame of a stopped deck.
   */
  const stillStopped = settled.some(function isPlay(node,): boolean {
    return node.description === 'Play';
  },);
  if (stillStopped) {
    throw new CheckFailureError(
      `session ${sessionLabel}: the deck's centre button shows Play, so the frame would show a stopped deck`,
    );
  }
}

/**
 The typographic apostrophe's code point, which the platform prints in `Don’t allow`.
 */
const TYPOGRAPHIC_APOSTROPHE = 0x20_19;

/**
 The straight apostrophe's code point.
 */
const STRAIGHT_APOSTROPHE = 0x27;

/**
 The two spellings of the platform's refusal button: the typographic apostrophe most builds print, and the straight one.

 The string is built from code points so no editor can change which apostrophe it holds: the button's text is what the
 platform prints, and a differently spelled apostrophe would never match.
 */
const DON_REFUSAL_CURLY = `Don${String.fromCodePoint(TYPOGRAPHIC_APOSTROPHE,)}t allow`;

/**
 The straight-apostrophe spelling of the same button.
 */
const DON_REFUSAL_STRAIGHT = `Don${String.fromCodePoint(STRAIGHT_APOSTROPHE,)}t allow`;

/**
 The words the platform's refusal button can carry, which are what the dialog's own text is compared with.
 */
const REFUSAL_LABELS = [
  DON_REFUSAL_CURLY,
  DON_REFUSAL_STRAIGHT,
] as const;

/**
 Refuses the system's music-permission dialog when the app put one on screen.

 The dialog belongs to the platform, not to the app: its negative button is the only way to the first-run pane the
 gallery shows, and the pane is the state a reader came for.

 @param adb - the target that reaches the emulator

 @param sessionLabel - the session's label, which a failure names

 @returns whether a dialog was on screen and was refused

 @example
 ```ts
 await refusePermissionDialog({ adb, sessionLabel: 'fold-cover-empty-light', },);
 ```
 */
export async function refusePermissionDialog(
  {
    adb,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly sessionLabel: string;
  },
): Promise<boolean> {
  /**
   The tree as the app publishes it right now.
   */
  const nodes = await uiNodes({ target: adb, },);
  /**
   The dialog's own refusal button, when the platform is asking.
   */
  const refuse = nodes.find(function isRefusal(node,): boolean {
    return (REFUSAL_LABELS as readonly string[]).includes(node.text,);
  },);
  if (refuse === undefined)
    return false;
  await adbShell({
    target: adb,
    args: [
      'input',
      'tap',
      String(Math.round((refuse.rect
        .left
        + refuse.rect
          .right) / 2,),),
      String(Math.round((refuse.rect
        .top
        + refuse.rect
          .bottom) / 2,),),
    ],
  },);
  logger.debug(`session ${sessionLabel}: the system's permission dialog was refused`,);
  // A second denial on the Fold returned to the launcher. Open the same guest activity if the pane is absent.
  await wait(START_SETTLE_MS,);
  /**
   The first-run pane has an Allow access action after a refusal.
   */
  const settled = await uiNodes({ target: adb, },);
  if (!settled.some(function allowAccess(node,) {
    return node.text === 'Allow access';
  },)) {
    await adbShell({
      target: adb,
      args: [
        'am',
        'start',
        '-n',
        MAIN_COMPONENT,
      ],
    },);
  }
  return true;
}
