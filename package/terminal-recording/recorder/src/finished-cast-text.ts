/**
 Turning the cast asciinema wrote into the one a package keeps.

 A bash recording gets the colors of its typed commands. Recording and replay
 both finish their casts here, so the replay check compares two finished ones.
 */

import {
  colorTypedBashCommands,
  type BashCommandPartsReader,
} from './bash-command-coloring.ts';
import {
  parseCast,
  type CastEvent,
} from './cast.ts';
import type { Scenario, } from './scenario.ts';

/**
 Whether a cast line holds an event, which every line but an empty one does.

 @param line - cast line after the header

 @returns whether the cast parser reads an event from it
 */
function isEventLine(line: string,): boolean {
  return line.length > 0;
}

/**
 Writes an event line with other text, keeping its time as asciinema wrote it.

 @param line - event line

 @param event - event with its new text

 @returns event line with the new text
 */
function lineWithText({
  line,
  event,
}: {
  readonly line: string;
  readonly event: CastEvent;
},): string {
  return `${line.slice(
    0,
    line.indexOf(',',),
  )}, ${JSON.stringify(event.code,)}, ${JSON.stringify(event.data,)}]`;
}

/**
 Finishes one recorded cast.

 @param castText - cast text asciinema wrote

 @param scenario - scenario that was recorded

 @param readBashCommandParts - names the parts of typed bash commands

 @returns cast text to keep or to compare

 @throws CastFormatError when the cast is malformed

 @example
 ```ts
 const text = await finishedCastText({ castText, scenario, readBashCommandParts });
 ```
 */
export async function finishedCastText({
  castText,
  scenario,
  readBashCommandParts,
}: {
  readonly castText: string;
  readonly scenario: Scenario;
  readonly readBashCommandParts: BashCommandPartsReader;
},): Promise<string> {
  if ((scenario.shell ?? 'bash') !== 'bash')
    return castText;
  /**
   Events as asciinema wrote them.
   */
  const { events, } = parseCast(castText,);
  /**
   The same events with typed commands in color.
   */
  const colored = await colorTypedBashCommands({
    events,
    steps: scenario.steps,
    readParts: readBashCommandParts,
  },);
  /**
   Place of the next event.
   */
  const next = { event: 0, };
  return castText.split('\n',)
    .map(function finishLine(
      line,
      index,
    ): string {
      if ((index === 0) || (!isEventLine(line,)))
        return line;
      /**
       Event of this line after coloring.
       */
      const event = colored[next.event];
      /**
       Event of this line as asciinema wrote it.
       */
      const before = events[next.event];
      next.event += 1;
      return (event === undefined) || (event === before)
        ? line
        : lineWithText({
          line,
          event,
        },);
    },)
    .join('\n',);
}
