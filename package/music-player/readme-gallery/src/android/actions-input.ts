/**
 Typing into the Android app's Search field and closing the platform keyboard.

 @module
 */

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
  IME_HIDE_TIMEOUT_MS,
  IME_POLL_MS,
  LABEL_DUMPED_NODES,
  LABEL_POLL_MS,
} from './paths.ts';
import {
  LABEL_WAIT_MS,
} from './steps.ts';
import { tapNode, } from './actions-nodes.ts';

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
 The input-method dump's own report of whether its window is shown.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- one literal field of a dump, read in one pass
const IME_SHOWN_PATTERN = /mInputShown=(?<value>true|false)/u;
