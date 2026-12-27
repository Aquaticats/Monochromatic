/**
 Reads the deletion program and target words of one PowerShell command.

 `Remove-Item` and its default aliases are recognized beside the deletion programs
 the Bash reader knows, case-insensitively and with PowerShell's parameter syntax.
 A parameter this table does not know makes the command's targets unknown,
 so the reader leaves that command alone instead of guessing which word is a path.

 @module
 */

import {
  type DeletionProgram,
  deletionProgramOf,
  type DeletionTarget,
  NO_DELETION_PROGRAM,
} from './deletion-programs.ts';
import { isOnADriveWithoutFiles, } from './powershell-drives-without-files.ts';
import type { ScriptCommandWord, } from './script-command-words.ts';

//region Constants

/**
 Default PowerShell names and aliases of `Remove-Item`, lower-cased.
 */
const POWERSHELL_REMOVE_ITEM_NAMES: ReadonlySet<string> = new Set([
  'del',
  'erase',
  'rd',
  'remove-item',
  'ri',
]);

/**
 PowerShell parameters that are switches and take no value.
 */
const POWERSHELL_SWITCH_PARAMETERS: ReadonlySet<string> = new Set([
  'confirm',
  'debug',
  'force',
  'recurse',
  'verbose',
  'whatif',
]);

/**
 PowerShell parameters whose next word or colon value is a parameter value.
 */
const POWERSHELL_VALUE_PARAMETERS: ReadonlySet<string> = new Set([
  'credential',
  'erroraction',
  'errorvariable',
  'exclude',
  'filter',
  'include',
  'informationaction',
  'informationvariable',
  'literalpath',
  'outbuffer',
  'outvariable',
  'path',
  'pipelinevariable',
  'progressaction',
  'stream',
  'warningaction',
  'warningvariable',
]);

/**
 PowerShell parameters whose value names a deleted path.
 */
const POWERSHELL_PATH_PARAMETERS: ReadonlySet<string> = new Set([
  'literalpath',
  'path',
]);

/**
 Sentinel returned when a parameter name matches no known PowerShell parameter.
 */
const NO_POWERSHELL_PARAMETER: unique symbol = Symbol('an option matched nothing this table recognizes',);

/**
 Sentinel returned when a command word names no PowerShell deletion program.
 */
const NO_POWERSHELL_DELETION_PROGRAM: unique symbol = Symbol('word names no PowerShell deletion program',);

//endregion Constants

//region Types

/**
 The deletion program a PowerShell command word names.
 */
type PowerShellDeletionProgram =
  | {
    /**
     `Remove-Item` or one of its PowerShell aliases.
     */
    readonly kind: 'remove-item';
    /**
     Program word as written.
     */
    readonly programWord: string;
  }
    | {
    /**
     A deletion program shared with the Bash reader.
     */
      readonly kind: 'unix';
    /**
     Program specification whose options with values apply.
     */
      readonly program: DeletionProgram;
    /**
     Program word as written.
     */
      readonly programWord: string;
    };

/**
 What one PowerShell parameter name selects.
 */
type PowerShellParameter =
  | {
    /**
     A switch that takes no value.
     */
    readonly kind: 'switch';
  }
    | {
    /**
     A parameter that takes a value, optionally naming a deleted path.
     */
      readonly kind: 'value';
    /**
     Whether its value is a deleted path.
     */
      readonly isPath: boolean;
    };

/**
 Targets read from one PowerShell deletion command, or that its targets are unknown.
 */
type PowerShellDeletionTargets =
  | {
    /**
     All options were understood, so the listed targets are complete.
     */
    readonly known: true;
    /**
     Deleted path words in source order.
     */
    readonly targets: readonly DeletionTarget[];
  }
    | {
    /**
     An option was not understood, so this command is left alone.
     */
      readonly known: false;
    };

//endregion Types

//region Reads

/**
 Reads the last path or module segment of one PowerShell program word, lower-cased.

 @param word - program word as written

 @returns lower-cased program name after its last slash or backslash

 @example
 ```ts
 powerShellProgramName('Microsoft.PowerShell.Management\\Remove-Item'); // 'remove-item'
 ```
 */
function powerShellProgramName(word: string,): string {
  /**
   Offset of the last slash or backslash, or -1 when there is none.
   */
  const separatorOffset = Math.max(
    word.lastIndexOf('/',),
    word.lastIndexOf('\\',),
  );
  return word
    .slice(separatorOffset + 1,)
    .toLowerCase();
}

/**
 Reads the deletion program one PowerShell command word names.

 @param word - program word as written

 @returns program specification, or the sentinel for any other program

 @example
 ```ts
 powerShellDeletionProgramOf('Remove-Item');
 powerShellDeletionProgramOf('rm');
 ```
 */
function powerShellDeletionProgramOf(word: string,): PowerShellDeletionProgram | typeof NO_POWERSHELL_DELETION_PROGRAM {
  /**
   Lower-cased program name used for lookup.
   */
  const name = powerShellProgramName(word,);
  if (POWERSHELL_REMOVE_ITEM_NAMES.has(name,)) {
    return {
      kind: 'remove-item',
      programWord: word,
    };
  }
  /**
   Program specification shared with the Bash reader, when the name is one.
   */
  const program = deletionProgramOf(name,);
  if (program !== NO_DELETION_PROGRAM) {
    return {
      kind: 'unix',
      program,
      programWord: word,
    };
  }
  return NO_POWERSHELL_DELETION_PROGRAM;
}

/**
 Reports whether a word is a Unix short option cluster such as `-rf`.

 @param word - word to inspect

 @returns whether the word starts with one dash followed by ASCII letters

 @example
 ```ts
 isUnixShortOption('-rf'); // true
 isUnixShortOption('--recursive'); // false
 ```
 */
function isUnixShortOption(word: string,): boolean {
  if ((word.length < 2) || (!word.startsWith('-')))
    return false;
  for (let index = 1; index < word.length; index += 1) {
    /**
     Character at the inspected offset.
     */
    const character = word.charAt(index,);
    /**
     Whether the character is a lower-case ASCII letter.
     */
    const isLower = (character >= 'a') && (character <= 'z');
    /**
     Whether the character is an upper-case ASCII letter.
     */
    const isUpper = (character >= 'A') && (character <= 'Z');
    if ((!isLower) && (!isUpper))
      return false;
  }
  return true;
}

/**
 Reads a parameter name as a known PowerShell parameter, including an unambiguous abbreviation.

 @param rawName - parameter name without its leading dash

 @returns what the parameter selects, or the sentinel when it is unknown

 @example
 ```ts
 resolvePowerShellParameter('Rec'); // switch recurse
 ```
 */
function resolvePowerShellParameter(rawName: string,): PowerShellParameter | typeof NO_POWERSHELL_PARAMETER {
  /**
   Lower-cased parameter name.
   */
  const name = rawName.toLowerCase();
  if (name.length === 0)
    return NO_POWERSHELL_PARAMETER;
  if (POWERSHELL_SWITCH_PARAMETERS.has(name,))
    return { kind: 'switch', };
  if (POWERSHELL_VALUE_PARAMETERS.has(name,)) {
    return {
      kind: 'value',
      isPath: POWERSHELL_PATH_PARAMETERS.has(name,),
    };
  }
  /**
   Known parameter names that start with the written abbreviation.
   */
  const matchingSwitches = [...POWERSHELL_SWITCH_PARAMETERS,]
    .filter(function startsWithName(candidate,): boolean {
      return candidate.startsWith(name,);
    },);
  /**
   Known value parameter names that start with the written abbreviation.
   */
  const matchingValues = [...POWERSHELL_VALUE_PARAMETERS,]
    .filter(function startsWithName(candidate,): boolean {
      return candidate.startsWith(name,);
    },);
  if ((matchingSwitches.length + matchingValues.length) !== 1)
    return NO_POWERSHELL_PARAMETER;
  if (matchingSwitches.length === 1)
    return { kind: 'switch', };
  /**
   The one matched value parameter name.
   */
  const matchedValue = matchingValues[0] ?? '';
  return {
    kind: 'value',
    isPath: POWERSHELL_PATH_PARAMETERS.has(matchedValue,),
  };
}

/**
 Removes one matching pair of quote characters around a simple value.

 @param text - value spelling to unquote

 @returns text without its outer matching single or double quotes

 @example
 ```ts
 simpleUnquotedText('"/"'); // '/'
 ```
 */
function simpleUnquotedText(text: string,): string {
  if (text.length < 2)
    return text;
  /**
   First character of the text.
   */
  const first = text.charAt(0,);
  /**
   Last character of the text.
   */
  const last = text.at(-1);
  if (((first === "'") || (first === '"')) && (first === last))
    return text.slice(
      1,
      -1,
    );
  return text;
}

/**
 Reads the target word of a PowerShell path parameter written with a colon value.

 @param word - parameter word such as `-Path:$d`

 @param colonAt - offset of the colon in the word's value

 @returns target with the value after the colon as its spelling

 @example
 ```ts
 colonParameterTarget({ word, colonAt: 5 });
 ```
 */
function colonParameterTarget({
  word,
  colonAt,
}: {
  readonly word: ScriptCommandWord;
  readonly colonAt: number;
},): DeletionTarget {
  /**
   Offset of the colon in the word's source spelling.
   */
  const sourceColonAt = word.sourceText
    .indexOf(':',);
  /**
   Source spelling of the value after the colon.
   */
  const sourceText = (sourceColonAt === (-1))
    ? word.sourceText
    : word.sourceText
      .slice(sourceColonAt + 1,);
  /**
   Value spelling after the colon, with one pair of quotes removed.
   */
  const valueText = simpleUnquotedText(word.value
    .slice(colonAt + 1,),);
  return {
    value: valueText,
    sourceText,
  };
}

/**
 Reads the targets of one PowerShell deletion command's own words.

 @param program - deletion program the command runs

 @param words - command words after the program word

 @returns known targets, or that an option was unknown

 @example
 ```ts
 powerShellDeletionTargetsOf({ program, words });
 ```
 */
function powerShellDeletionTargetsOf({
  program,
  words,
}: {
  readonly program: PowerShellDeletionProgram;
  readonly words: readonly ScriptCommandWord[];
},): PowerShellDeletionTargets {
  return (function readsPowerShellDeletionTargets(): PowerShellDeletionTargets {
  /**
   Targets read so far.
   */
    const targets: DeletionTarget[] = [];
  /**
   Whether the program's own options have ended.
   */
    let optionsEnded = false;
    for (let index = 0; index < words.length; index += 1) {
    /**
     Word inspected as option, option value, or target.
     */
      const word = words[index];
      if (word === undefined)
        break;
      if (!optionsEnded) {
        if (word.value === '--') {
          optionsEnded = true;
          continue;
        }
        if (word.value === '--%')
          return { known: false, };
        if ((word.value
          .startsWith('-',))
          && (word.value
            .length
            > 1)) {
          if ((program.kind === 'unix')
            && program.program
              .optionsWithValue
              .has(word.value,)) {
            index += 1;
            continue;
          }
          if ((program.kind === 'unix')
            && word.value
              .startsWith('--',)
            && (word.value
              .length
              > 2)) {
            if (program.program
              .optionsWithValue
              .has(word.value,))
              index += 1;
            continue;
          }
        /**
         Offset of the colon separating a parameter from its value, or -1 when absent.
         */
          const colonAt = word.value
            .indexOf(':',);
        /**
         Parameter name without its leading dash and colon value.
         */
          const rawName = (colonAt === (-1))
            ? word.value
              .slice(1,)
            : word.value
              .slice(
              1,
              colonAt,
              );
        /**
         What the parameter selects, when this table knows it.
         */
          const parameter = resolvePowerShellParameter(rawName,);
          if (parameter !== NO_POWERSHELL_PARAMETER) {
            if (parameter.kind === 'switch')
              continue;
            if (colonAt !== (-1)) {
              if (parameter.isPath) {
                targets.push(colonParameterTarget({
                  word,
                  colonAt,
                },),);
              }
              continue;
            }
          /**
           Separate word following the parameter, when it is present.
           */
            const nextWord = words[index + 1];
            if (nextWord !== undefined) {
              if (parameter.isPath) {
                targets.push({
                  value: nextWord.value,
                  sourceText: nextWord.sourceText,
                },);
              }
              index += 1;
            }
            continue;
          }
          if ((program.kind === 'unix') && isUnixShortOption(word.value,))
            continue;
          return { known: false, };
        }
      }
      targets.push({
        value: word.value,
        sourceText: word.sourceText,
      },);
    }
    return {
      known: true,
      targets: (program.kind === 'remove-item')
        ? targets.filter(function canBeAFile(target,): boolean {
          return !isOnADriveWithoutFiles(simpleUnquotedText(target.value,),);
        },)
        : targets,
    };
  })();
}

//endregion Reads

export {
  powerShellDeletionProgramOf,
  powerShellDeletionTargetsOf,
  powerShellProgramName,
  resolvePowerShellParameter,
  simpleUnquotedText,
  isUnixShortOption,
  NO_POWERSHELL_DELETION_PROGRAM,
  NO_POWERSHELL_PARAMETER,
};
export type {
  PowerShellDeletionProgram,
  PowerShellDeletionTargets,
  PowerShellParameter,
};
