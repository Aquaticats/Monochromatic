/**
 Reading and waiting on the app's accessibility tree: the label match, the wait for a control to appear, and the find
 for the control a step names.

 The steps name controls by the text or the description the app publishes, never by a coordinate, so one step set works
 on every setup. The actions that press those controls, and the checks that follow them, live in `./actions.ts`.

 @example
 ```ts
 import { waitForLabel, } from './labels.ts';

 await waitForLabel({ adb, label, sessionLabel: 'fold-cover-light', timeoutMs: 5_000, },);
 ```

 @packageDocumentation
 */

import {
  CheckFailureError,
} from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';
import { pollUntilDeadline, } from '@monochromatic-dev/music-player-desktop-e2e/ts/poll.ts';

import {
  type AdbTarget,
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
