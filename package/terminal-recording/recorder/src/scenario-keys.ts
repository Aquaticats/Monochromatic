/**
 Named keys a scenario can press and the bytes each one sends.
 */

/**
 Named keys a scenario may send that have no printable text.

 `Control-C` is the interrupt key required by the `node-pty` vet, and `Enter`
 and `Control-D` end a shell or submit input. Arrow keys let a scenario pick
 a suggestion or history entry.
 */
export const SCENARIO_KEYS = [
  'Enter',
  'Tab',
  'Backspace',
  'Escape',
  'Up',
  'Down',
  'Left',
  'Right',
  'Control-C',
  'Control-D',
] as const;

/**
 One named key a scenario can press.
 */
export type ScenarioKey = (typeof SCENARIO_KEYS)[number];

/**
 Bytes each named key sends to the terminal.
 */
const KEY_BYTES: Readonly<Record<ScenarioKey, string>> = {
  Enter: '\r',
  Tab: '\t',
  Backspace: '\u007F',
  Escape: '\u001B',
  Up: '\u001B[A',
  Down: '\u001B[B',
  Left: '\u001B[D',
  Right: '\u001B[C',
  'Control-C': '\u0003',
  'Control-D': '\u0004',
};

/**
 Whether a value is one of the named keys a scenario may press.

 @param value - unknown key value

 @returns whether the value is a {@link ScenarioKey}

 @example
 ```ts
 const valid = isScenarioKey('Control-C');
 ```
 */
export function isScenarioKey(value: unknown,): value is ScenarioKey {
  /**
   The same list, typed so that any value can be looked up in it.
   */
  const known: readonly unknown[] = SCENARIO_KEYS;
  return known.includes(value,);
}

/**
 Bytes sent for a named key.

 @param key - named key from a scenario

 @returns the byte sequence to write to the terminal

 @example
 ```ts
 const interrupt = keyBytesOf('Control-C');
 ```
 */
export function keyBytesOf(key: ScenarioKey,): string {
  return KEY_BYTES[key];
}
