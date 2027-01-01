/**
 Running `terminal-recorder compare`.
 */

import { readFile, } from 'node:fs/promises';

import type { ParsedCommand, } from './cli-arguments.ts';
import { compareCasts, } from './compare.ts';
import { defaultRecordingImage, } from './recording-image.ts';
import {
  castOfShownText,
  createShownTextReader,
} from './shown-cast-text.ts';

/**
 Compares what the terminals of two casts show, for casts whose prompts drew
 their late parts at other moments.

 @param left - text of the left cast

 @param right - text of the right cast

 @param leftName - name of the left cast in the report

 @param rightName - name of the right cast in the report

 @returns comparison result
 */
async function compareShownText({
  left,
  right,
  leftName,
  rightName,
}: {
  readonly left: string;
  readonly right: string;
  readonly leftName: string;
  readonly rightName: string;
},): Promise<ReturnType<typeof compareCasts>> {
  /**
   Reads what the terminal shows in a cast.
   */
  const readShownText = createShownTextReader({ image: await defaultRecordingImage(), },);
  return compareCasts({
    left: castOfShownText({
      castText: left,
      shownText: await readShownText(left,),
    },),
    right: castOfShownText({
      castText: right,
      shownText: await readShownText(right,),
    },),
    leftName,
    rightName,
  },);
}

/**
 Runs `compare`.

 @param command - parsed compare command

 @returns 0 on match, 1 on a difference

 @example
 ```ts
 await runCompare({ command: 'compare', leftPath: 'a.cast', rightPath: 'b.cast' });
 ```
 */
export async function runCompare(
  command: Extract<ParsedCommand, { command: 'compare' }>,
): Promise<number> {
  /**
   Cast texts read for both sides of the comparison.
   */
  const [left, right,] = await Promise.all([
    readFile(
      command.leftPath,
      'utf8',
    ),
    readFile(
      command.rightPath,
      'utf8',
    ),
  ],);
  /**
   Names of both casts in the report.
   */
  const castNames = {
    leftName: command.leftPath,
    rightName: command.rightPath,
  };
  /**
   Comparison of the raw output, which needs no container.
   */
  const rawComparison = compareCasts({
    left,
    right,
    ...castNames,
  },);
  /**
   Comparison that decides: equal raw output, or else what the terminals show.
   */
  const comparison = rawComparison.equal
    ? rawComparison
    : await compareShownText({
      left,
      right,
      ...castNames,
    },);
  if (comparison.equal) {
    console.log(`match: ${comparison.report}`,);
    return 0;
  }
  console.error(`changed: ${comparison.report}`,);
  return 1;
}
