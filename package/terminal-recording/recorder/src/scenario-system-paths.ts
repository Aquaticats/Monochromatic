/**
 Validation of scenario system path declarations.

 A scenario whose recorded program reads or writes fixed system paths, such as
 a root command that reads `/etc/<name>.conf` and replaces files under
 `/usr/lib`, declares those paths here. Files are mounted read-only unless a
 directory entry makes a folder and the files under it writable.
 */

import { ScenarioError, } from './errors.ts';
import { isUnknownRecord, } from './unknown-record.ts';

/**
 Sentinel returned when a scenario declares no system paths.
 */
export const NO_SYSTEM_PATHS: unique symbol = Symbol('systemPaths field was absent',);

/**
 Absolute system path prefixes a scenario may declare.
 */
const ALLOWED_SYSTEM_PATH_PREFIXES: readonly string[] = [
  '/etc/',
  '/usr/lib/',
  '/var/log/',
  '/run/',
] as const;

/**
 Exact system directories a scenario may declare as writable folders.
 */
const ALLOWED_SYSTEM_DIRECTORIES: readonly string[] = [
  '/run',
  '/var/log',
] as const;

/**
 Characters one system path segment may contain.
 */
const SYSTEM_PATH_SEGMENT_CHARACTERS =
  'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789._+@-';

/**
 Reports whether one character is allowed in a system path segment.

 @param character - one character of a path segment

 @returns whether the character may appear in a segment
 */
function isSegmentCharacter(character: string,): boolean {
  return SYSTEM_PATH_SEGMENT_CHARACTERS.includes(character,);
}

/**
 One declared path inside the recording container.

 A file carries its text in `content`. An entry with `directory: true`
 creates an empty writable folder and hosts every declared file beneath it.
 */
export type ScenarioSystemPath = Readonly<{
  path: string;
  content?: string;
  directory?: boolean;
}>;

/**
 Reports whether a normalized path stays inside the allowed system prefixes.

 @param path - normalized absolute path

 @returns whether the path may be declared

 @example
 ```ts
 isAllowedSystemPath('/etc/example.conf'); // true
 isAllowedSystemPath('/bin/sh'); // false
 ```
 */
export function isAllowedSystemPath(path: string,): boolean {
  return ALLOWED_SYSTEM_DIRECTORIES.includes(path,)
    || ALLOWED_SYSTEM_PATH_PREFIXES.some(function hasPrefix(prefix,): boolean {
      return path.startsWith(prefix,);
    },);
}

/**
 Normalizes one absolute system path and refuses traversal or unsafe characters.

 @param raw - path text declared by a scenario

 @returns the normalized absolute path, or an empty string when it is unsafe

 @example
 ```ts
 const safe = normalizeSystemPath('/etc/example.conf'); // '/etc/example.conf'
 const refused = normalizeSystemPath('/etc/../bin/sh'); // ''
 ```
 */
export function normalizeSystemPath(raw: string,): string {
  if (
    (raw.length === 0)
      || raw.includes('\0',)
      || raw.includes('\\',)
      || (!raw.startsWith('/',))
      || raw.endsWith('/',)
  ) {
    return '';
  }
  /**
   Path segments after the leading slash.
   */
  const segments = raw.slice(1,)
    .split('/',);
  for (const segment of segments) {
    if (
      (segment === '')
        || (segment === '.')
        || (segment === '..')
    ) {
      return '';
    }
    for (const character of segment) {
      if (!isSegmentCharacter(character,))
        return '';
    }
  }
  return `/${segments.join('/',)}`;
}

/**
 Validates one declared system path entry.

 @param value - unknown entry

 @param index - zero-based entry position

 @returns the checked entry

 @throws ScenarioError when the entry is malformed or outside the allowed paths
 */
function validateSystemPath({
  value,
  index,
}: {
  readonly value: unknown;
  readonly index: number;
},): ScenarioSystemPath {
  /**
   Entry description used in validation errors.
   */
  const where = `systemPaths[${String(index,)}]`;
  if (!isUnknownRecord(value,))
    throw new ScenarioError(`${where}: must be an object`,);
  /**
   Raw path declared by the entry.
   */
  const { path: rawPath, } = value;
  if ((typeof rawPath) !== 'string')
    throw new ScenarioError(`${where}: "path" must be a string`,);
  /**
   Normalized path, or empty when unsafe.
   */
  const path = normalizeSystemPath(rawPath,);
  if (path === '') {
    throw new ScenarioError(
      `${where}: "path" is not a safe absolute path: ${rawPath}`,
    );
  }
  if (!isAllowedSystemPath(path,)) {
    throw new ScenarioError(
      `${where}: "path" is outside the allowed system paths: ${path}`,
    );
  }
  /**
   Whether the entry asks for a writable folder.
   */
  const { directory, } = value;
  if ((directory !== undefined) && ((typeof directory) !== 'boolean'))
    throw new ScenarioError(`${where}: "directory" must be a boolean`,);
  if (directory === true) {
    if (value.content !== undefined) {
      throw new ScenarioError(
        `${where}: a directory entry must not declare "content"`,
      );
    }
    return {
      path,
      directory: true,
    };
  }
  if ((typeof value.content) !== 'string') {
    throw new ScenarioError(`${where}: "content" must be a string`,);
  }
  return {
    path,
    content: value.content,
  };
}

/**
 Validates a scenario's optional system path list.

 @param value - raw `systemPaths` field from a scenario object

 @returns checked entries, or {@link NO_SYSTEM_PATHS} when absent

 @throws ScenarioError when an entry is malformed, unsafe or duplicated

 @example
 ```ts
 const entries = validateSystemPaths([
   { path: '/etc/example.conf', content: 'a=1\n' },
   { path: '/run', directory: true },
 ]);
 ```
 */
export function validateSystemPaths(
  value: unknown,
): readonly ScenarioSystemPath[] | typeof NO_SYSTEM_PATHS {
  if (value === undefined)
    return NO_SYSTEM_PATHS;
  if (!Array.isArray(value,)) {
    throw new ScenarioError(
      'scenario: "systemPaths" must be an array',
    );
  }
  /**
   Checked entries in declaration order.
   */
  const checked: ScenarioSystemPath[] = [];
  /**
   Paths already declared.
   */
  const seen = new Set<string>();
  for (const [entryIndex, entry,] of value.entries()) {
    /**
     Checked entry for this position.
     */
    const file = validateSystemPath({
      value: entry,
      index: entryIndex,
    },);
    if (seen.has(file.path,)) {
      throw new ScenarioError(
        `scenario: duplicate system path "${file.path}"`,
      );
    }
    seen.add(file.path,);
    checked.push(file,);
  }
  for (const entry of checked) {
    for (const other of checked) {
      if ((other.path === entry.path) || (other.directory === true))
        continue;
      /**
       Whether this path lies inside a declared file path.
       */
      const liesUnderFile = entry.path
        .startsWith(`${other.path}/`,);
      if (liesUnderFile) {
        throw new ScenarioError(
          `scenario: system path "${entry.path}" lies under file "${other.path}"`,
        );
      }
    }
  }
  return checked;
}
