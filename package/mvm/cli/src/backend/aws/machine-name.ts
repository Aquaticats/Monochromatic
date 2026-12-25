/**
 Which names an AWS machine may have: they go into tags, launch template names
 and schedule names.

 @module
 */

import { validateName, } from '../../config.ts';
import { AWS_MAX_NAME_LENGTH, } from './machine-settings.ts';

/**
 Whether a character may stand in an AWS machine's name.

 @param c - one character

 @returns whether it is a lowercase letter, a digit or a hyphen
 */
function isNameCharacter(c: string,): boolean {
  return ((c >= 'a') && (c <= 'z')) || ((c >= '0') && (c <= '9'))
    || (c === '-');
}

/**
 Refuses a name the AWS backend cannot carry.

 @param name - machine name without the mvm- prefix

 @throws Error naming what a name may hold

 @example
 ```ts
 validateAwsName('dev-01');
 ```
 */
export function validateAwsName(name: string,): void {
  validateName(name,);
  if ((name.length > AWS_MAX_NAME_LENGTH) || (!name.split('',)
    .every(isNameCharacter,))) {
    throw new Error(
      `an AWS machine's name holds lowercase letters, digits and hyphens, at most ${String(AWS_MAX_NAME_LENGTH,)} characters, and "${name}" does not: choose another name`,
    );
  }
}
