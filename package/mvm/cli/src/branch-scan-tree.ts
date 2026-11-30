/**
 The machines that are alive, counted over everything the branch carries rather
 than over the lines it adds.

 A branch publishes its whole tree, and a label can stand in a file the branch adds
 nothing to: one round's own evidence, committed while its own machine was alive and
 pushed before the live-label class of `./branch-scan.ts` ever reads an added line;
 or one of `main`'s six kept listings, which a branch carries along untouched. So
 this read asks git one question the diff cannot: which files of this tree hold the
 name of a machine that stands now.

 The names never reach the output. git prints a line of the file beside the name it
 matched, and only the file and the line are kept, because printing the line would
 publish the very label the read reported.

 @module
 */

import {
  CommandFailedError,
} from './spawn-errors.ts';
import { spawn, } from './spawn.ts';

//region What git grep answers

/**
 Where one line of the branch's tree holds a machine's name.
 */
export type TreeLabelPlace = {
  /**
   The file the line stands in, relative to the branch's top.
   */
  readonly path: string;
  /**
   The line, numbered as the file numbers it.
   */
  readonly line: number;
};

/**
 What tells one part of a `git grep` answer line from the next: git writes
 `<revision>:<path>:<line>:<text>`, and the text is the only part this module drops.
 */
const ANSWER_SEPARATOR = ':';

/**
 The most hexadecimal digits a `git grep` line number may hold, which is what keeps
 a path that carries a colon from reading as the line number.
 */
const LINE_NUMBER_DIGITS = 9;

/**
 Whether a string is a line number git wrote.
 
 @param text - one part of an answer line
 
 @returns whether it is digits only, of a line number's length

 @example
 ```ts
 isALineNumber('37');   // true
 isALineNumber('a.txt'); // false
 ```
 */
function isALineNumber(text: string,): boolean {
  if (text.length === 0) return false;
  if (text.length > LINE_NUMBER_DIGITS) return false;
  for (const character of text) {
    if ((character < '0') || (character > '9')) return false;
  }
  return true;
}

/**
 The files and lines one `git grep` answer names, with the matched text dropped.
 
 @param grepAnswer - what `git grep --line-number` printed

 @param revision - the revision its lines begin with
 
 @returns one place per answer line, with no text of the file kept

 @example
 ```ts
 treeLabelPlacesIn({ grepAnswer: 'HEAD:doc/a.txt:3:zz-live-one active', revision: 'HEAD' });
 // [{ path: 'doc/a.txt', line: 3 }]
 ```
 */
export function treeLabelPlacesIn({
  grepAnswer,
  revision,
}: {
  readonly grepAnswer: string;
  readonly revision: string;
},): readonly TreeLabelPlace[] {
  /**
   The places found so far, in the order git printed them.
   */
  const places: TreeLabelPlace[] = [];
  for (const answerLine of grepAnswer.split('\n',)) {
    if (answerLine === '') continue;
    if (!answerLine.startsWith(`${revision}${ANSWER_SEPARATOR}`,)) continue;
    /**
     What follows the revision and its own separator.
     */
    const rest = answerLine.slice(revision.length + ANSWER_SEPARATOR.length,);
    /**
     Where the path ends, which is the first part that is a line number.
     */
    const parts = rest.split(ANSWER_SEPARATOR,);
    /**
     The path found so far, built from every part before the line number, because a
     path may itself hold a colon.
     */
    const pathParts: string[] = [];
    for (const part of parts) {
      if (isALineNumber(part,)) {
        places.push({
          path: pathParts.join(ANSWER_SEPARATOR,),
          line: Number(part,),
        },);
        break;
      }
      pathParts.push(part,);
    }
  }
  return places;
}

//endregion What git grep answers

//region Reading the branch's tree

/**
 How long the read of the branch's tree may take: it walks every file the branch
 carries, and a round waits for it before a push.
 */
const TREE_READ_MILLISECONDS = 300_000;

/**
 What to tell a caller whose git is missing.
 */
const GIT_REMEDY = 'install git and put it on PATH';

/**
 What status `git grep` ends with when the tree holds none of the names, which is no
 failure.
 */
const NO_MATCH_STATUS = 1;

/**
 Reads every line of the branch's tree that holds the name of a machine that stands
 now.
 
 @param names - every label the listing holds

 @param repo - the folder git reads in, which is the top of the checkout the scan was
 started in: the read then covers the branch's whole tree, and this repository's
 wrapper accepts the command (`./folder-git-reads-run-in.ts`)

 @param revision - the revision to read
 
 @returns each place a standing machine's name stands at, and no text of the file
 
 @throws Error when git cannot answer, or does not know the revision

 @example
 ```ts
 await placesHoldingLiveNames({ repo: '/work/tree', revision: 'HEAD', names: ['yd-01'] });
 ```
 */
export async function placesHoldingLiveNames({
  names,
  repo,
  revision,
}: {
  readonly names: readonly string[];
  readonly repo: string;
  readonly revision: string;
},): Promise<readonly TreeLabelPlace[]> {
  if (names.length === 0) return [];
  try {
    /**
     What git printed: one line per match, with the file, the line and the text.
     */
    const answer = await spawn({
      args: [
        '-C',
        repo,
        'grep',
        '--line-number',
        '--fixed-strings',
        '--word-regexp',
        '--no-color',
        ...names.flatMap(function asAPattern(name,) {
          return [
            '-e',
            name,
          ];
        },),
        revision,
        '--',
        '.',
      ],
      command: 'git',
      deadlineMs: TREE_READ_MILLISECONDS,
      notFoundRemedy: GIT_REMEDY,
    },);
    return treeLabelPlacesIn({
      grepAnswer: answer,
      revision,
    },);
  }
  catch (error) {
    if (!(error instanceof CommandFailedError)) throw error;
    if (error.exitCode === NO_MATCH_STATUS) return [];
    throw error;
  }
}

//endregion Reading the branch's tree
