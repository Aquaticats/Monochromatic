/**
 Finds PowerShell deletions whose targets break the literal-path rule.
 
 The reader supplies command words with their source spelling and whether an
 expansion computes the value. Remove-Item and its aliases are read through
 their parameters, while rm, rmdir, unlink, shred and find -delete are read
 with the same rules as the Bash guard.
 
 @module
 */

import { unwrapWrappers, } from './command-wrapper-words.ts';
import type { PowerShellCommand, } from './powershell-command-events.ts';
import type { PowerShellWordToken, } from './powershell-token-types.ts';
import {
  deletionProgramOf,
  FIND_DELETE_ACTION,
  findDeletesThePathsItFound,
  NO_DELETION_PROGRAM,
} from './deletion-programs.ts';
import { lastPathSegment, } from './executable-path-words.ts';
import type { LiteralRmPathFinding, } from './literal-rm-path-finding.ts';
import { NOT_COLLAPSED, } from './deletion-target-collapse.ts';
import { powerShellCollapsedTargetReason, } from './powershell-deletion-collapse.ts';

/**
 Sentinel returned when a deletion target breaks no rule.
 */
const NO_TARGET_FINDING: unique symbol = Symbol('deletion target breaks no literal-path rule',);

//region Constants


/**
 Cmdlet and alias names that delete through Remove-Item semantics.
 */
const REMOVE_ITEM_NAMES: ReadonlySet<string> = new Set([
  'remove-item',
  'ri',
  'del',
  'erase',
  'rd',
  'rm',
  'rmdir',
]);

/**
 Remove-Item parameters whose next word is a path the command deletes.
 */
const REMOVE_ITEM_PATH_PARAMETERS: ReadonlySet<string> = new Set([
  '-literalpath',
  '-lp',
  '-path',
]);

/**
 Remove-Item parameters whose next word is a value but not a path to delete.
 */
const REMOVE_ITEM_VALUE_PARAMETERS: ReadonlySet<string> = new Set([
  '-credential',
  '-erroraction',
  '-errorvariable',
  '-exclude',
  '-filter',
  '-include',
  '-informationaction',
  '-informationvariable',
  '-outbuffer',
  '-outvariable',
  '-pipelinevariable',
  '-progressaction',
  '-stream',
  '-warningaction',
  '-warningvariable',
]);

/**
 Word that ends a command's own options, after which every word is a target.
 */
const OPTIONS_TERMINATOR = '--';

//endregion Constants

//region Command reads

/**
 Drops wrappers around a command and keeps the word tokens matching its innermost words.
 
 @param words - command words as read
 
 @returns innermost program words with their source spelling and expansion flags
 
 @example
 ```ts
 innermostWordTokens(words);
 ```
 */
function innermostWordTokens(words: readonly PowerShellWordToken[],): readonly PowerShellWordToken[] {
  /**
   Innermost word values after wrapper stripping.
   */
  const stripped = unwrapWrappers({ words: words.map(function valueOf(word,): string {
    return word.value;
  },), },);
  if (stripped.words
    .length
    > words.length)
    return words;
  /**
   Suffix of the original words that carries the innermost program.
   */
  const suffix = words.slice(words.length
    - stripped.words
      .length,);
  if (suffix.every(function sameWord(
    word,
    index,
  ): boolean {
    return word.value === stripped.words[index];
  },))
    return suffix;
  return words;
}

/**
 Reads the path words one Remove-Item call names.
 
 @param arguments_ - words after the program word
 
 @returns path tokens the call would delete
 
 @example
 ```ts
 removeItemTargets([{ value: '-Recurse', source: '-Recurse', ... }]);
 ```
 */
function removeItemTargets(arguments_: readonly PowerShellWordToken[],): readonly PowerShellWordToken[] {
  /**
   Path tokens collected so far.
   */
  const targets: PowerShellWordToken[] = [];
  /**
   Whether an option terminator ended option reading.
   */
  const state = { optionsEnded: false };
  for (let index = 0; index < arguments_.length; index += 1) {
    /**
     Argument word inspected as option or target.
     */
    const word = arguments_[index];
    if (word === undefined)
      break;
    /**
     Lowercase value for case-insensitive parameter matching.
     */
    const lowerValue = word.value
      .toLowerCase();
    if (!state.optionsEnded) {
      if (lowerValue === OPTIONS_TERMINATOR) {
        state.optionsEnded = true;
        continue;
      }
      if (lowerValue.startsWith('-',) && (lowerValue.length > 1)) {
        if (REMOVE_ITEM_PATH_PARAMETERS.has(lowerValue,)) {
          /**
           Path word following a path parameter.
           */
          const valueWord = arguments_[index + 1];
          if (valueWord !== undefined) {
            targets.push(valueWord,);
            index += 1;
          }
          continue;
        }
        if ((lowerValue.startsWith('-path:',)
          || lowerValue.startsWith('-literalpath:',)
          || lowerValue.startsWith('-lp:',))) {
          /**
           Offset of the colon separating parameter from value in source and value.
           */
          const sourceColon = word.source
            .indexOf(':',);
          /**
           Offset of the colon in the quoted value text.
           */
          const valueColon = word.value
            .indexOf(':',);
          /**
           Parameter prefix length for the literal text slice.
           */
          const colonIndex = valueColon;
          targets.push({
            ...word,
            source: sourceColon === (-1) ? word.source : word.source
              .slice(sourceColon + 1,),
            value: valueColon === (-1) ? word.value : word.value
              .slice(valueColon + 1,),
            literalText: (colonIndex === (-1)) ? '' : word.literalText
              .slice(colonIndex + 1,),
            expands: word.expands,
          },);
          continue;
        }
        if (REMOVE_ITEM_VALUE_PARAMETERS.has(lowerValue,))
          index += 1;
        continue;
      }
    }
    targets.push(word,);
  }
  return targets;
}

/**
 Reads the target words one POSIX deletion program names.
 
 @param program - deletion program options table
 
 @param words - words after the program word
 
 @returns words the program would delete
 
 @example
 ```ts
 posixDeletionTargets(program, words);
 ```
 */
function posixDeletionTargets({
  program,
  words,
}: {
  readonly program: ReturnType<typeof deletionProgramOf>;
  readonly words: readonly PowerShellWordToken[];
},): readonly PowerShellWordToken[] {
  if ((typeof program) === 'symbol')
    return [];
  /**
   Target tokens collected so far.
   */
  const targets: PowerShellWordToken[] = [];
  /**
   Whether an option terminator ended option reading.
   */
  const state = { optionsEnded: false };
  for (let index = 0; index < words.length; index += 1) {
    /**
     Word inspected as option or target.
     */
    const word = words[index];
    if (word === undefined)
      break;
    if (!state.optionsEnded) {
      if (word.value === OPTIONS_TERMINATOR) {
        state.optionsEnded = true;
        continue;
      }
      if (word.value
        .startsWith('-',)
        && (word.value
          .length
          > 1)) {
        if (program.optionsWithValue
          .has(word.value,))
          index += 1;
        continue;
      }
    }
    targets.push(word,);
  }
  return targets;
}

/**
 Builds one finding for a deletion target, or undefined when the target is allowed.
 
 @param target - target word with its spelling and expansion flag
 
 @param command - command source text the finding names
 
 @param homeFolder - account home folder for collapse comparison
 
 @param location - file and line to attach when the command came from a script file
 
 @returns finding, or undefined when the target writes a readable path
 
 @example
 ```ts
 targetFinding({ target, command: 'Remove-Item $target', homeFolder: '/home/me' });
 ```
 */
function targetFinding({
  target,
  command,
  homeFolder,
  location,
}: {
  readonly target: PowerShellWordToken;
  readonly command: string;
  readonly homeFolder: string;
  readonly location?: {
    readonly file: string;
    readonly line: number
  };
},): LiteralRmPathFinding | typeof NO_TARGET_FINDING {
  if (target.expands) {
    return {
      command,
      word: target.source,
      check: 'shell-computes-the-path',
      ...location,
    };
  }
  /**
   Why the literal target collapsed, or that it names one path.
   */
  const reason = powerShellCollapsedTargetReason({
    value: target.value,
    homeFolder,
  },);
  if (reason === NOT_COLLAPSED)
    return NO_TARGET_FINDING;
  return {
    command,
    word: target.source,
    check: 'target-collapses-to-a-broader-path',
    detail: reason,
    ...location,
  };
}

/**
 Finds every deletion in PowerShell commands that breaks the literal-path rule.
 
 @param commands - PowerShell commands in walk order
 
 @param homeFolder - account home folder for collapse comparison
 
 @param file - script file the commands were read from, when any
 
 @returns findings in command order
 
 @example
 ```ts
 findPowerShellDeletionFindings({ commands, homeFolder: '/home/me' });
 ```
 */
export function findPowerShellDeletionFindings({
  commands,
  homeFolder,
  file,
}: {
  readonly commands: readonly PowerShellCommand[];
  readonly homeFolder: string;
  readonly file?: string;
},): readonly LiteralRmPathFinding[] {
  /**
   Findings collected in command order.
   */
  const findings: LiteralRmPathFinding[] = [];
  for (const command of commands) {
    /**
     Innermost words of the command.
     */
    const words = innermostWordTokens(command.words,);
    /**
     Program token of the innermost command.
     */
    const programToken = words.at(0,);
    if (programToken === undefined)
      continue;
    /**
     Program name after its last path separator, lowercased.
     */
    const programName = lastPathSegment(programToken.value,)
      .toLowerCase();
    /**
     Program arguments after the program word.
     */
    const arguments_ = words.slice(1,);
    /**
     Location attached to findings from a script file.
     */
    const location = file === undefined
      ? undefined
      : {
        file,
        line: command.line,
      };
    /**
     Target words the command deletes.
     */
    let targets: readonly PowerShellWordToken[] = [];
    if (REMOVE_ITEM_NAMES.has(programName,)) {
      targets = removeItemTargets(arguments_,);
    }
    else {
      /**
       Program specification when the name deletes through a POSIX tool.
       */
      const program = deletionProgramOf(programToken.value,);
      if (program === NO_DELETION_PROGRAM) {
        /**
         Whether find asks to delete the paths it matched.
         */
        const findDeletes = findDeletesThePathsItFound(words.map(function valueOf(word,): string {
          return word.value;
        },),);
        if (findDeletes) {
          findings.push({
            command: command.source,
            word: FIND_DELETE_ACTION,
            check: 'find-deletes-the-paths-it-found',
            ...location,
          },);
        }
        continue;
      }
      targets = posixDeletionTargets({
        program,
        words: arguments_,
      },);
    }
    if ((targets.length === 0) && command.readsPipelineInput) {
      findings.push({
        command: command.source,
        word: programToken.source,
        check: 'another-program-supplies-the-paths',
        ...location,
      },);
      continue;
    }
    for (const target of targets) {
      /**
       Finding for this target, when the target breaks the rule.
       */
      const finding = targetFinding({
        target,
        command: command.source,
        homeFolder,
        ...(location === undefined ? {} : { location }),
      },);
      if (finding !== NO_TARGET_FINDING)
        findings.push(finding,);
    }
  }
  return findings;
}

//endregion Command reads
