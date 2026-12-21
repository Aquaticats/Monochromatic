/**
 Shared local guest name rules for mvm and vmsync.
 Cloud providers can require a narrower alphabet after this check.

 @module
 */

import { isAlphaNum, } from '@monochromatic-dev/agent-harness-shared-text-scan/ts';

//region Name characters

/**
 Whether a single character can follow the first character of a guest name.

 @param c - character being considered for a guest name

 @returns whether it is an ASCII letter, digit, underscore or hyphen

 @example
 ```ts
 isVmNameChar('_'); // true
 isVmNameChar('.'); // false
 ```
 */
export function isVmNameChar(c: string,): boolean {
  return (c.length === 1) && (isAlphaNum(c,) || (c === '_')
    || (c === '-'));
}

/**
 Require an ASCII letter or digit first so a name cannot begin with a command option.

 @param name - proposed guest name before any path or provider operation

 @returns whether every character is suitable for its position
 */
function isValidVmName(name: string,): boolean {
  if (!isAlphaNum(name.charAt(0,),))
    return false;
  for (const c of name.slice(1,)) {
    if (!isVmNameChar(c,))
      return false;
  }
  return true;
}

//endregion Name characters

//region Shared diagnostic

/**
 The existing diagnostic is part of both command interfaces.
 */
export class InvalidVmNameError extends Error {
  /**
   Identify invalid names separately from filesystem failures.
   */
  override readonly name = 'InvalidVmNameError';

  /**
   @param name - input to identify in the shared refusal
   */
  constructor(name: string,) {
    super(`invalid VM name: ${name} (must start with alphanumeric, contain only alphanumerics, hyphens, underscores)`,);
  }
}

/**
 Check a guest name before using it as a path component or sending it to a backend.

 @param name - proposed guest name

 @throws InvalidVmNameError when the name is empty, starts with punctuation or contains an invalid character

 @example
 ```ts
 validateName('my-vm-01');
 validateName('../guest'); // throws
 ```
 */
export function validateName(name: string,): void {
  if (!isValidVmName(name,))
    throw new InvalidVmNameError(name,);
}

//endregion Shared diagnostic
