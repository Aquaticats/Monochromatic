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
import { isOnADriveWithoutFiles, } from './powershell-drives-without-files.ts';
import { powerShellCollapsedTargetReason, } from './powershell-deletion-collapse.ts';

/**
 Sentinel returned when a deletion target breaks no rule.
 */
const NO_TARGET_FINDING: unique symbol = Symbol('deletion target breaks no literal-path rule',);

/**
 Sentinel returned when a Remove-Item parameter is one this table does not know.
 */
const UNKNOWN_REMOVE_ITEM_TARGETS: unique symbol = Symbol('an unknown Remove-Item parameter leaves the command alone',);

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
]);

/**
 Remove-Item switch parameters that take no value, without their dashes, lower-cased.
 */
const REMOVE_ITEM_SWITCH_PARAMETERS: readonly string[] = [
  'confirm',
  'debug',
  'force',
  'recurse',
  'verbose',
  'whatif',
];

/**
 Remove-Item aliases that name a deleted path, lower-cased.
 */
const REMOVE_ITEM_PATH_PARAMETER_ALIASES: readonly string[] = [
  'lp',
];

/**
 Remove-Item parameters whose next word is a path the command deletes, without their dashes.
 */
const REMOVE_ITEM_PATH_PARAMETERS: readonly string[] = [
  'literalpath',
  'path',
];

/**
 Remove-Item parameters whose next word is a value but not a path to delete, without their dashes.
 */
const REMOVE_ITEM_VALUE_PARAMETERS: readonly string[] = [
  'credential',
  'erroraction',
  'errorvariable',
  'exclude',
  'filter',
  'include',
  'informationaction',
  'informationvariable',
  'outbuffer',
  'outvariable',
  'pipelinevariable',
  'progressaction',
  'stream',
  'warningaction',
  'warningvariable',
];

/**
 Every Remove-Item parameter name this table knows, for unambiguous prefix matching.
 */
const REMOVE_ITEM_PARAMETER_NAMES: readonly string[] = [
  ...REMOVE_ITEM_SWITCH_PARAMETERS,
  ...REMOVE_ITEM_PATH_PARAMETERS,
  ...REMOVE_ITEM_VALUE_PARAMETERS,
  ...REMOVE_ITEM_PATH_PARAMETER_ALIASES,
];

/**
 Word that ends a command's own options, after which every word is a target.
 */
const OPTIONS_TERMINATOR = '--';

//endregion Constants

//region Parameters

/**
 What one Remove-Item parameter name selects.
 */
type RemoveItemParameter =
  | {
    /**
     A switch that takes no value.
     */
    readonly kind: 'switch';
  }
  | {
    /**
     A parameter that takes a value.
     */
    readonly kind: 'value';
    /**
     Whether its value names a deleted path.
     */
    readonly isPath: boolean;
  };

/**
 Resolves one Remove-Item parameter name, including an unambiguous shortened prefix.

 @param rawName - parameter name without its leading dash, lower-cased

 @returns what the parameter selects, or undefined when the table does not know it

 @example
 ```ts
 resolveRemoveItemParameter('rec'); // switch
 resolveRemoveItemParameter('exc'); // value, not a path
 ```
 */
function resolveRemoveItemParameter(rawName: string,): RemoveItemParameter | undefined {
  if (rawName.length === 0)
    return undefined;
  if (REMOVE_ITEM_SWITCH_PARAMETERS.includes(rawName,))
    return { kind: 'switch', };
  if (REMOVE_ITEM_PATH_PARAMETER_ALIASES.includes(rawName,)
    || REMOVE_ITEM_PATH_PARAMETERS.includes(rawName,))
    return {
      kind: 'value',
      isPath: true,
    };
  if (REMOVE_ITEM_VALUE_PARAMETERS.includes(rawName,))
    return {
      kind: 'value',
      isPath: false,
    };
  /**
   Known parameter names that start with the written prefix.
   */
  const matches = REMOVE_ITEM_PARAMETER_NAMES
    .filter(function startsWithPrefix(name,): boolean {
      return name.startsWith(rawName,);
    },);
  if (matches.length !== 1)
    return undefined;
  /**
   The one parameter name the prefix resolved to.
   */
  const matched = matches[0] ?? '';
  if (REMOVE_ITEM_SWITCH_PARAMETERS.includes(matched,))
    return { kind: 'switch', };
  return {
    kind: 'value',
    isPath: REMOVE_ITEM_PATH_PARAMETERS.includes(matched,)
      || REMOVE_ITEM_PATH_PARAMETER_ALIASES.includes(matched,),
  };
}

//endregion Parameters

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

 A parameter this table does not know leaves the whole command alone,
 because the reader cannot tell which word is a path.

 @param arguments_ - words after the program word

 @returns path tokens the call would delete, or the unknown sentinel

 @example
 ```ts
 removeItemTargets([{ value: '-Recurse', source: '-Recurse', ... }]);
 ```
 */
function removeItemTargets(arguments_: readonly PowerShellWordToken[],): readonly PowerShellWordToken[] | typeof UNKNOWN_REMOVE_ITEM_TARGETS {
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
        /**
         Offset of the colon separating parameter from value, or -1 when absent.
         */
        const colonOffset = lowerValue.indexOf(':',);
        /**
         Parameter name without its leading dash and colon value.
         */
        const rawName = (colonOffset === (-1))
          ? lowerValue.slice(1,)
          : lowerValue.slice(
            1,
            colonOffset,
          );
        /**
         What the parameter selects, when this table knows it.
         */
        const parameter = resolveRemoveItemParameter(rawName,);
        if (parameter === undefined)
          return UNKNOWN_REMOVE_ITEM_TARGETS;
        if (parameter.kind === 'switch')
          continue;
        if (colonOffset !== (-1)) {
          if (!parameter.isPath)
            continue;
          /**
           Offset of the colon in the source spelling.
           */
          const sourceColon = word.source
            .indexOf(':',);
          /**
           Offset of the colon in the quoted value text.
           */
          const valueColon = word.value
            .indexOf(':',);
          targets.push({
            ...word,
            source: sourceColon === (-1) ? word.source : word.source
              .slice(sourceColon + 1,),
            value: valueColon === (-1) ? word.value : word.value
              .slice(valueColon + 1,),
            literalText: (valueColon === (-1)) ? '' : word.literalText
              .slice(valueColon + 1,),
            expands: word.expands,
          },);
          continue;
        }
        if (!parameter.isPath) {
          index += 1;
          continue;
        }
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
      /**
       Remove-Item targets read from the command, or the unknown sentinel.
       */
      const removeTargets = removeItemTargets(arguments_,);
      if (removeTargets === UNKNOWN_REMOVE_ITEM_TARGETS)
        continue;
      targets = removeTargets
        .filter(function canBeAFile(target,): boolean {
          return !isOnADriveWithoutFiles(target.value,);
        },);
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
