/**
 The held-output bound a Bash command's output is filtered within: the harness read-back window,
 its default and ceiling, and the byte bound the filter holds at most. @module
 */

import {
  isDigit,
} from '@monochromatic-dev/agent-harness-shared-text-scan/ts';

//region Held-output bound

/**
 Environment variable Claude Code reads to size how much of a Bash command's
 output reaches the model.
 */
const HARNESS_READ_BACK_VARIABLE = 'BASH_MAX_OUTPUT_LENGTH';

/**
 Characters of a command's output Claude Code reads back when
 {@link HARNESS_READ_BACK_VARIABLE} is unset: that variable's documented default
 of 30,000 (https://code.claude.com/docs/en/env-vars).
 */
const HARNESS_READ_BACK_CHARS_DEFAULT = 30_000;

/**
 Largest read-back window the same variable can declare, 150,000 characters per
 the same page, `BASH_MAX_OUTPUT_LENGTH`: "default: 30000; maximum: 150000".
 A larger number is clamped to it, because the harness reads no more and holding
 more would only cost the filter memory.
 */
const HARNESS_READ_BACK_CHARS_CEILING = 150_000;

/**
 Bytes one UTF-8 code point can take at most, so a read-back window of `n`
 characters covers at most `4n` bytes whatever text fills it.
 */
const MAX_UTF8_BYTES_PER_CODE_POINT = 4;

/**
 Bytes of a command's output the filter holds for filtering, and past which it
 forwards the arriving bytes unfiltered.
 
 The harness's own read-back window read as bytes: the filter holds
 {@link MAX_UTF8_BYTES_PER_CODE_POINT} bytes for each character that window can
 carry, so the part it filters covers every byte the harness could keep, and no
 command's output size decides how much memory the filter holds.
 
 @param env - environment the harness gives the piped command
 
 @returns bytes the filter holds at most, 120,000 by default and 600,000 at the ceiling
 
 @example
 ```ts
 heldOutputBoundBytes({ BASH_MAX_OUTPUT_LENGTH: '4000' }); // 16000
 ```
 */
function heldOutputBoundBytes(env: Readonly<NodeJS.ProcessEnv>,): number {
  return readBackChars(env,) * MAX_UTF8_BYTES_PER_CODE_POINT;
}

/**
 Read-back window the harness declares, in characters, or its documented
 default when the variable is absent or unusable.
 
 @param env - environment the harness gives the piped command
 
 @returns characters the harness reads back, at most {@link HARNESS_READ_BACK_CHARS_CEILING}
 */
function readBackChars(env: Readonly<NodeJS.ProcessEnv>,): number {
  /**
   Value as the harness's variable spells it, absent when it is unset.
   */
  const declared = env[HARNESS_READ_BACK_VARIABLE];
  if ((declared === undefined) || (!isDecimalDigits(declared,)))
    return HARNESS_READ_BACK_CHARS_DEFAULT;
  /**
   Declared window, clamped to the harness's own ceiling.
   */
  const declaredChars = Math.trunc(Number(declared,),);
  if (declaredChars <= 0)
    return HARNESS_READ_BACK_CHARS_DEFAULT;
  return Math.min(
    declaredChars,
    HARNESS_READ_BACK_CHARS_CEILING,
  );
}

/**
 Whether `value` is a non-empty run of decimal digits, the only shape the
 harness reads as a character count.
 
 @param value - candidate character count
 
 @returns whether every character of the value is a decimal digit
 
 @example
 ```ts
 isDecimalDigits('30000'); // true
 isDecimalDigits('30k');   // false
 ```
 */
function isDecimalDigits(value: string,): boolean {
  if (value.length === 0)
    return false;
  for (const character of value) {
    if (!isDigit(character,))
      return false;
  }
  return true;
}

//endregion Held-output bound

export {
  heldOutputBoundBytes,
  HARNESS_READ_BACK_CHARS_CEILING,
  HARNESS_READ_BACK_CHARS_DEFAULT,
  HARNESS_READ_BACK_VARIABLE,
  MAX_UTF8_BYTES_PER_CODE_POINT,
};
