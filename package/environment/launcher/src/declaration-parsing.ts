/**
 Parses and validates the JSON values of the environment declarations.

 @module
 */

import {
  caughtValueText,
} from '@monochromatic-dev/caught-value-core/ts';

import {
  EnvironmentDeclarationError,
} from './declaration-types.ts';

//region Value checks

/**
 Whether a parsed JSON value is a plain object.

 @param value - parsed value to inspect

 @returns `true` when the value is a non-array object

 @example
 ```ts
 if (isRecord(value)) console.log(Object.keys(value));
 ```
 */
export function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Whether an error is a Node filesystem error with the named code.

 @param error - caught value to inspect

 @param code - filesystem code that identifies the want

 @returns `true` when the value is an Error whose `code` equals the wanted code

 @example
 ```ts
 if (isFilesystemError({ error, code: 'ENOENT' }))
   return ABSENT_FILE;
 ```
 */
export function isFilesystemError(
  {
    error,
    code,
  }: {
    readonly error: unknown;
    readonly code: string;
  },
): boolean {
  if (!Error.isError(error,))
    return false;
  if (!('code' in error))
    return false;
  return error.code === code;
}

/**
 Whether a character may start an environment variable name.

 @param character - one character of a name

 @returns `true` for an ASCII letter or underscore

 @example
 ```ts
 expect(isNameStartCharacter('A')).toBe(true);
 ```
 */
function isNameStartCharacter(character: string,): boolean {
  return ((character >= 'A') && (character <= 'Z'))
    || ((character >= 'a') && (character <= 'z'))
    || (character === '_');
}

/**
 Whether a character may continue an environment variable name.

 @param character - one character after the first

 @returns `true` for an ASCII letter, digit or underscore

 @example
 ```ts
 expect(isNameCharacter('7')).toBe(true);
 ```
 */
function isNameCharacter(character: string,): boolean {
  return isNameStartCharacter(character,)
    || ((character >= '0') && (character <= '9'));
}

/**
 Whether a name is a plain environment variable identifier.

 @param name - name read from a declaration

 @returns `true` for an ASCII letter or underscore followed by letters, digits or underscores

 @example
 ```ts
 expect(isPlainEnvironmentName('ANDROID_HOME')).toBe(true);
 ```
 */
function isPlainEnvironmentName({ name, }: { readonly name: string; },): boolean {
  if (name.length === 0)
    return false;
  /**
   First character of the candidate name.
   */
  const first = name.charAt(0,);
  if (!isNameStartCharacter(first,))
    return false;
  for (const character of name.slice(1,)) {
    if (!isNameCharacter(character,))
      return false;
  }
  return true;
}

/**
 Whether a path entry is a safe checkout-relative directory.

 @param entry - path entry read from a declaration

 @returns `true` when the entry is relative with real segments only

 @example
 ```ts
 expect(isSafeRelativePathEntry('.cache/chromapm-bin')).toBe(true);
 ```
 */
export function isSafeRelativePathEntry({ entry, }: { readonly entry: string; },): boolean {
  if ((entry === '') || entry.startsWith('/',))
    return false;
  for (const segment of entry.split('/',)) {
    if ((segment === '') || (segment === '.')
      || (segment === '..'))
      return false;
  }
  return true;
}

//endregion Value checks

//region JSON validation

/**
 Parses JSON text or raises a declaration failure naming the file.

 @param path - declaration file path

 @param text - file text to parse

 @returns parsed JSON value

 @throws EnvironmentDeclarationError when the text is not valid JSON

 @example
 ```ts
 const value = parseDeclarationJson({ path, text });
 ```
 */
export function parseDeclarationJson(
  {
    path,
    text,
  }: {
    readonly path: string;
    readonly text: string;
  },
): unknown {
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new EnvironmentDeclarationError({
      message: `environment declaration ${path} is not valid JSON: ${caughtValueText(error,)}`,
    },);
  }
}

/**
 Validates a JSON value as an object mapping environment names to string values.

 @param path - declaration file path naming the failure

 @param field - field name inside the declaration

 @param value - parsed value to validate

 @returns the validated string map

 @throws EnvironmentDeclarationError when the value is not an object of strings

 @example
 ```ts
 const variables = readVariables({ path, field: 'variables', value });
 ```
 */
export function readVariables(
  {
    path,
    field,
    value,
  }: {
    readonly path: string;
    readonly field: string;
    readonly value: unknown;
  },
): Record<string, string> {
  if (!isRecord(value,)) {
    throw new EnvironmentDeclarationError({
      message: `environment declaration ${path} field ${field} must be an object of string values`,
    },);
  }
  /**
   Validated variable map being filled.
   */
  const variables: Record<string, string> = {};
  for (const [name, entry] of Object.entries(value,)) {
    if ((typeof entry) !== 'string') {
      throw new EnvironmentDeclarationError({
        message: `environment declaration ${path} field ${field}.${name} must be a string`,
      },);
    }
    if (!isPlainEnvironmentName({ name, },)) {
      throw new EnvironmentDeclarationError({
        message: `environment declaration ${path} field ${field} names ${name}, which is not a plain environment variable name`,
      },);
    }
    variables[name] = entry;
  }
  return variables;
}

/**
 Validates a JSON value as an array of safe checkout-relative path entries.

 @param path - declaration file path naming the failure

 @param field - field name inside the declaration

 @param value - parsed value to validate

 @returns the validated path entries

 @throws EnvironmentDeclarationError when the value is not an array of safe relative paths

 @example
 ```ts
 const entries = readPathEntries({ path, field: 'pathEntries', value });
 ```
 */
export function readPathEntries(
  {
    path,
    field,
    value,
  }: {
    readonly path: string;
    readonly field: string;
    readonly value: unknown;
  },
): string[] {
  if (!Array.isArray(value,)) {
    throw new EnvironmentDeclarationError({
      message: `environment declaration ${path} field ${field} must be an array of relative directory paths`,
    },);
  }
  /**
   Validated path entries being collected.
   */
  const entries: string[] = [];
  for (const entry of value) {
    if ((typeof entry) !== 'string') {
      throw new EnvironmentDeclarationError({
        message: `environment declaration ${path} field ${field} must hold only strings`,
      },);
    }
    if (!isSafeRelativePathEntry({ entry, },)) {
      throw new EnvironmentDeclarationError({
        message: `environment declaration ${path} field ${field} holds ${entry}, which is not a checkout-relative path without empty, . or .. segments`,
      },);
    }
    entries.push(entry,);
  }
  return entries;
}

//endregion JSON validation
