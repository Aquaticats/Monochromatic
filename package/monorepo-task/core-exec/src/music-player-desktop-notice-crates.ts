/**
 Both desktop smoke tests check the crates behind the UI, audio decoding, fingerprints, encrypted peak cache and Search.
 The notice generator checks every linked dependency before these checks run.

 @module
 */

import {
  say,
  StepExitError,
} from './github-actions-step-support.ts';

/**
 Whether one line of the notices text starts with the crate name and a version digit, as `grep --extended-regexp
 "^CRATE [0-9]"` checks.

 @param text - Whole notices file text

 @param crate - Crate name to look for

 @returns True when a line begins with `crate` and a space followed by a digit

 @example
 ```ts
 const named = noticesNameCrate({ text: 'slint 1.18.1\n', crate: 'slint', },); // true
 ```
 */
function noticesNameCrate(
  {
    text,
    crate,
  }: {
    readonly text: string;
    readonly crate: string;
  },
): boolean {
  /**
   The line prefix a crate entry has.
   */
  const prefix = `${crate} `;
  for (const line of text.split('\n',)) {
    if (!line.startsWith(prefix,))
      continue;
    /**
     The character after the crate name and space.
     */
    const next = line[prefix.length] ?? '';
    if (('0' <= next) && (next <= '9'))
      return true;
  }
  return false;
}

/**
 Verify the shared dependencies and those specific to the runtime under test.

 @param text - Embedded notices printed by the release binary

 @param additionalCrates - Crates specific to the platform or its audio backend

 @returns Names for the smoke test log

 @throws {@link StepExitError} When a crate has no versioned entry

 @example
 ```ts
 const names = checkDesktopNoticeCrates({ text: licenses, additionalCrates: ['windows'] });
 ```
 */
export function checkDesktopNoticeCrates(
  {
    text,
    additionalCrates,
  }: {
    readonly text: string;
    readonly additionalCrates: readonly string[];
  },
): string {
  /**
   Every desktop target includes the same player libraries.
   */
  const crates = [
    'slint',
    'opus1',
    'oxideav-opus',
    'rusty_vorbis',
    'twox-hash',
    'aes-gcm',
    'icu_collator',
    ...additionalCrates,
  ];
  for (const crate of crates) {
    if (!noticesNameCrate({
      text,
      crate,
    },)) {
      say(`::error::The license notices printed by --licenses do not name the crate ${crate}.`,);
      throw new StepExitError(1,);
    }
  }
  return crates.join(' ',);
}
