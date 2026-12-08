/**
 Rounds 1 and 6 of the crate split, read out of the crate's own code: the named changes of step 2 that round 1 places and
 re-points, and the re-exports outside an index file that round 6 deletes the last of.
 */
import { basename, } from 'node:path';

import {
  reExportedPathOf,
  textOutsideItsCommentsAndLiterals,
} from './the-crate-split-rounds-left-code-scans.ts';
import { moduleShapeOf, } from './the-crate-split-rounds-left-inline-modules-in-a-text.ts';
import { reExportsANameOfAnInlineModule, } from './the-crate-split-rounds-left-whether-a-path-stays-inside-a-body.ts';
import { linesOf, } from './the-crate-split-rounds-left-lines.ts';
import {
  type CrateSources,
  INDEX_FILE_NAMES,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';

/**
 The changes of the plan's step 2 that round 1 places and re-points, each read by the name the tree spells.

 They are read by name and never by path, because round 7 moves every file again: a round that read done stays done when
 its reading names the item rather than the file the item sat in.
 */
const STEP_TWO_CHANGES: readonly string[] = [
  'worktree_command_facts',
  'copy_file_exclusive',
  'rename_noreplace',
  'engine_failure_hint',
  'push_hint_field',
];

/**
 Round 1, `refactor/git-policy-cli-split-single-item-moves`: the rest of step 2.

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when every named change of step 2 is somewhere in the crate's code

 @example
 ```ts
 const reading = roundOne({ sources });
 ```
 */
export function roundOne({
  sources,
}: {
  readonly sources: CrateSources;
},): RoundReading {
  /**
   The names no source file of the crate spells, which is what a not-done reading lists.
   */
  const absent = STEP_TWO_CHANGES.filter(function missing(name) {
    for (const text of sources.texts
      .values()) {
      if (text.includes(name,))
        return false;
    }
    return true;
  },);
  return {
    number: 1,
    round: 'split-single-item-moves',
    done: absent.length === 0,
    read: {
      count: sources.sources
        .length,
      noun: 'source files',
    },
    reason: absent.length === 0
      ? `every one of the ${String(STEP_TWO_CHANGES.length,)} named changes of step 2 is in the code`
      : `${String(absent.length,)} of ${String(STEP_TWO_CHANGES.length,)} named changes are absent: ${
        absent.join(', ',)
      }`,
  };
}

/**
 Round 6, `refactor/git-policy-cli-split-flat-re-exports`: step 6's deletion of the flat re-exports.

 Two lines are no re-export of another file's name and are not counted: a line inside a string, raw string, character
 literal or comment, which is the text a fixture is given or a note about it rather than a statement, and a path that
 stays inside the module bodies this file declares around the line, which names no other file and cannot go. The rule
 for the second is in `reExportsANameOfAnInlineModule`'s own doc.

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when no file but an index file re-exports a name

 @example
 ```ts
 const reading = roundSix({ sources });
 ```
 */
export function roundSix({
  sources,
}: {
  readonly sources: CrateSources;
},): RoundReading {
  /**
   The re-export lines that stand outside an index file, and the files that hold them.
   */
  const found = {
    lines: 0,
    files: 0,
  };
  for (const [path, text] of sources.texts) {
    if (INDEX_FILE_NAMES.includes(basename(path,),))
      continue;
    /**
     The file's text with its comments and its literals blanked, which is the code the round reads.
     */
    const code = textOutsideItsCommentsAndLiterals({ text, },);
    /**
     The `mod` declarations this file's code writes, with the body each stands in and the body it opens, the body each
     of its lines starts in, and the `macro_rules!` bodies its bodies hold.
     */
    const shape = moduleShapeOf({ text: code, },);
    /**
     How many re-export lines this file writes of another file's names.
     */
    const here = linesOf({ text: code, },)
      .filter(function reExports(
        line,
        index,
      ) {
        /**
         The path the line re-exports, with the place in the code it begins at, because a brace list may run past the
         line's own end.
         */
        const written = reExportedPathOf(line,);
        if (written.at === undefined)
          return false;
        return !reExportsANameOfAnInlineModule({
          code,
          at: (shape.offsetOfLine[index] ?? 0) + written.at,
          enclosing: shape.enclosingOfLine[index] ?? (-1),
          shape,
        },);
      },)
      .length;
    if (here === 0)
      continue;
    found.lines += here;
    found.files += 1;
  }
  return {
    number: 6,
    round: 'split-flat-re-exports',
    done: found.lines === 0,
    read: {
      count: sources.sources
        .length,
      noun: 'source files',
    },
    reason: found.lines === 0
      ? 'no re-export stands outside an index file'
      : `${String(found.lines,)} re-export lines in ${String(found.files,)} files stand outside an index file`,
  };
}
