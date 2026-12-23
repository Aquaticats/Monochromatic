/**
 Turning scenario type text and named keys into QEMU sendkey names.
 */

import {
  WindowsDesktopVideoError,
} from './errors.ts';

/**
 Hold time QEMU uses for every `sendkey` call, in milliseconds.
 */
export const SENDKEY_HOLD_MS = 25;

/**
 First code point of ASCII lowercase letters.
 */
const LOWERCASE_A_CODE = 0x61;

/**
 Last code point of ASCII lowercase letters.
 */
const LOWERCASE_Z_CODE = 0x7A;

/**
 First code point of ASCII uppercase letters.
 */
const UPPERCASE_A_CODE = 0x41;

/**
 Last code point of ASCII uppercase letters.
 */
const UPPERCASE_Z_CODE = 0x5A;

/**
 First code point of ASCII digits.
 */
const DIGIT_ZERO_CODE = 0x30;

/**
 Last code point of ASCII digits.
 */
const DIGIT_NINE_CODE = 0x39;

/**
 Named keys a scenario can press, mapped to QEMU monitor key names.
 */
export const NAMED_KEYS: Readonly<Record<string, string>> = {
  Backspace: 'backspace',
  Delete: 'delete',
  Down: 'down',
  Enter: 'ret',
  Escape: 'esc',
  Left: 'left',
  Right: 'right',
  Space: 'spc',
  Tab: 'tab',
  Up: 'up',
};

/**
 QEMU key names for printable ASCII characters without Shift.
 */
const PLAIN_CHARACTERS: Readonly<Record<string, string>> = {
  ' ': 'spc',
  '!': 'shift-1',
  '"': 'shift-apostrophe',
  '#': 'shift-3',
  '$': 'shift-4',
  '%': 'shift-5',
  '&': 'shift-7',
  "'": 'apostrophe',
  '(': 'shift-9',
  ')': 'shift-0',
  '*': 'shift-8',
  '+': 'shift-equal',
  ',': 'comma',
  '-': 'minus',
  '.': 'dot',
  '/': 'slash',
  ':': 'shift-semicolon',
  ';': 'semicolon',
  '<': 'shift-comma',
  '=': 'equal',
  '>': 'shift-dot',
  '?': 'shift-slash',
  '@': 'shift-2',
  '[': 'bracket_left',
  '\\': 'backslash',
  ']': 'bracket_right',
  '^': 'shift-6',
  '_': 'shift-minus',
  '`': 'grave_accent',
  '{': 'shift-bracket_left',
  '|': 'shift-backslash',
  '}': 'shift-bracket_right',
  '~': 'shift-grave_accent',
};

/**
 QEMU key name for one typed character.

 @param character - one-character string to type

 @returns QEMU sendkey name

 @throws WindowsDesktopVideoError when the character cannot be typed

 @example
 ```ts
 typeKeyOf('a'); // 'a'
 typeKeyOf('A'); // 'shift-a'
 ```
 */
export function typeKeyOf(character: string,): string {
  if (character.length !== 1) {
    throw new WindowsDesktopVideoError({
      detail: `cannot type "${character}": type text sends one character at a time`,
    },);
  }
  /**
   Key name for a character that needs no Shift.
   */
  const plain = PLAIN_CHARACTERS[character];
  if (plain !== undefined)
    return plain;
  /**
   Unicode code point of the character, used to pick letters and digits.
   */
  const code = character.codePointAt(0,) ?? 0;
  if ((code >= LOWERCASE_A_CODE) && (code <= LOWERCASE_Z_CODE))
    return character;
  if ((code >= UPPERCASE_A_CODE) && (code <= UPPERCASE_Z_CODE))
    return `shift-${character.toLowerCase()}`;
  if ((code >= DIGIT_ZERO_CODE) && (code <= DIGIT_NINE_CODE))
    return character;
  throw new WindowsDesktopVideoError({
    detail: `cannot type "${character}": only printable ASCII characters have QEMU key names`,
  },);
}

/**
 QEMU sendkey name for a scenario's named key.

 @param key - named key from {@link NAMED_KEYS}

 @returns QEMU sendkey name

 @throws WindowsDesktopVideoError when the key has no mapping


 @example
 ```ts
 namedKeyOf('enter');
 ```
  */
export function namedKeyOf(key: string,): string {
  /**
   QEMU key name registered for the named key.
   */
  const qemuKey = NAMED_KEYS[key];
  if (qemuKey === undefined) {
    throw new WindowsDesktopVideoError({
      detail: `unknown key "${key}"; use one of ${Object.keys(NAMED_KEYS,)
        .join(', ',)}`,
    },);
  }
  return qemuKey;
}

/**
 Whether a value names a key a scenario can press.

 @param value - unknown key value

 @returns whether the value is in {@link NAMED_KEYS}


 @example
 ```ts
 isNamedKey('enter');
 ```
  */
export function isNamedKey(value: unknown,): value is string {
  return ((typeof value) === 'string')
    && (Object.hasOwn(
      NAMED_KEYS,
      value,
    ));
}
