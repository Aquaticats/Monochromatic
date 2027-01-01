/**
 QEMU monitor key names for typed characters and named keys.
 */

import { ScenarioError, } from '@monochromatic-dev/terminal-recording-recorder/ts/errors.ts';

/**
 Punctuation that differs from its QEMU key name.
 */
const SPECIAL_KEYS: Readonly<Record<string, string>> = {
  ' ': 'spc',
  '-': 'minus',
  '.': 'dot',
  '/': 'slash',
  '\\': 'backslash',
  '|': 'shift-backslash',
};

/**
 Named keys a scenario can press.
 */
const NAMED_KEYS: Readonly<Record<string, string>> = {
  enter: 'ret',
  left: 'left',
  newtab: 'ctrl-shift-t',
};

/**
 QEMU key name for one typed character.

 @param character - one character typed

 @returns QEMU monitor key name

 @throws ScenarioError when the character has no key mapping

 @internal
 */
export function typeKeyOf(character: string,): string {
  if ('abcdefghijklmnopqrstuvwxyz0123456789'.includes(character,)) {
    return character;
  }
  if ('ABCDEFGHIJKLMNOPQRSTUVWXYZ'.includes(character,)) {
    return `shift-${character.toLowerCase()}`;
  }
  /**
   Mapped QEMU key name, or undefined when unmapped.
   */
  const special = SPECIAL_KEYS[character];
  if (special === undefined) {
    throw new ScenarioError(`no key mapping for character ${JSON.stringify(character,)}`,);
  }
  return special;
}

/**
 QEMU key name for a named scenario key.

 @param key - named key from a scenario step

 @returns QEMU monitor key name

 @throws ScenarioError when the key is not a named key

 @internal
 */
export function namedKeyOf(key: string,): string {
  /**
   Mapped QEMU key name, or undefined for an unknown key.
   */
  const mapped = NAMED_KEYS[key.toLowerCase()];
  if (mapped === undefined) {
    throw new ScenarioError(`unknown named key ${JSON.stringify(key,)}`,);
  }
  return mapped;
}
