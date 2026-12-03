/**
 Reading and waiting on the app's accessibility tree: the label match, the wait for a control to appear, the find for
 the control a tap names, and the press that starts a stopped deck.

 The steps name controls by the text or the description the app publishes, never by a coordinate, so one step set works
 on every setup.

 @example
 ```ts
 import { waitForLabel, } from './labels.ts';

 await waitForLabel({ adb, label, sessionLabel: 'fold-cover-light', timeoutMs: 5_000, },);
 ```

 @packageDocumentation
 */

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  CheckFailureError,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pollUntilDeadline, } from '@monochromatic-dev/music-player-desktop-e2e/ts/poll.ts';

import {
  type AdbTarget,
  adbShell,
  type UiNode,
  uiNodes,
} from './driver.ts';
import {
  LABEL_DUMPED_NODES,
  LABEL_POLL_MS,
} from './paths.ts';
import {
  LABEL_WAIT_MS,
  type LabelMatch,
} from './steps.ts';

/**
 Starts playback when the deck shows its Play control, then waits for the deck to offer Pause.

 A track opened from a Search result plays at once, and the deck's own control is the proof: the two labels are
 exclusive, and a session that finds Play is looking at a stopped deck rather than a paused one it may safely press.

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
}

/**
 Waits for one label to appear in the app's accessibility tree.

 @param adb - the target that reaches the emulator

 @param label - the control to wait for

 @param sessionLabel - the session's label, which a timeout names

 @param timeoutMs - how long the wait may take

 @throws CheckFailureError when the label never appears

 @example
 ```ts
 await waitForLabel({ adb, label: text('Fields',), sessionLabel: 'fold-cover-light', timeoutMs: 5_000, },);
 ```
 */
export async function waitForLabel(
  {
    adb,
    label,
    sessionLabel,
    timeoutMs,
  }: {
    readonly adb: AdbTarget;
    readonly label: LabelMatch;
    readonly sessionLabel: string;
    readonly timeoutMs: number;
  },
): Promise<void> {
  /**
   One look at the tree.
   
   @returns whether the label is there
   */
  async function look(): Promise<boolean> {
    /**
     The tree as the app publishes it.
     */
    const nodes = await uiNodes({ target: adb, },);
    return nodes.some(function matches(node,): boolean {
      return labelMatches({
        label,
        node,
      },);
    },);
  }
  /**
   Whether the label arrived in time.
   */
  const arrived = await pollUntilDeadline({
    timeoutMs,
    intervalMs: LABEL_POLL_MS,
    check: look,
  },);
  if (arrived)
    return;
  /**
   What the tree held instead, which says whether the app is on another page or drew nothing.
   */
  const instead = (await uiNodes({ target: adb, },))
    .map(function textOf(node,): string {
      return node.description === '' ? node.text : `[${node.description}]`;
    },)
    .slice(
    0,
    LABEL_DUMPED_NODES,
    );
  throw new CheckFailureError(
    `session ${sessionLabel}: no "${label.value}" appeared within ${String(timeoutMs,)} ms; the tree held: ${
      instead.join(' | ',)
    }`,
  );
}

/**
 Finds the first node of the app's accessibility tree that a tap names.

 @param adb - the target that reaches the emulator

 @param label - the control to find

 @param sessionLabel - the session's label, which a failure names

 @returns the node

 @throws CheckFailureError when no node matches

 @example
 ```ts
 await findLabel({ adb, label: description('Settings',), sessionLabel: 'fold-cover-light', },);
 ```
 */
export async function findLabel(
  {
    adb,
    label,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly label: LabelMatch;
    readonly sessionLabel: string;
  },
): Promise<UiNode> {
  /**
   The tree as the app publishes it.
   */
  const nodes = await uiNodes({ target: adb, },);
  /**
   The node the label names.
   */
  const found = nodes.find(function matches(node,): boolean {
    return labelMatches({
      label,
      node,
    },);
  },);
  if (found === undefined) {
    throw new CheckFailureError(
      `session ${sessionLabel}: no node carries "${label.value}", so it cannot be tapped`,
    );
  }
  return found;
}

/**
 Tells whether one accessibility node matches a label.

 @param label - the label a step names

 @param node - one node of the tree

 @returns whether the node is the control

 @example
 ```ts
 labelMatches({ label: description('Settings',), node, },);
 ```
 */
export function labelMatches(
  {
    label,
    node,
  }: {
    readonly label: LabelMatch;
    readonly node: UiNode;
  },
): boolean {
  /**
   What the node itself says, in the attribute the label names.
   */
  const own = label.kind === 'text' ? node.text : node.description;
  if (label.match === 'exact')
    return own === label.value;
  if (label.match === 'prefix')
    return own.startsWith(label.value,);
  return own.includes(label.value,);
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
  return true;
}
