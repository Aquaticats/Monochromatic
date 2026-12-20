/**
 Framed poll-event block carrying the envelopes a `poll_events` attachment
 delivered beside a `Poll` tool result.

 @module
 */

import type { PollEventsFromAttachment, } from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';

import {
  FRAME_FIELD_ABSENT,
  frameLine,
  framedBlock,
  type FrameField,
} from './serialized-conversation-frame.ts';

//region Public API

/**
 Render the poll events a `poll_events` attachment delivered beside a `Poll` result.

 @param pollEvents - attachment provenance and envelopes

 @param messageIndex - one-based conversation position of the message

 @param frameNonce - nonce every frame line of this text carries

 @returns framed events block with one frame per envelope

 @example
 ```ts
 renderPollEventsBlock({ pollEvents: attachmentEvents, messageIndex: 1, frameNonce: 'nonce' });
 ```
 */
function renderPollEventsBlock({
  pollEvents,
  messageIndex,
  frameNonce,
}: {
  readonly pollEvents: PollEventsFromAttachment;
  readonly messageIndex: number;
  readonly frameNonce: string;
},): string {
  /**
   Count of envelopes this events block holds.
   */
  const eventCount = pollEvents.envelopes
    .length;
  /**
   Fields naming the attachment the envelopes came from.
   */
  const fields: readonly FrameField[] = [
    [
      'item',
      messageIndex,
    ],
    [
      'source',
      pollEvents.source,
    ],
    [
      'attachmentUuid',
      pollEvents.attachmentUuid ?? FRAME_FIELD_ABSENT,
    ],
    [
      'eventCount',
      eventCount,
    ],
  ];
  /**
   One framed block per event envelope.
   */
  const eventBlocks = pollEvents.envelopes
    .map(function renderEvent(
      envelope: string,
      index: number,
    ): string {
    /**
     Zero-based index of the envelope turned into a one-based event number.
     */
      const eventNumber = index + 1;
    /**
     Fields naming one event in the block.
     */
      const eventFields: readonly FrameField[] = [
        [
          'item',
          messageIndex,
        ],
        [
          'event',
          eventNumber,
        ],
        [
          'eventCount',
          eventCount,
        ],
      ];
      return framedBlock({
        beginLine: frameLine({
          tag: 'TOOL EVENT BEGIN',
          frameNonce,
          fields: eventFields,
        },),
        content: envelope,
        endLine: frameLine({
          tag: 'TOOL EVENT END',
          frameNonce,
          fields: eventFields,
        },),
      },);
    },);
  return [
    frameLine({
      tag: 'TOOL RESULT EVENTS BEGIN',
      frameNonce,
      fields,
    },),
    ...eventBlocks,
    frameLine({
      tag: 'TOOL RESULT EVENTS END',
      frameNonce,
      fields,
    },),
  ].join('\n',);
}

//endregion Public API

export { renderPollEventsBlock, };
