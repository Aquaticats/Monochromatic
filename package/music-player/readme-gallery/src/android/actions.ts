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

import {
  logger,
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
  waitForLabel,
} from './labels.ts';
import {
  IME_HIDE_TIMEOUT_MS,
  IME_POLL_MS,
  LABEL_DUMPED_NODES,
  LABEL_POLL_MS,
  LONG_PRESS_MS,
} from './paths.ts';
import {
  LABEL_WAIT_MS,
  type LabelMatch,
} from './steps.ts';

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
  return true;
}

/**
 Types a query into the app's Search field, clearing what the field already holds first, and proves the field now reads
 exactly the query.

 The field keeps what an earlier step typed, so the app's own clear control is pressed when it is there; the check that
 follows reads the field's own `EditText` node, which is what tells the field apart from a result row that happens to
 show the same words.

 @param adb - the target that reaches the emulator

 @param query - the query to type

 @param sessionLabel - the session's label, which a failure names

 @throws CheckFailureError when the field never reads the query

 @example
 ```ts
 await typeIntoSearch({ adb, query: 'lan', sessionLabel: 'fold-cover-light', },);
 ```
 */
export async function typeIntoSearch(
  {
    adb,
    query,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly query: string;
    readonly sessionLabel: string;
  },
): Promise<void> {
  /**
   The tree as the app publishes it before typing, which says whether the field already holds a query.
   */
  const before = await uiNodes({ target: adb, },);
  /**
   The app's own clear control, which only exists while the field holds something.
   */
  const clear = before.find(function isClear(node,): boolean {
    return node.description === 'Clear search';
  },);
  if (clear !== undefined) {
    await tapNode({
      adb,
      node: clear,
    },);
  }
  await adbShell({
    target: adb,
    args: [
      'input',
      'text',
      query,
    ],
  },);
  /**
   One look at the field's own node.

   @returns whether the field reads exactly the query
   */
  async function reads(): Promise<boolean> {
    /**
     The tree as the app publishes it now.
     */
    const nodes = await uiNodes({ target: adb, },);
    return nodes.some(function isField(node,): boolean {
      /**
       Whether the node is a text field rather than a row that happens to show the same words.
       */
      const isTextField = node.className
        .includes(
        'EditText',
        );
      if (!isTextField)
        return false;
      return node.text === query;
    },);
  }
  /**
   Whether the field read the query in time.
   */
  const typed = await pollUntilDeadline({
    timeoutMs: LABEL_WAIT_MS,
    intervalMs: LABEL_POLL_MS,
    check: reads,
  },);
  if (typed)
    return;
  /**
   What the tree held instead, which says what the field or the page shows.
   */
  const instead = (await uiNodes({ target: adb, },))
    .map(function textOf(node,): string {
      return `${node.className}:${node.text === '' ? `[${node.description}]` : node.text}`;
    },)
    .slice(
    0,
    LABEL_DUMPED_NODES,
    );
  throw new CheckFailureError(
    `session ${sessionLabel}: the Search field never read "${query}" within ${String(LABEL_WAIT_MS,)} ms; `
      + `the tree held: ${instead.join(' | ',)}`,
  );
}

/**
 Closes the on-screen keyboard and proves the platform has hidden it.

 The keyboard is a system surface: it covers half the page, it can carry a vendor's name, and a screenshot of the page
 is not a screenshot of the app while it is up. Back is what closes it, as the recorded Android method did, and the
 platform's own input-method dump is what says it went.

 @param adb - the target that reaches the emulator

 @param sessionLabel - the session's label, which a failure names

 @throws CheckFailureError when the keyboard is still shown after the bound

 @example
 ```ts
 await closeKeyboard({ adb, sessionLabel: 'fold-cover-light', },);
 ```
 */
export async function closeKeyboard(
  {
    adb,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly sessionLabel: string;
  },
): Promise<void> {
  /**
   One look at the input method's own report.

   @returns whether the keyboard is still up
   */
  async function shown(): Promise<boolean> {
    /**
     What the input method service says about its window.
     */
    const dump = await adbShell({
      target: adb,
      args: [
        'dumpsys',
        'input_method',
      ],
    },);
    /**
     The value the dump printed for the keyboard's own window.
     */
    const printed = IME_SHOWN_PATTERN.exec(dump,)
      ?.groups
      ?.value;
    return printed === 'true';
  }
  if (!await shown())
    return;
  await adbShell({
    target: adb,
    args: [
      'input',
      'keyevent',
      'KEYCODE_BACK',
    ],
  },);
  /**
   Whether the keyboard went away in time.
   */
  const hidden = await pollUntilDeadline({
    timeoutMs: IME_HIDE_TIMEOUT_MS,
    intervalMs: IME_POLL_MS,
    check: async function isHidden(): Promise<boolean> {
      return !await shown();
    },
  },);
  if (hidden)
    return;
  throw new CheckFailureError(
    `session ${sessionLabel}: the keyboard was still shown ${String(IME_HIDE_TIMEOUT_MS,)} ms after Back, so the `
      + 'frame would hold a system surface',
  );
}

/**
 Presses and holds one control, which is how a person opens a row's menu.

 @param adb - the target that reaches the emulator

 @param node - the control to hold

 @param sessionLabel - the session's label, which a failure names

 @example
 ```ts
 await longPressNode({ adb, node, sessionLabel: 'fold-cover-light', },);
 ```
 */
export async function longPressNode(
  {
    adb,
    node,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly node: UiNode;
    readonly sessionLabel: string;
  },
): Promise<void> {
  logger.debug(`session ${sessionLabel}: holding "${node.text === '' ? node.description : node.text}"`,);
  /**
   The point the press holds, at the control's centre.
   */
  const centre = {
    x: String(
      Math.round(
        (node.rect
          .left
          + node.rect
            .right) / 2,
      ),
    ),
    y: String(
      Math.round(
        (node.rect
          .top
          + node.rect
            .bottom) / 2,
      ),
    ),
  };
  await adbShell({
    target: adb,
    args: [
      'input',
      'swipe',
      centre.x,
      centre.y,
      centre.x,
      centre.y,
      String(LONG_PRESS_MS,),
    ],
  },);
}

/**
 Taps the middle of one control.

 @param adb - the target that reaches the emulator

 @param node - the control to tap

 @example
 ```ts
 await tapNode({ adb, node, },);
 ```
 */
export async function tapNode(
  {
    adb,
    node,
  }: {
    readonly adb: AdbTarget;
    readonly node: UiNode;
  },
): Promise<void> {
  await adbShell({
    target: adb,
    args: [
      'input',
      'tap',
      String(Math.round((node.rect
        .left
        + node.rect
          .right) / 2,),),
      String(Math.round((node.rect
        .top
        + node.rect
          .bottom) / 2,),),
    ],
  },);
}

/**
 The input-method dump's own report of whether its window is shown.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one literal field of a dump, read in one pass
const IME_SHOWN_PATTERN = /mInputShown=(?<value>true|false)/u;
