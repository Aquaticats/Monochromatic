/**
 The one line the watch prints when a program under an agent has kept more processors busy than the bars allow.

 @module
 */

import type { BusyProcessBars, } from './busy-process-constants.ts';
import { MILLISECONDS_PER_SECOND, } from './driver-constants.ts';
import { durationTextOf, } from './duration-text-of.ts';
import type { ProgramUnderARun, } from './programs-under-a-pi-run.ts';
import type { RunningPiUnit, } from './running-pi-units.ts';

/**
 How much of the masked command line a line prints, so one line stays one line.
 */
export const BUSY_COMMAND_CHARACTERS = 300;

/**
 A program inside the bars, as a symbol so no line can be mistaken for it.
 */
export const NO_BUSY_PROGRAM: unique symbol = Symbol('program stays inside the processor bars, so there is nothing to report',);

/**
 Reads an average as a line prints it, with at most one decimal place.

 @param averageProcessors - the average number of processors

 @returns the average as text

 @example
 ```ts
 const shown = averageProcessorsTextOf(16.643,);
 ```
 */
export function averageProcessorsTextOf(averageProcessors: number,): string {
  /**
   The average rounded to one decimal place.
   */
  const rounded = Number(averageProcessors.toFixed(1,),);
  return String(rounded,);
}

/**
 Cuts a command line to one line of the printed width.

 @param command - the command line, already masked and flattened

 @returns the command line, with an ellipsis when it was longer than the width

 @example
 ```ts
 const shown = cutCommandTextOf('node a long command');
 ```
 */
function cutCommandTextOf(command: string,): string {
  return (command.length <= BUSY_COMMAND_CHARACTERS)
    ? command
    : `${command.slice(
      0,
      BUSY_COMMAND_CHARACTERS,
    )}...`;
}

/**
 Says whether a character is whitespace.

 @param character - the character

 @returns whether it is a space, tab or line break

 @example
 ```ts
 const blank = isBlankCharacter(' ');
 ```
 */
function isBlankCharacter(character: string,): boolean {
  return (character === ' ')
    || (character === '\t')
    || (character === '\n')
    || (character === '\r')
    || (character === '\f')
    || (character === '\v');
}

/**
 Flattens whitespace in a command line so the finding stays one line.

 @param text - the command line

 @returns the text with every run of whitespace replaced by one space

 @example
 ```ts
 const flat = flattenedCommandOf({ text: 'bash -c\n  echo hi', });
 ```
 */
function flattenedCommandOf({
  text,
}: {
  readonly text: string;
},): string {
  /**
   The characters kept so far, with no run of spaces.
   */
  const kept: string[] = [];
  for (const character of text) {
    if (isBlankCharacter(character,)) {
      if (kept.at(-1,) !== ' ') {
        kept.push(' ',);
      }
      continue;
    }
    kept.push(character,);
  }
  return kept.join('',)
    .trim();
}

/**
 Names one spinning program in the line a reader acts on, or answers {@link NO_BUSY_PROGRAM} when it is inside the bars.

 @param unit - the run going now

 @param program - the program past the bars

 @param bars - the two bars to judge it against

 @param maskText - the masking a command line goes through

 @param where - the folder text a line about this run ends with

 @returns the line, or {@link NO_BUSY_PROGRAM}

 @example
 ```ts
 const line = busyProgramLineOf({ unit, program, bars, maskText: text => text, where: '/runs/a-1', });
 ```
 */
export function busyProgramLineOf({
  unit,
  program,
  bars,
  maskText,
  where,
}: {
  readonly unit: RunningPiUnit;
  readonly program: ProgramUnderARun;
  readonly bars: BusyProcessBars;
  readonly maskText: (text: string) => string;
  readonly where: string;
},): string | typeof NO_BUSY_PROGRAM {
  if ((program.averageProcessors <= bars.averageProcessors)
    || (program.elapsedSeconds <= bars.seconds)) {
    return NO_BUSY_PROGRAM;
  }
  /**
   The command line with secrets taken out and whitespace flattened.
   */
  const command = flattenedCommandOf({ text: maskText(program.command,), },);
  return `SPINNING ${unit.unitName}: pid ${String(program.pid,)} ${program.program} up ${durationTextOf(program.elapsedSeconds * MILLISECONDS_PER_SECOND,)} at ${averageProcessorsTextOf(program.averageProcessors,)} processors on average: ${cutCommandTextOf(command,)}; ${where}`;
}
