/**
 Reads the deletion drafts one command spelling produces.
 
 @module
 */

import {
  type DeletionProgram,
  deletionTargetsOf,
  type DeletionTarget,
  FIND_DELETE_ACTION,
  findDeletesThePathsItFound,
  NO_DELETION_PROGRAM,
} from './deletion-programs.ts';
import {
  type DeletionFindingDraft,
  deletionFindingDrafts,
} from './deletion-target-findings.ts';
import type { SourceRead, } from './deletion-source-read.ts';

//region Constants

/**
 Character a quote-free raw word keeps where an expansion stood.
 */
const DOLLAR_SIGN = '$';

/**
 Character that runs the text it encloses as a command.
 */
const BACKTICK = '`';

//endregion Constants

//region Predicates

/**
 Reports whether a quote-free raw word carries an expansion.
 
 Raw words keep no quotes,
 so a single-quoted `$d` reaches this reader as an expansion it cannot tell
 from an unquoted one.
 
 @param word - word from a raw word run
 
 @returns whether the word spells a dollar sign or a backtick
 
 @example
 ```ts
 rawWordCarriesExpansion('$d'); // true
 ```
 */
function rawWordCarriesExpansion(word: string,): boolean {
  return word.includes(DOLLAR_SIGN,)
    || word.includes(BACKTICK,);
}

/**
 Reads the words one deletion command would delete, with their spellings.
 
 @param argSources - the program's own words, without its name
 
 @param optionsWithValue - options whose value is the next word
 
 @returns targets in source order
 
 @example
 ```ts
 deletionTargetsFromSources({ argSources: [{ value: '-rf', sourceText: '-rf' }, { value: '/x', sourceText: '/x' }], optionsWithValue: new Set() });
 ```
 */
function deletionTargetsFromSources({
  argSources,
  optionsWithValue,
}: {
  readonly argSources: readonly DeletionTarget[];
  readonly optionsWithValue: ReadonlySet<string>;
},): readonly DeletionTarget[] {
  return deletionTargetsOf({
    words: argSources,
    optionsWithValue,
  },);
}

//endregion Predicates

//region Command reads

//endregion Predicates

//region Deletion drafts

/**
 Reads the deletion drafts one command line produces.
 
 A program that deletes has its own targets judged,
 and `find` is judged by its `-delete` action instead,
 because the paths that action deletes are never written in the command.
 
 @param program - program specification when the command word deletes, else the sentinel
 
 @param programWord - word naming that program
 
 @param programSources - the program's own words, with their source spellings
 
 @param words - innermost program words, program first
 
 @param read - source text the command was read from
 
 @param wrapsPathsFromOutside - whether a wrapper hands this program the paths it read
 
 @param carriesExpansion - decides whether one written spelling is computed
 
 @returns drafts the deletion checks named, empty when this command deletes nothing
 
 @example
 ```ts
 deletionDraftsOfCommand({ program, programWord: 'rm', programSources: [], words: ['rm'], read, wrapsPathsFromOutside: false, carriesExpansion: shellWordCarriesExpansion });
 ```
 */
function deletionDraftsOfCommand({
  program,
  programWord,
  programSources,
  words,
  read,
  wrapsPathsFromOutside,
  carriesExpansion,
}: {
  readonly program: DeletionProgram | typeof NO_DELETION_PROGRAM;
  readonly programWord: string;
  readonly programSources: readonly DeletionTarget[];
  readonly words: readonly string[];
  readonly read: SourceRead;
  readonly wrapsPathsFromOutside: boolean;
  readonly carriesExpansion: (sourceText: string,) => boolean;
},): readonly DeletionFindingDraft[] {
  if (program !== NO_DELETION_PROGRAM) {
    return deletionFindingDrafts({
      programWord,
      targets: deletionTargetsFromSources({
        argSources: programSources,
        optionsWithValue: program.optionsWithValue,
      },),
      unwrittenPaths: read.unwrittenPaths || wrapsPathsFromOutside,
      homeFolder: read.homeFolder,
      carriesExpansion,
    },);
  }
  if (!findDeletesThePathsItFound(words,))
    return [];
  return [{
    word: FIND_DELETE_ACTION,
    check: 'find-deletes-the-paths-it-found',
  },];
}

//endregion Deletion drafts

export {
  deletionDraftsOfCommand,
  deletionTargetsFromSources,
  rawWordCarriesExpansion,
};
