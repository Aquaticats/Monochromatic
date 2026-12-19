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
  MEDIA_CARD_DESCRIPTION_MARKER,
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
    /**
     Controls that would receive the tap in this frame.
     */
    const visible = matchingNodes({
      label,
      nodes,
    },);
    return visible.length > 0;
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
  const [found,] = matchingNodes({
    label,
    nodes,
  },);
  if (found === undefined) {
    throw new CheckFailureError(
      `session ${sessionLabel}: no node carries "${label.value}", so it cannot be tapped; the tree holds`
        + ` ${labelsOnScreen(nodes,)}`,
    );
  }
  return found;
}

/**
 Every label the tree shows, as one line a failure can name.

 A tap that finds nothing is usually a label that changed or a screen that is not the one the step expected, and the
 labels on screen are what tells those two apart; the list is bounded so a tree of several hundred nodes stays one line.

 @param nodes - the tree as the app published it

 @returns the distinct texts and descriptions, separated by `, `, or a sentence when the tree holds none

 @example
 ```ts
 labelsOnScreen([node,]); // 'Move to trash, Cancel'
 ```
 */
function labelsOnScreen(nodes: readonly UiNode[],): string {
  /**
   The labels, in tree order, without empty ones and without repeats.
   */
  const labels = [
    ...new Set(nodes.flatMap(function wordsOf(node,): readonly string[] {
      return [
        node.text,
        node.description,
      ].filter(function isShown(text,): boolean {
        return text !== '';
      },);
    },),),
  ].slice(
    0,
    LABELS_NAMED_IN_A_FAILURE,
  );
  if (labels.length === 0)
    return 'no label at all';
  return labels.map(function quoted(text,): string {
    return `"${text}"`;
  },)
    .join(', ',);
}

/**
 How many labels a failed tap names, which is enough to recognise a screen without pasting a whole tree.
 */
const LABELS_NAMED_IN_A_FAILURE = 40;

/**
 Finds the media card the platform draws from the app's playback session.

 The card is one node whose accessibility description reads `<track> is playing from <app>`
 (`MEDIA_CARD_DESCRIPTION_MARKER`), and its bounds are the rectangle the capture keeps: everything else on a shade or a
 lock screen belongs to the platform.

 @param adb - the target that reaches the emulator

 @param sessionLabel - the session's label, which a failure names

 @returns the card's node, whose rectangle is the card

 @throws CheckFailureError when no card is on screen, naming the labels that are

 @example
 ```ts
 await findMediaCard({ adb, sessionLabel: 'fold-cover-cards-light', },);
 ```
 */
export async function findMediaCard(
  {
    adb,
    sessionLabel,
  }: {
    readonly adb: AdbTarget;
    readonly sessionLabel: string;
  },
): Promise<UiNode> {
  /**
   The tree as the platform publishes it.
   */
  const nodes = await uiNodes({ target: adb, },);
  /**
   The card's node, which is the one whose description names the playing session.
   */
  const found = nodes.find(function isCard(node,): boolean {
    return node.description
      .includes(MEDIA_CARD_DESCRIPTION_MARKER,);
  },);
  if (found === undefined) {
    throw new CheckFailureError(
      `session ${sessionLabel}: no node describes a playing session, so the media card is not on screen; the tree`
        + ` holds ${labelsOnScreen(nodes,)}`,
    );
  }
  return found;
}

/**
 Match waits and taps against the same part of the accessibility tree.

 @param label - control or search result to find

 @param nodes - current tree in accessibility traversal order

 @returns visible matches in traversal order

 @example
 ```ts
 matchingNodes({ label: description('Settings',), nodes, },);
 ```
 */
export function matchingNodes(
  {
    label,
    nodes,
  }: {
    readonly label: LabelMatch;
    readonly nodes: readonly UiNode[];
  },
): readonly UiNode[] {
  /**
   The field identifies the search pane even when the deck repeats the track title.
   */
  const field = label.inSearchResults === true
    ? nodes.find(function isSearch(node,) {
      return node.className
        .endsWith('EditText',);
    },)
    : undefined;
  return nodes.filter(function matches(node,) {
    if (label.inSearchResults === true) {
      if (field === undefined)
        return false;
      /**
       The result starts under the field and overlaps its column on either display.
       */
      const { rect, } = node;
      /**
       Field bounds on this display after the keyboard hides.
       */
      const { rect: column, } = field;
      if ((rect.top < column.bottom)
        || (rect.left >= column.right)
        || (rect.right <= column.left))
        return false;
    }
    return labelMatches({
      label,
      node,
    },);
  },);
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
