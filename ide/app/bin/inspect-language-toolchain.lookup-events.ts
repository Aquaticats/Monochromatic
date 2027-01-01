// Reads labeled lookup events, hover replies and notices from a toolchain lookup run.
import { assertLookupEvent } from './inspect-language-toolchain.lookup-event-guard.ts';
import { parseJsonAs } from './json-boundary.ts';
import {
  type LookupEvent,
  noticeText
} from './inspect-language-toolchain.snapshots-and-results.ts';

/**
 Parses a lookup program's output into its steps, hover text and notice.
 
 @param stdout - the lookup program's standard output
 
 @returns the recorded steps, joined hover text and notice text
 
 @internal
 */
export function readLookupEvents(stdout: string): {
  readonly steps: readonly LookupEvent[];
  readonly hover: string;
  readonly notice: string
} {
  /**
   The parsed events.
   */
  const events = stdout.split('\n')
    .filter(Boolean)
    .map(function mapLine(line): LookupEvent { return parseJsonAs({
      text: line,
      guard: assertLookupEvent
    }); });
  /**
   The recorded steps.
   */
  const steps = events.filter(function filterEvent(event) {
    return event.step !== undefined; 
  });
  /**
   The reply records.
   */
  const replies = events.flatMap(function flatMapEvent(event) {
    return (event.reply ? [event.reply] : []); 
  });
  /**
   The joined hover text.
   */
  const hover = replies.map(function mapReply(reply) {
    return reply.outcome
      .text
      ?? '';
  })
    .join('\n');
  return {
    steps,
    hover,
    notice: noticeText(events)
  };
}
