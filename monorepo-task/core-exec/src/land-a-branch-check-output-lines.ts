/**
 Reads the quick-checks report and turns one check's output into comparable lines.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

//region The shapes

/**
 One check block of the quick-checks report.
 */
export type CheckBlock = {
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

//endregion The shapes

//region Report lines and output normalisation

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
 The shortest length of an ISO timestamp.
 */
const TIMESTAMP_MIN_LENGTH = 20;

/**
 Where an ISO timestamp has its first dash.
 */
const TIMESTAMP_DASH_INDEX = 4;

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

 @example
 ```ts
 checkBlocksOf(output);
 ```
 */
export function checkBlocksOf(output: string,): readonly CheckBlock[] {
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
 Tells whether a character can stand inside a word.

 @param character - the character to judge

 @returns whether it is a letter, a digit or an underscore
 */
function isWordCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_');
}

/**
 Replaces the worktree's absolute path with nothing, so two checkouts' output compares equal.

 @param value - a line of output

 @param root - the worktree the output was printed in

 @returns the text with the worktree prefix removed
 */
function withoutWorktree({
  value,
  root,
}: {
  readonly value: string;
  readonly root: string;
},): string {
  /**
   The worktree root without a trailing separator.
   */
  const bare = root.endsWith('/',)
    ? root.slice(
      0,
      -1,
    )
    : root;
  if (bare === '') return value;
  /**
   The root with a trailing separator, which the replacement also removes.
   */
  const prefix = `${bare}/`;
  return value
    .split(prefix,)
    .join('',)
    .split(bare,)
    .join('<worktree>',);
}

/**
 Takes ISO timestamps in brackets out of one output line.

 @param line - one output line

 @returns the line without its timestamps
 */
function withoutTimestamps(line: string,): string {
  /**
   The line with timestamps removed.
   */
  let result = '';
  /**
   Where the scan stands.
   */
  let at = 0;
  while (at < line.length) {
    /**
     The character at the cursor.
     */
    const character = line[at] ?? '';
    if (character === '[') {
      /**
       Where the bracket closes.
       */
      const close = line.indexOf(
        ']',
        at,
      );
      if (close !== (-1)) {
        /**
         What the brackets hold.
         */
        const inside = line.slice(
          at + 1,
          close,
        );
        if ((inside.length >= TIMESTAMP_MIN_LENGTH)
          && (inside[TIMESTAMP_DASH_INDEX] === '-')
          && inside.includes('T',)) {
          at = close + 1;
          continue;
        }
      }
    }
    result += character;
    at += 1;
  }
  return result;
}

/**
 Takes durations such as `12ms` or `3 s` out of one output line.

 @param line - one output line

 @returns the line without its durations
 */
function withoutDurations(line: string,): string {
  /**
   The line with durations removed.
   */
  let result = '';
  /**
   Where the scan stands.
   */
  let at = 0;
  while (at < line.length) {
    /**
     The character at the cursor.
     */
    const character = line[at] ?? '';
    /**
     The character before the cursor.
     */
    const previous = at === 0 ? '' : line[at - 1] ?? '';
    if (((character === '.') || ((character >= '0') && (character <= '9')))
      && (!isWordCharacter(previous,))) {
      /**
       Where the number ends.
       */
      let end = at;
      while (end < line.length) {
        /**
         The character of the number at this place.
         */
        const digit = line[end] ?? '';
        if ((digit === '.') || ((digit >= '0') && (digit <= '9'))) end += 1;
        else break;
      }
      /**
       Where the unit starts after the number and any spaces.
       */
      let unitAt = end;
      while ((unitAt < line.length) && (line[unitAt] === ' ')) unitAt += 1;
      /**
       The unit's letters.
       */
      const unit = line.slice(
        unitAt,
        unitAt + 2,
      );
      /**
       The count of unit characters this duration has.
       */
      const unitLength = unit === 'ms' ? 2 : 1;
      /**
       The character right after the unit.
       */
      const after = line[unitAt + unitLength] ?? '';
      if (((unit === 'ms') || (line[unitAt] === 's'))
        && (!isWordCharacter(after,))) {
        at = unitAt + unitLength;
        continue;
      }
    }
    result += character;
    at += 1;
  }
  return result;
}

/**
 Tells whether a line is a summary that only counts findings, so having more on `origin/main` changes it.

 @param line - one output line without its leading indentation

 @returns whether the line only counts findings
 */
function isFindingCountLine(line: string,): boolean {
  if (line.startsWith('::error::The lint printed ',) && line.includes(' finding(s); ',)) return true;
  if (line.startsWith('package test kinds: ',)
    && (line.includes(' finding(s) in ',) || line.includes(' foreign file read(s) no declaration names',))) return true;
  if (line.startsWith('test tasks: ',) && line.includes(' finding(s) over ',)) return true;
  // What that check says when it found nothing: a branch that adds a package adds tasks, and only the counts change.
  if (line.startsWith('test tasks: of ',) && line.includes(' tasks a job runs ',)) return true;
  return line.endsWith(' plugin bundle(s) are not what their source builds.',);
}

/**
 What the repository's Git program puts before each of its lines.
 */
const GIT_PROGRAM_PREFIX = 'monochromatic-git-policy-cli: ';

/**
 What the Git program calls a worktree somebody else's command left half made.
 */
const INTERRUPTED_ADD = 'an interrupted `git worktree add`';

/**
 Tells whether a line is the Git program's notice about a worktree another command left half made. Any Git command of a
 check can print it, at one moment and not at the next, and it says nothing about the branch.

 @param line - one output line without its leading indentation

 @returns whether the line is such a notice
 */
function isNoticeAboutAnotherWorktree(line: string,): boolean {
  return line.startsWith(GIT_PROGRAM_PREFIX,) && line.includes(INTERRUPTED_ADD,);
}

/**
 Tells whether a line only says how a check went along: which BUILD files were read, which smaller check passed, a step
 of Pants, or a notice of the Git program about another worktree. It reads differently for another range of commits or another moment, and it is no
 finding.

 @param line - one output line without its leading indentation

 @returns whether the line only reports progress
 */
function isProgressLine(line: string,): boolean {
  if (line.startsWith('BUILD files: ',)) return true;
  if (line.startsWith('quick check passed: ',)) return true;
  if (isNoticeAboutAnotherWorktree(line,)) return true;
  /**
   What stands after the time of day a Pants line starts with.
   */
  const [, level,] = line.split(' ',);
  return level === '[INFO]';
}

/**
 Turns one check's output into comparable lines, taking out what differs from a folder or a run.

 @param text - the check's output

 @param root - the worktree it ran in

 @returns the comparable non-empty lines

 @example
 ```ts
 canonicalLinesOf({ text, root: '/r' });
 ```
 */
export function canonicalLinesOf({
  text,
  root,
}: {
  readonly text: string;
  readonly root: string;
},): readonly string[] {
  /**
   The comparable lines read so far.
   */
  const lines: string[] = [];
  for (const raw of text.split('\n',)) {
    /**
     The line without trailing spaces.
     */
    const trimmed = raw.trimEnd();
    if (trimmed === '') continue;
    /**
     The line with the worktree path removed.
     */
    const relative = withoutWorktree({
      value: trimmed,
      root,
    },);
    /**
     The line without timestamps.
     */
    const timed = withoutTimestamps(relative,);
    /**
     The line without timestamps and durations.
     */
    const normalised = withoutDurations(timed,);
    /**
     The line without leading spaces, for recognising structural lines.
     */
    const head = normalised.trimStart();
    if (head.startsWith('whole output: ',)) continue;
    if (isFindingCountLine(head,) || isProgressLine(head,)) continue;
    lines.push(normalised,);
  }
  return lines;
}

/**
 The text to compare from a check: its whole log when the worktree holds it, or its report lines otherwise.

 @param worktree - the worktree the quick checks ran in

 @param reasons - the report lines under the check

 @returns the text that holds the check's output

 @example
 ```ts
 await textOfCheck({ worktree: '/r', reasons });
 ```
 */
export async function textOfCheck({
  worktree,
  reasons,
}: {
  readonly worktree: string;
  readonly reasons: readonly string[];
},): Promise<string> {
  /**
   The prefix of the whole-output line.
   */
  const wholePrefix = 'whole output: ';
  /**
   The path the report names for the whole output, when it names one.
   */
  const wholeLine = reasons.find(function isWholeOutput(line: string,): boolean {
    return line.startsWith(wholePrefix,);
  },);
  if (wholeLine !== undefined) {
    /**
     The log's path relative to the worktree.
     */
    const relative = wholeLine.slice(wholePrefix.length,)
      .trim();
    return await readFile(
      join(
        worktree,
        relative,
      ),
      'utf8',
    );
  }
  return reasons
    .filter(function isOutputLine(line: string,): boolean {
      return (!line.startsWith('$ ',)) && (!line.startsWith(wholePrefix,));
    },)
    .join('\n',);
}

//endregion Report lines and output normalisation
