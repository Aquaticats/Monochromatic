/**
 Joining the opening, a whole-message fit's kept items with its omission marker,
 and the closing into the one text the reviewer reads.

 @module
 */

import type { WholeMessageOmission, } from '@monochromatic-dev/advisor-evidence-size/ts';

import {
  frameLine,
  framedBlock,
  type FrameField,
} from './serialized-conversation-frame.ts';
import type {
  JoinSerializedConversationOptions,
} from './serialized-conversation-types.ts';

//region Public API

/**
 Join the serialized opening, the entries a fit kept with its marker, and the closing.

 An item entry contributes its own framed text unchanged. An omission entry is
 wrapped in nonce-bearing `OMITTED MIDDLE` frame lines around the cutter's own
 marker text, so conversation content holding the same marker text cannot pass
 for the fit's marker.

 @param serialized - serialized parts whose opening, nonce and closing frame the result

 @param fit - whole-message fit the joined text follows

 @returns one text with opening, kept entries in order, omission marker and closing

 @example
 ```ts
 joinSerializedConversation({ serialized, fit });
 ```
 */
function joinSerializedConversation({
  serialized,
  fit,
}: JoinSerializedConversationOptions,): string {
  /**
   Sections of the joined text in reading order.
   */
  const sections: string[] = [serialized.opening,];
  for (const entry of fit.entries) {
    if (entry.kind === 'item') {
      sections.push(entry.item
        .text,);
      continue;
    }
    sections.push(frameOmissionEntry({
      entry,
      frameNonce: serialized.frameNonce,
    },),);
  }
  sections.push(serialized.closing,);
  return sections.join('\n',);
}

//endregion Public API

//region Omission frame

/**
 Wrap the cutter's omission marker in nonce-bearing frame lines.

 @param entry - omission marker entry returned by `fitWholeMessages`

 @param frameNonce - nonce every frame line of this text carries

 @returns framed omission marker text
 */
function frameOmissionEntry({
  entry,
  frameNonce,
}: {
  readonly entry: WholeMessageOmission;
  readonly frameNonce: string;
},): string {
  /**
   Counts the marker reports, also carried on its frame lines.
   */
  const fields: readonly FrameField[] = [
    [
      'omittedItems',
      entry.omittedItems,
    ],
    [
      'omittedChars',
      entry.omittedChars,
    ],
  ];
  return framedBlock({
    beginLine: frameLine({
      tag: 'OMITTED MIDDLE BEGIN',
      frameNonce,
      fields,
    },),
    content: entry.text,
    endLine: frameLine({
      tag: 'OMITTED MIDDLE END',
      frameNonce,
      fields,
    },),
  },);
}

//endregion Omission frame

export { joinSerializedConversation, };
