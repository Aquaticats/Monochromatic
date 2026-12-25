/**
 Telling whether one run-step line calls `apt-get update` without the options that ask only Ubuntu's own package lists.

 The scan is a linear character walk with no regular expression. A word must sit between characters that are not word
 characters, so a file name such as `apt-get-update-for-ubuntu-package-lists.ts` is not a command; an option may have
 spaces around its equals sign and any case in its name, as `apt-get(8)` accepts.

 @module
 */

import {
  hasUbuntuOnlyAptOptions,
} from './ci-push-checks-workflow-apt-get-update-apt-options.ts';

//region The words the scan looks for

/**
 The command that starts a package-list update.
 */
const APT_GET_COMMAND_WORD = 'apt-get';

/**
 The command word a package-list update ends with.
 */
const UPDATE_COMMAND_WORD = 'update';

/**
 The lower-case characters that can sit inside a command word or a file name.
 */
const WORD_CHARACTERS = 'abcdefghijklmnopqrstuvwxyz0123456789-_';

//endregion The words the scan looks for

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
  return WORD_CHARACTERS.includes(character,);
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
function hasCommandWord({
  line,
  word,
}: {
  readonly line: string;
  readonly word: string;
},): boolean {
  for (let from = 0; from <= (line.length - word.length); from += 1) {
    /**
     Position of the next occurrence at or after the cursor.
     */
    const at = line.indexOf(
      word,
      from,
    );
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
  }
  return false;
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
  /**
   Whether the line names the command word that starts a package-list update.
   */
  const namesAptGet = hasCommandWord({
    line: lower,
    word: APT_GET_COMMAND_WORD,
  },);
  /**
   Whether the line names the update command word.
   */
  const namesUpdate = hasCommandWord({
    line: lower,
    word: UPDATE_COMMAND_WORD,
  },);
  if (namesAptGet && namesUpdate) return !hasUbuntuOnlyAptOptions(trimmed,);
  return false;
}

//endregion The linear scan
