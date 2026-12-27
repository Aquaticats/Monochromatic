/**
 Reads which variable one line of a shell start file assigns, in that shell's own syntax.

 Only the variable name is read; the value is never parsed, because the migration only needs to know whether the line
 exports an old provider key or sets the store path.

 @module
 */

import type { ShellKind, } from './migrate-shell-files.ts';

//region Constants

/**
 Provider-key names left behind by older setups.
 */
const OLD_CREDENTIAL_NAMES: ReadonlySet<string> = new Set([
  'EXA_API_KEY',
  'LINKUP_API_KEY',
],);

/**
 Name of the explicit store-path variable.
 */
export const STORE_PATH_NAME = 'ENV_LOCAL_JSON_PATH';

/**
 Export declaration commands of POSIX shells whose option letters are scanned for `x`.
 */
const POSIX_DECLARATION_COMMANDS: ReadonlySet<string> = new Set([
  'declare',
  'typeset',
],);

/**
 Length of PowerShell's `$env:` prefix.
 */
const PWSH_ENV_PREFIX_LENGTH = 5;

/**
 Length of PowerShell's `Env:` prefix in a `Set-Item` target.
 */
const PWSH_TARGET_PREFIX_LENGTH = 4;

//endregion Constants

//region Reading an assignment name

/**
 Says whether a character can continue a shell variable name.

 @param character - one character

 @returns whether it is a letter, a digit, or an underscore

 @example
 ```ts
 isNameCharacter('A',); // true
 ```
 */
function isNameCharacter(character: string,): boolean {
  return ((character >= 'A') && (character <= 'Z'))
    || ((character >= 'a') && (character <= 'z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_');
}

/**
 Says whether a character can start a shell variable name.

 @param character - one character

 @returns whether it is a letter or an underscore

 @example
 ```ts
 isNameStart('_',); // true
 ```
 */
function isNameStart(character: string,): boolean {
  return ((character >= 'A') && (character <= 'Z'))
    || ((character >= 'a') && (character <= 'z'))
    || (character === '_');
}

/**
 Says whether every character of a text can continue a variable name.

 @param text - text to check, already known not to be empty

 @returns whether the whole text is a plain variable name

 @example
 ```ts
 isPlainName('EXA_API_KEY',); // true
 ```
 */
function isPlainName(text: string,): boolean {
  if (!isNameStart(text[0] ?? '',))
    return false;
  for (const character of text.slice(1,)) {
    if (!isNameCharacter(character,))
      return false;
  }
  return true;
}

/**
 Skips spaces and tabs at a position.

 @param text - text to scan

 @param from - index to start at

 @returns index of the first character that is not a space or a tab
 */
function skipWhitespaceAt({
  text,
  from,
}: {
  readonly text: string;
  readonly from: number;
}): number {
  /**
   Scan position.
   */
  const state = { at: from, };
  while ((state.at < text.length) && ((text[state.at] === ' ') || (text[state.at] === '\t')))
    state.at += 1;
  return state.at;
}

/**
 Reads the variable name at the start of a `NAME=value` statement.

 @param statement - statement text without a declaration prefix

 @returns variable name, or empty text when the statement assigns none

 @example
 ```ts
 assignmentNameAtStart({ statement: "EXA_API_KEY='value'", },); // 'EXA_API_KEY'
 ```
 */
function assignmentNameAtStart({ statement, }: { readonly statement: string },): string {
  if ((statement === '') || (!isNameStart(statement[0] ?? '',)))
    return '';
  /**
   Scan position after the name.
   */
  const state = { end: 1, };
  while ((state.end < statement.length) && isNameCharacter(statement[state.end] ?? '',))
    state.end += 1;
  return statement[state.end] === '='
    ? statement.slice(
      0,
      state.end,
    )
    : '';
}

/**
 Returns the statement after a POSIX export declaration prefix, or the line itself.

 `export NAME=...`, `declare -x NAME=...` and zsh's `typeset -x NAME=...` all export a variable.

 @param line - line without leading spaces

 @returns statement that assigns the exported variable
 */
function posixStatementOf({ line, }: { readonly line: string },): string {
  /**
   Position after the first word of the line.
   */
  const state = {
    afterWord: 0,
    exported: false,
  };
  while ((state.afterWord < line.length) && isNameCharacter(line[state.afterWord] ?? '',))
    state.afterWord += 1;
  /**
   First word of the line.
   */
  const command = line.slice(
    0,
    state.afterWord,
  );
  /**
   Position after the first word and the spaces following it.
   */
  const afterCommand = skipWhitespaceAt({
    text: line,
    from: state.afterWord,
  },);
  if ((command === 'export') && (afterCommand > state.afterWord))
    return line.slice(afterCommand,);
  if ((!POSIX_DECLARATION_COMMANDS.has(command,)) || (afterCommand === state.afterWord))
    return line;
  /**
   Position scanning `declare` and `typeset` option words.
   */
  const scanning = { at: afterCommand, };
  while (scanning.at < line.length) {
    /**
     Position where the next whitespace or the line ends.
     */
    const end = { at: scanning.at, };
    while ((end.at < line.length) && (line[end.at] !== ' ')
      && (line[end.at] !== '\t'))
      end.at += 1;
    /**
     Current option or variable word.
     */
    const word = line.slice(
      scanning.at,
      end.at,
    );
    if ((!word.startsWith('-',)) || (word === '-'))
      break;
    if (!word.startsWith('--',)) {
      for (const letter of word.slice(1,)) {
        if (letter === 'x')
          state.exported = true;
      }
    }
    scanning.at = skipWhitespaceAt({
      text: line,
      from: end.at,
    },);
  }
  return state.exported
    ? line.slice(scanning.at,)
    : line;
}

/**
 Reads the variable name assigned by one POSIX line.

 @param line - one line of a bash or zsh start file

 @returns assigned name, or empty text when the line assigns none

 @example
 ```ts
 posixAssignedName({ line: "typeset -x LINKUP_API_KEY='value'", },); // 'LINKUP_API_KEY'
 ```
 */
function posixAssignedName({ line, }: { readonly line: string },): string {
  /**
   Line without leading spaces.
   */
  const trimmed = line.trim();
  return assignmentNameAtStart({
    statement: posixStatementOf({ line: trimmed, },),
  },);
}

/**
 Splits a line into words at spaces and tabs.

 @param line - line to split

 @returns words without empty entries

 @example
 ```ts
 wordsOfLine({ line: 'set -gx NAME value', },); // ['set', '-gx', 'NAME', 'value']
 ```
 */
function wordsOfLine({ line, }: { readonly line: string },): readonly string[] {
  return line.trim()
    .split(' ',)
    .flatMap(function splitTabs(word,) {
      return word.split('\t',);
    },)
    .filter(function isNotEmpty(word,) {
      return word !== '';
    },);
}

/**
 Reads the variable name exported by one fish line.

 `set` exports with an `x` short flag or `--export`, while `export NAME=...` also works in fish.

 @param line - one line of a fish start file

 @returns exported variable name, or empty text when the line exports none

 @example
 ```ts
 fishAssignedName({ line: "set -gx EXA_API_KEY 'value'", },); // 'EXA_API_KEY'
 ```
 */
function fishAssignedName({ line, }: { readonly line: string },): string {
  /**
   Whitespace-separated words of the line.
   */
  const words = wordsOfLine({ line, },);
  if (words[0] === 'export') {
    for (const word of words.slice(1,)) {
      /**
       Name before an equals sign, when the word assigns one.
       */
      const name = assignmentNameAtStart({ statement: word, },);
      if (name !== '')
        return name;
    }
    return '';
  }
  if (words[0] !== 'set')
    return '';
  /**
   Whether the `set` command exports the variable and where its next word stands.
   */
  const state = {
    exported: false,
    index: 1,
  };
  while (state.index < words.length) {
    /**
     Current word.
     */
    const word = words[state.index] ?? '';
    if (word === '--') {
      state.index += 1;
      break;
    }
    if ((!word.startsWith('-',)) || (word === '-'))
      break;
    if (word === '--export') {
      state.exported = true;
    }
    else if ((word === '--unexport') || (word === '--erase')) {
      state.exported = false;
    }
    else if (!word.startsWith('--',)) {
      for (const letter of word.slice(1,)) {
        if (letter === 'x')
          state.exported = true;
        else if ((letter === 'u') || (letter === 'e'))
          state.exported = false;
      }
    }
    state.index += 1;
  }
  if (!state.exported)
    return '';
  /**
   Variable word after the options.
   */
  const variableWord = words[state.index] ?? '';
  /**
   Name before an equals sign, when the variable word is `NAME=value`.
   */
  const equalsName = assignmentNameAtStart({ statement: variableWord, },);
  if (equalsName !== '')
    return equalsName;
  return isPlainName(variableWord,)
    ? variableWord
    : '';
}

/**
 Reads the variable name set by `$env:NAME = ...` on one PowerShell line.

 @param line - one line of a PowerShell profile

 @returns assigned name, or empty text when the line sets none

 @example
 ```ts
 pwshEnvAssignmentName({ line: "$env:EXA_API_KEY = 'value'", },); // 'EXA_API_KEY'
 ```
 */
function pwshEnvAssignmentName({ line, }: { readonly line: string },): string {
  /**
   Line without leading spaces.
   */
  const trimmed = line.trim();
  if (trimmed.slice(
    0,
    PWSH_ENV_PREFIX_LENGTH,
  )
    .toLowerCase()
    !== '$env:')
    return '';
  if (!isNameStart(trimmed[PWSH_ENV_PREFIX_LENGTH] ?? '',))
    return '';
  /**
   Scan position after the variable name.
   */
  const state = { end: PWSH_ENV_PREFIX_LENGTH + 1, };
  while ((state.end < trimmed.length) && isNameCharacter(trimmed[state.end] ?? '',))
    state.end += 1;
  /**
   Position of the equals sign after spaces following the name.
   */
  const afterName = skipWhitespaceAt({
    text: trimmed,
    from: state.end,
  },);
  return trimmed[afterName] === '='
    ? trimmed.slice(
      PWSH_ENV_PREFIX_LENGTH,
      state.end,
    )
    : '';
}

/**
 Reads the variable name set by `Set-Item Env:NAME` on one PowerShell line.

 @param line - one line of a PowerShell profile

 @returns assigned name, or empty text when the line sets none

 @example
 ```ts
 pwshSetItemName({ line: "Set-Item Env:EXA_API_KEY 'value'", },); // 'EXA_API_KEY'
 ```
 */
function pwshSetItemName({ line, }: { readonly line: string },): string {
  /**
   Whitespace-separated words of the line.
   */
  const words = wordsOfLine({ line, },);
  if ((words[0] ?? '').toLowerCase() !== 'set-item')
    return '';
  /**
   Index of the environment-variable word.
   */
  const state = { index: 1, };
  if ((words[state.index] ?? '').toLowerCase() === '-path')
    state.index += 1;
  /**
   Environment-variable word, such as `Env:EXA_API_KEY`.
   */
  const target = words[state.index] ?? '';
  if (target.slice(
    0,
    PWSH_TARGET_PREFIX_LENGTH,
  )
    .toLowerCase()
    !== 'env:')
    return '';
  /**
   Name after `Env:`.
   */
  const name = target.slice(PWSH_TARGET_PREFIX_LENGTH,);
  return isPlainName(name,)
    ? name
    : '';
}

/**
 Reads the variable name set by one PowerShell profile line.

 @param line - one line of a PowerShell profile

 @returns assigned name, or empty text when the line sets none

 @example
 ```ts
 pwshAssignedName({ line: "$env:EXA_API_KEY = 'value'", },); // 'EXA_API_KEY'
 ```
 */
function pwshAssignedName({ line, }: { readonly line: string },): string {
  /**
   Name from the `$env:` form.
   */
  const envName = pwshEnvAssignmentName({ line, },);
  return envName !== ''
    ? envName
    : pwshSetItemName({ line, },);
}

//endregion Reading an assignment name

/**
 Reads the variable name assigned by one line of a start file of the given syntax.

 @param kind - shell syntax of the file

 @param line - one line of the file

 @returns assigned variable name, or empty text when the line assigns none

 @example
 ```ts
 assignedNameOfLine({ kind: 'posix', line: "export LINKUP_API_KEY='value'", },); // 'LINKUP_API_KEY'
 ```
 */
export function assignedNameOfLine({
  kind,
  line,
}: {
  readonly kind: ShellKind;
  readonly line: string;
}): string {
  if (kind === 'posix')
    return posixAssignedName({ line, },);
  if (kind === 'fish')
    return fishAssignedName({ line, },);
  return pwshAssignedName({ line, },);
}

/**
 Says whether a variable name is one of the old provider-key names.

 @param name - assigned variable name

 @returns whether the name is an old provider key

 @example
 ```ts
 isOldCredentialName({ name: 'EXA_API_KEY', }); // true
 ```
 */
export function isOldCredentialName({ name, }: { readonly name: string },): boolean {
  return OLD_CREDENTIAL_NAMES.has(name,);
}
