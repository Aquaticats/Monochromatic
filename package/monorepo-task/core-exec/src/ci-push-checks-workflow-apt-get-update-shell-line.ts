/**
 Telling whether one run-step line calls `apt-get update` without the options that ask only Ubuntu's own package lists.

 The scan is a linear character walk with no regular expression. A word must sit between characters that are not word
 characters, so a file name such as `apt-get-update-for-ubuntu-package-lists.ts` is not a command; an option may have
 spaces around its equals sign and any case in its name, as `apt-get(8)` accepts.

 @module
 */

import {
  UBUNTU_PACKAGE_LISTS_FILE,
} from './apt-get-update-arguments-for-ubuntu-package-lists.ts';

//region The words and options the scan looks for

/**
 The command that starts a package-list update.
 */
const APT_GET_COMMAND_WORD = 'apt-get';

/**
 The command word a package-list update ends with.
 */
const UPDATE_COMMAND_WORD = 'update';

/**
 The option name that points APT at Ubuntu's own package-list file.
 */
const UBUNTU_SOURCELIST_OPTION_NAME = 'dir::etc::sourcelist';

/**
 Ubuntu's own package-list file, lower-case for the scan.
 */
const UBUNTU_PACKAGE_LISTS_FILE_LOWER = UBUNTU_PACKAGE_LISTS_FILE.toLowerCase();

/**
 The option name that switches the source-parts folder off.
 */
const SOURCEPARTS_OPTION_NAME = 'dir::etc::sourceparts';

/**
 The value of the option that switches the source-parts folder off.
 */
const SOURCEPARTS_OFF_VALUE = '-';

/**
 A character that ends an option value in a shell line.
 */
const OPTION_VALUE_ENDINGS: ReadonlySet<string> = new Set([
  ' ',
  '\t',
  '"',
  '\'',
],);

//endregion The words and options the scan looks for

//region The linear scan

/**
 Whether one lower-case character can sit inside a command word or a file name.

 @param character - one lower-case character

 @returns whether it is a letter, digit, hyphen or underscore

 @example
 ```ts
 isWordCharacter('-'); // true
 isWordCharacter(' '); // false
 ```
 */
function isWordCharacter(character: string,): boolean {
  /**
   The character's code point.
   */
  const code = character.charCodeAt(0,);
  return ((code >= 48) && (code <= 57))
    || ((code >= 97) && (code <= 122))
    || (character === '-')
    || (character === '_');
}

/**
 Whether a lower-case line names one command word, not part of a file name.

 @param line - the lower-case line

 @param word - the lower-case command word

 @returns whether the word stands between characters that are not word characters

 @example
 ```ts
 hasCommandWord({ line: 'sudo apt-get update', word: 'apt-get' }); // true
 hasCommandWord({ line: 'node apt-get-update-for-ubuntu-package-lists.ts', word: 'apt-get' }); // false
 ```
 */
function hasCommandWord({ line, word, }: { readonly line: string; readonly word: string; },): boolean {
  let from = 0;
  while (from <= (line.length - word.length)) {
    /**
     Position of the next occurrence at or after the cursor.
     */
    const at = line.indexOf(word, from,);
    if (at === (-1)) return false;
    /**
     The character before the word, when one stands there.
     */
    const before = at === 0 ? undefined : line[at - 1];
    /**
     The character after the word, when one stands there.
     */
    const after = line[at + word.length];
    if (((before === undefined) || (!isWordCharacter(before,)))
      && ((after === undefined) || (!isWordCharacter(after,)))) return true;
    from = at + 1;
  }
  return false;
}

/**
 Whether a lower-case line passes one option with the expected value, allowing spaces around the equals sign.

 @param line - the lower-case line

 @param name - the lower-case option name

 @param value - the lower-case option value

 @returns whether the option stands with that value

 @example
 ```ts
 passesOption({ line: 'apt-get -o dir::etc::sourceparts=- update', name: 'dir::etc::sourceparts', value: '-' }); // true
 ```
 */
function passesOption({
  line,
  name,
  value,
}: {
  readonly line: string;
  readonly name: string;
  readonly value: string;
},): boolean {
  let from = 0;
  while (from <= (line.length - name.length)) {
    /**
     Position of the next occurrence of the option name at or after the cursor.
     */
    const at = line.indexOf(name, from,);
    if (at === (-1)) return false;
    /**
     Where the character after the option name is read.
     */
    let cursor = at + name.length;
    while ((line[cursor] === ' ') || (line[cursor] === '\t')) cursor += 1;
    if (line[cursor] === '=') {
      cursor += 1;
      while ((line[cursor] === ' ') || (line[cursor] === '\t')) cursor += 1;
      if (line.startsWith(value, cursor,)) {
        /**
         The character after the value, when one stands there.
         */
        const after = line[cursor + value.length];
        if ((after === undefined) || OPTION_VALUE_ENDINGS.has(after,)) return true;
      }
    }
    from = at + 1;
  }
  return false;
}

/**
 Whether a line passes both options that ask only Ubuntu's own package lists.

 @param line - one run-step line

 @returns whether it names Ubuntu's sourcelist and switches the source-parts folder off

 @example
 ```ts
 hasUbuntuOnlyAptOptions('sudo apt-get -o Dir::Etc::sourceparts=- -o Dir::Etc::sourcelist=/etc/apt/sources.list.d/ubuntu.sources update'); // true
 ```
 */
function hasUbuntuOnlyAptOptions(line: string,): boolean {
  /**
   The line lower-case, since option names are case-insensitive.
   */
  const lower = line.toLowerCase();
  return passesOption({
    line: lower,
    name: UBUNTU_SOURCELIST_OPTION_NAME,
    value: UBUNTU_PACKAGE_LISTS_FILE_LOWER,
  },)
    && passesOption({
      line: lower,
      name: SOURCEPARTS_OPTION_NAME,
      value: SOURCEPARTS_OFF_VALUE,
    },);
}

/**
 Whether one run-step line calls `apt-get update` without both options that ask only Ubuntu's own package lists.

 @param trimmed - one run-step line, without surrounding whitespace

 @returns whether it is a plain `apt-get update`

 @example
 ```ts
 isPlainAptGetUpdateLine('sudo apt-get update'); // true
 isPlainAptGetUpdateLine('node package/monorepo-task/core-exec/src/apt-get-update-for-ubuntu-package-lists.ts'); // false
 ```
 */
export function isPlainAptGetUpdateLine(trimmed: string,): boolean {
  if ((trimmed === '') || trimmed.startsWith('#',)) return false;
  /**
   The line lower-case for the command and option scans.
   */
  const lower = trimmed.toLowerCase();
  if (!hasCommandWord({ line: lower, word: APT_GET_COMMAND_WORD, })
    || !hasCommandWord({ line: lower, word: UPDATE_COMMAND_WORD, })) return false;
  return !hasUbuntuOnlyAptOptions(trimmed,);
}

//endregion The linear scan
