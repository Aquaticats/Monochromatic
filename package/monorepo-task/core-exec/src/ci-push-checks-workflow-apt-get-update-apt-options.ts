/**
 Checking whether one run-step line passes both `apt-get` options that ask only Ubuntu's own package lists.

 The scan is a linear character walk with no regular expression. An option name is read in any case, with spaces
 around its equals sign and before its value, as `apt-get(8)` accepts.

 @module
 */

import {
  UBUNTU_PACKAGE_LISTS_FILE,
} from './apt-get-update-arguments-for-ubuntu-package-lists.ts';

//region The options the scan looks for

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

//endregion The options the scan looks for

//region The linear scan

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
  for (let from = 0; from <= (line.length - name.length); from += 1) {
    /**
     Position of the next occurrence of the option name at or after the cursor.
     */
    const at = line.indexOf(
      name,
      from,
    );
    if (at === (-1)) return false;
    /**
     Where the character after the option name is read.
     */
    let cursor = at + name.length;
    while ((line[cursor] === ' ') || (line[cursor] === '\t')) cursor += 1;
    if (line[cursor] === '=') {
      cursor += 1;
      while ((line[cursor] === ' ') || (line[cursor] === '\t')) cursor += 1;
      if (line.startsWith(
        value,
        cursor,
      )) {
        /**
         The character after the value, when one stands there.
         */
        const after = line[cursor + value.length];
        if ((after === undefined) || OPTION_VALUE_ENDINGS.has(after,)) return true;
      }
    }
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
export function hasUbuntuOnlyAptOptions(line: string,): boolean {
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

//endregion The linear scan
