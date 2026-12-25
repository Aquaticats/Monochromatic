/**
 Readers of one field of an object of the registry file: a switch, a line of text, a plain name, a list of names, and the
 refusal of a field no reader uses. Every refusal names the file, the entry and the field.

 @module
 */

import { usesOnly, } from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';

import { registryFileName, } from './constants.ts';
import { CrateReleaseError, } from './error.ts';
import { hasControlCharacter, } from './validate.ts';

/**
 The fields of an object of the registry file and where it sits, for messages.
 */
export type Fields = {
  readonly fields: Readonly<Record<string, unknown>>;
  readonly label: string;
};

/**
 Refuse a value of the registry file.

 @param label - where the value sits

 @param expectation - what a valid value is

 @param value - the refused value

 @returns the error to throw

 @example
 ```ts
 refused({ label: 'crate "a" "title"', expectation: 'text', value: 1 });
 ```
 */
export function refused({
  label,
  expectation,
  value,
}: {
  readonly label: string;
  readonly expectation: string;
  readonly value: unknown;
}): CrateReleaseError {
  return new CrateReleaseError(`${registryFileName}: ${label} needs ${expectation}; got ${JSON.stringify(value)}.`);
}

/**
 Read an optional switch.

 @param fields - the object's fields

 @param label - where the object sits

 @param key - field name

 @param fallback - value of an absent field

 @returns the switch

 @throws CrateReleaseError when the field holds anything else

 @example
 ```ts
 flag({ fields: {}, label: 'crate "a"', key: 'licenses', fallback: true });
 ```
 */
export function flag({
  fields,
  label,
  key,
  fallback,
}: Fields & {
  readonly key: string;
  readonly fallback: boolean;
}): boolean {
  /**
   The field as written.
   */
  const value = fields[key];
  if (value === undefined)
    return fallback;
  if ((typeof value) !== 'boolean')
    throw refused({
      label: `${label} "${key}"`,
      expectation: 'true or false',
      value,
    });
  return value as boolean;
}

/**
 Read an optional line of text, which reaches a release title or its notes.

 @param fields - the object's fields

 @param label - where the object sits

 @param key - field name

 @returns the text, empty when the field is absent

 @throws CrateReleaseError when the field is not one line of text

 @example
 ```ts
 line({ fields: { title: 'a' }, label: 'crate "a"', key: 'title' });
 ```
 */
export function line({
  fields,
  label,
  key,
}: Fields & { readonly key: string; }): string {
  /**
   The field as written.
   */
  const value = fields[key];
  if (value === undefined)
    return '';
  if (((typeof value) !== 'string') || hasControlCharacter(value as string))
    throw refused({
      label: `${label} "${key}"`,
      expectation: 'one line of text',
      value,
    });
  return value as string;
}

/**
 Read an optional name made of the given characters.

 @param fields - the object's fields

 @param label - where the object sits

 @param key - field name

 @param allowed - characters the name may hold

 @returns the name, empty when the field is absent

 @throws CrateReleaseError when the field is not such a name

 @example
 ```ts
 slug({ fields: { publishCache: 'fs' }, label: 'crate "a"', key: 'publishCache', allowed: 'fs' });
 ```
 */
export function slug({
  fields,
  label,
  key,
  allowed,
}: Fields & {
  readonly key: string;
  readonly allowed: string;
}): string {
  /**
   The field as written.
   */
  const value = line({
    fields,
    label,
    key,
  });
  if ((value !== '') && (!usesOnly({
    text: value,
    allowed,
  })))
    throw refused({
      label: `${label} "${key}"`,
      expectation: 'a plain name',
      value,
    });
  return value;
}

/**
 Read an optional list of names.

 @param fields - the object's fields

 @param label - where the object sits

 @param key - field name

 @param parse - checks one name, throwing for an unsafe one

 @returns the names, empty when the field is absent

 @throws CrateReleaseError when the field is not a list of text or a name is refused

 @example
 ```ts
 names({ fields: {}, label: 'crate "a"', key: 'publishWaitsFor', parse: (value) => value });
 ```
 */
export function names({
  fields,
  label,
  key,
  parse,
}: Fields & {
  readonly key: string;
  readonly parse: (value: string) => string;
}): readonly string[] {
  /**
   The field as written.
   */
  const value = fields[key];
  if (value === undefined)
    return [];
  if ((!Array.isArray(value))
    || (!(value as readonly unknown[]).every(function isText(item) {
      return (typeof item) === 'string';
    })))
    throw refused({
      label: `${label} "${key}"`,
      expectation: 'a list of names',
      value,
    });
  return (value as readonly string[]).map(function parseName(item) {
    return parse(item);
  });
}

/**
 Refuse an object that holds a field no reader uses.

 @param fields - the object's fields

 @param label - where the object sits

 @param allowed - the fields it may hold

 @throws CrateReleaseError naming the unknown fields and the known ones

 @example
 ```ts
 refuseUnknownFields({ fields: {}, label: 'crate "a"', allowed: [] });
 ```
 */
export function refuseUnknownFields({
  fields,
  label,
  allowed,
}: Fields & { readonly allowed: readonly string[]; }): void {
  /**
   Fields the object holds that no reader uses.
   */
  const unknown = Object.keys(fields)
    .filter(function isUnknown(key) {
      return !allowed.includes(key);
    });
  if (unknown.length > 0)
    throw new CrateReleaseError(
      `${registryFileName}: ${label} has unknown fields ${JSON.stringify(unknown)}; the fields are ${JSON.stringify(allowed)}.`,
    );
}
