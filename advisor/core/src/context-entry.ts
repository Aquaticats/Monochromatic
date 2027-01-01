/**
 Converts session entries into the Advisor-visible agent messages.
 
 @module
 */

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';
import {
  ADVISOR_MESSAGE_TYPE,
  ADVISOR_TOOL_NAME,
} from './constants.ts';
import type {
  AdvisorAgentMessage,
  AdvisorSessionEntry,
} from './ports.ts';

//region Entry conversion

/**
 Sentinel returned by {@link entryToMessage} / {@link filterMessage} when a session
 entry contributes no message to Advisor context (filtered Advisor artifact,
 current tool call, or empty content). A `unique symbol`; callers narrow with
 `=== MESSAGE_EXCLUDED`.
 */
export const MESSAGE_EXCLUDED: unique symbol = Symbol('advisor/current message excluded from context',);

/**
 Convert one session entry to an Advisor-visible agent message.
 
 @param entry - session entry to convert
 
 @param includePriorAdvisorResults - whether prior Advisor results should remain visible
 
 @param currentToolCallId - current Advisor tool call id to omit
 
 @returns Advisor-visible agent message, if entry should be included

 @example
 ```typescript
 const message = entryToMessage({ entry, includePriorAdvisorResults: true });
 ```
 */
export function entryToMessage(
  {
    entry,
    includePriorAdvisorResults,
    currentToolCallId,
  }: {
    readonly entry: ForeignBorrowed<AdvisorSessionEntry>;
    readonly includePriorAdvisorResults: boolean;
    readonly currentToolCallId?: string;
  },
): ForeignBorrowed<AdvisorAgentMessage> | typeof MESSAGE_EXCLUDED {
  if (entry.type
    === 'message') {
    return filterMessage({
      message: entry.message,
      includePriorAdvisorResults,
      ...(currentToolCallId === undefined ? {} : { currentToolCallId, }),
    },);
  }

  if (entry.type
    === 'compaction') {
    return {
      role: 'compactionSummary',
      summary: entry.summary,
      tokensBefore: entry.tokensBefore,
      timestamp: new Date(entry.timestamp,).getTime(),
    };
  }

  if (entry.type
    === 'branch_summary') {
    return {
      role: 'branchSummary',
      summary: entry.summary,
      fromId: entry.fromId,
      timestamp: new Date(entry.timestamp,).getTime(),
    };
  }

  if (entry.type
    === 'custom_message') {
    if ((!includePriorAdvisorResults) && (entry.customType
      === ADVISOR_MESSAGE_TYPE))
      return MESSAGE_EXCLUDED;
    return {
      role: 'custom',
      customType: entry.customType,
      content: entry.content,
      display: entry.display,
      details: entry.details,
      timestamp: new Date(entry.timestamp,).getTime(),
    };
  }

  return MESSAGE_EXCLUDED;
}

/**
 Filter current or prior Advisor artifacts from one message when needed.
 
 @param message - agent message to filter
 
 @param includePriorAdvisorResults - whether prior Advisor results should remain visible
 
 @param currentToolCallId - current Advisor tool call id to omit
 
 @returns filtered message, if message should be included

 @example
 ```typescript
 const message = filterMessage({ message, includePriorAdvisorResults: false });
 ```
 */
export function filterMessage(
  {
    message,
    includePriorAdvisorResults,
    currentToolCallId,
  }: ForeignBorrowed<Readonly<{
    message: AdvisorAgentMessage;
    includePriorAdvisorResults: boolean;
    currentToolCallId?: string;
  }>>,
): ForeignBorrowed<AdvisorAgentMessage> | typeof MESSAGE_EXCLUDED {
  if (message.role
    === 'toolResult') {
    if ((currentToolCallId !== undefined) && (message.toolCallId
      === currentToolCallId))
      return MESSAGE_EXCLUDED;
    if ((!includePriorAdvisorResults) && (message.toolName
      === ADVISOR_TOOL_NAME))
      return MESSAGE_EXCLUDED;
    return message;
  }

  if (message.role
    !== 'assistant')
    return message;

  /**
   Assistant content with current Advisor placeholder tool call omitted.
   */
  const content: (typeof message.content)[number][] = [];
  for (const block of message.content) {
    /**
     Whether current block is active Advisor placeholder omitted from context.
     */
    const isCurrentAdvisorCall = (block.type
      === 'toolCall')
      && (block.name
        === ADVISOR_TOOL_NAME)
      && (block.id
        === currentToolCallId);
    if (!isCurrentAdvisorCall)
      content[content.length] = block;
  }
  if (content.length
    === 0)
    return MESSAGE_EXCLUDED;
  return {
    ...message,
    content,
  };
}

//endregion Entry conversion
