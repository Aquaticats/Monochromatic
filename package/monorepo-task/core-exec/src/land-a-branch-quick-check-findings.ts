/**
 Reads the findings a red quick check reported, in the canonical form two worktrees can compare.

 A check whose red output cannot be matched finding for finding answers no list, so the landing keeps refusing it as
 before and says so.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  findingsOfCheck,
  NOT_COMPARABLE,
} from './land-a-branch-quick-check-finding-texts.ts';

//region The shapes the landing reads

/**
 One check's parsed result in the quick-checks report.

 `findings` is empty for a green check, one string per finding for a red check whose output can be compared, and absent for
 a red check whose output cannot be told apart safely.
 */
export type QuickCheckFindings = {
  readonly name: string;
  readonly red: boolean;
  readonly findings?: readonly string[];
};

/**
 One check block of the quick-checks report.
 */
type CheckBlock = {
  readonly name: string;
  readonly red: boolean;
  readonly reasons: readonly string[];
};

/**
 One check block while the report is still being read.
 */
type BuildingCheckBlock = {
  readonly name: string;
  readonly red: boolean;
  readonly reasons: string[];
};

/**
 One quick-checks result line.
 */
type ResultLine = {
  readonly name: string;
  readonly red: boolean;
};

//endregion The shapes the landing reads

//region Reading the report lines

/**
 The sign that a report line is not a quick-checks result line.
 */
const NO_RESULT: unique symbol = Symbol('a report row that did not start with a status word and seconds column',);

/**
 The words a quick-checks result line starts with.
 */
const RESULT_PREFIXES: readonly string[] = [
  'FAILED ',
  'passed ',
  'PASSED ',
  'cannot start ',
  'not needed ',
];

/**
 The count of characters in the report's two-space reason indent.
 */
const REASON_INDENT = 2;

/**
 Reads a quick-checks result line.

 @param line - one line of the report

 @returns the check's name and whether it is red, or {@link NO_RESULT} for any other line
 */
function resultLineOf(line: string,): ResultLine | typeof NO_RESULT {
  for (const prefix of RESULT_PREFIXES) {
    if (!line.startsWith(prefix,)) continue;
    /**
     The line after the status word, which starts with the seconds column.
     */
    const rest = line.slice(prefix.length,);
    /**
     Where the seconds column ends.
     */
    const space = rest.indexOf(' ',);
    if (space <= 0) return NO_RESULT;
    return {
      name: rest.slice(space + 1,),
      red: prefix.startsWith('FAILED',) || prefix.startsWith('cannot start',),
    };
  }
  return NO_RESULT;
}

/**
 Splits the quick-checks report into check blocks with the report lines kept under each check.

 @param output - what the quick-checks command printed

 @returns each check block in report order
 */
function checkBlocksOf(output: string,): readonly CheckBlock[] {
  /**
   The finished blocks.
   */
  const blocks: BuildingCheckBlock[] = [];
  for (const line of output.split('\n',)) {
    /**
     The result line this line is.
     */
    const result = resultLineOf(line,);
    if (result !== NO_RESULT) {
      blocks.push({
        name: result.name,
        red: result.red,
        reasons: [],
      },);
      continue;
    }
    if (!line.startsWith('  ',)) continue;
    /**
     The block still reading.
     */
    const current = blocks.at(-1,);
    if (current === undefined) continue;
    /**
     The reasons of the block still reading.
     */
    const { reasons, } = current;
    reasons.push(line.slice(REASON_INDENT,),);
  }
  return blocks;
}

/**
 The text to extract findings from: the check's whole log when the worktree holds it, or its report lines otherwise.

 @param worktree - the worktree the quick checks ran in

 @param reasons - the report lines under the check

 @returns the text and the worktree root that paths in it are relative to
 */
async function textOfCheck({
  worktree,
  reasons,
}: {
  readonly worktree: string;
  readonly reasons: readonly string[];
},): Promise<string> {
  /**
   The path the report names for the whole output, when it names one.
   */
  const wholeLine = reasons.find(function isWholeOutput(line: string,): boolean {
    return line.startsWith('whole output: ',);
  },);
  /**
   The prefix of the whole-output line.
   */
  const wholePrefix = 'whole output: ';
  if (wholeLine !== undefined) {
    /**
     The log's path relative to the worktree.
     */
    const relative = wholeLine.slice(wholePrefix.length,)
      .trim();
    try {
      return await readFile(
        join(
          worktree,
          relative,
        ),
        'utf8',
      );
    }
    catch (error) {
      // A stand-in quick-checks runner prints its findings without writing the log the real command writes.
      void String(error,);
    }
  }
  return reasons
    .filter(function isOutputLine(line: string,): boolean {
      return (!line.startsWith('$ ',)) && (!line.startsWith(wholePrefix,));
    },)
    .join('\n',);
}

//endregion Reading the report lines

//region Reading one quick-checks run

/**
 Reads every check result of one quick-checks run and extracts the findings of each red check whose output is comparable.

 @param output - what the quick-checks command printed

 @param worktree - the worktree it ran in

 @returns each check's name, whether it was red, and its canonical findings when they can be compared

 @example
 ```ts
 const results = await quickCheckFindingsOf({ output, worktree: '/r' });
 ```
 */
export async function quickCheckFindingsOf({
  output,
  worktree,
}: {
  readonly output: string;
  readonly worktree: string;
},): Promise<readonly QuickCheckFindings[]> {
  return await Promise.all(checkBlocksOf(output,)
    .map(async function findingsOfBlock(block: CheckBlock,): Promise<QuickCheckFindings> {
      if (!block.red) {
        return {
          name: block.name,
          red: false,
          findings: [],
        };
      }
      /**
       The check's output text.
       */
      const text = await textOfCheck({
        worktree,
        reasons: block.reasons,
      },);
      /**
       The check's canonical findings, or {@link NOT_COMPARABLE} when they cannot be compared safely.
       */
      const findings = findingsOfCheck({
        name: block.name,
        text,
        root: worktree,
      },);
      return findings === NOT_COMPARABLE
        ? {
          name: block.name,
          red: true,
        }
        : {
          name: block.name,
          red: true,
          findings,
        };
    },),);
}

//endregion Reading one quick-checks run
