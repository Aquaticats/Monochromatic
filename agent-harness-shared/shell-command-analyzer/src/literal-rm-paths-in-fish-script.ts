/**
 Reads the deletion commands in one fish script that break the literal-path rule.

 Fish is not Bash, so the Bash parser is not used here:
 the script's simple commands are read in fish's own quoting and substitution words,
 and each deletion program's operands are judged by the shared deletion checks.
 A construct the line reader cannot classify is left alone rather than refused.

 @module
 */

import { unwrapWrappers, } from './command-wrapper-words.ts';
import { lineOfOffset, } from './deletion-source-read.ts';
import { deletionProgramOf, } from './deletion-programs.ts';
import { fishScriptCommands, } from './fish-script-commands.ts';
import { fishWordCarriesExpansion, } from './fish-word-carries-expansion.ts';
import { deletionDraftsOfCommand, } from './literal-rm-command-drafts.ts';
import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import {
  commandLineOfWords,
  withoutRedirectionWords,
} from './script-command-words.ts';

//region Constants

/**
 Program wrapper whose operands supply paths from outside the command text.
 */
const XARGS_WRAPPER_NAME = 'xargs';

/**
 Fish keyword that negates the command after it.
 */
const FISH_NEGATION_WORD = 'not';

//endregion Constants

//region Reads

/**
 Reads every deletion in one fish script that breaks the literal-path rule.

 @param path - file path the script came from, reported with every finding

 @param source - whole text of the fish script

 @param homeFolder - the account's home folder the script's targets are judged against

 @returns one finding per offending command and word

 @example
 ```ts
 fishScriptDeletionFindings({ path: '/repo/clean.fish', source: 'rm -rf $d\n', homeFolder: '/home/x' });
 ```
 */
function fishScriptDeletionFindings({
  path,
  source,
  homeFolder,
}: {
  readonly path: string;
  readonly source: string;
  readonly homeFolder: string;
},): readonly LiteralRmPathFinding[] {
  /**
   Findings collected in source order.
   */
  const findings: LiteralRmPathFinding[] = [];
  for (const command of fishScriptCommands({ source, },)) {
    /**
     Command words without redirection operators and their targets.
     */
    const commandWords = withoutRedirectionWords(command.words,);
    if (commandWords.length === 0)
      continue;
    /**
     Words after a leading fish negation keyword.
     */
    const programWords = (commandWords[0]
      ?.value
      === FISH_NEGATION_WORD)
      ? commandWords.slice(1,)
      : commandWords;
    if (programWords.length === 0)
      continue;
    /**
     Innermost program words, with every wrapper layer the command spelled stripped.
     */
    const wrapped = unwrapWrappers({
      words: programWords
        .map(function wordValue(word,): string {
          return word.value;
        },),
    },);
    /**
     Program word of the innermost command.
     */
    const programWord = wrapped.words[0] ?? '';
    /**
     Number of words after the innermost program word.
     */
    const argumentCount = Math.max(
      wrapped.words
        .length
        - 1,
      0,
    );
    /**
     The innermost program's own words with their fish source spellings.
     */
    const programSources = programWords
      .slice(programWords.length - argumentCount,)
      .map(function argumentOf(word,): {
        readonly value: string;
        readonly sourceText: string;
      } {
        return {
          value: word.value,
          sourceText: word.sourceText,
        };
      },);
    /**
     Command line as written, without its redirections.
     */
    const commandText = commandLineOfWords(commandWords,);
    /**
     Line the command starts on.
     */
    const line = lineOfOffset({
      text: source,
      offset: commandWords[0]
        ?.offset
        ?? command.offset,
    },);
    for (const draft of deletionDraftsOfCommand({
      program: deletionProgramOf(programWord,),
      programWord,
      programSources,
      words: wrapped.words,
      read: {
        source,
        file: path,
        unwrittenPaths: false,
        homeFolder,
      },
      wrapsPathsFromOutside: wrapped.wrapperNames
        .includes(XARGS_WRAPPER_NAME,),
      carriesExpansion: fishWordCarriesExpansion,
    },)) {
      findings.push({
        command: commandText,
        word: draft.word,
        check: draft.check,
        ...(draft.detail === undefined ? {} : { detail: draft.detail, }),
        file: path,
        line,
      },);
    }
  }
  return findings;
}

//endregion Reads

export { fishScriptDeletionFindings, };
