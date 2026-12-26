/* oxlint-disable tsdoc/require-example, tsdoc/check-param-names, no-restricted-syntax/no-function-root-let, no-restricted-syntax/prefer-error-is-error, eslint/init-declarations, eslint/no-shadow, eslint/preserve-caught-error, stylistic/chain-per-line -- the hosts file reader is a small pure module exercised by hosts.unit.test.ts */
/**
 The file naming the computers `mvm` reaches over SSH as hosts, and which of the
 host backends each may be used for.

 The file is `~/.config/mvm/hosts.jsonc`, or the path `MVM_HOSTS_FILE` names.
 Its keys are the account's own SSH aliases, and no address stands in it or in
 `mvm`.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  join,
  resolve,
} from 'node:path';

//region Constants

/**
 Environment variable naming a hosts file other than the account's own, for
 tests and throwaway homes.
 */
export const HOSTS_FILE_ENV = 'MVM_HOSTS_FILE';

/**
 The three backends that make machines on a host computer.
 */
export const HOST_BACKEND_KINDS = [
  'hyper-v',
  'utm',
  'windows-sandbox',
] as const;

/**
 Name of one backend that uses a host.
 */
export type HostBackendKind = (typeof HOST_BACKEND_KINDS)[number];

/**
 Operating system a host runs, which decides the language its commands use.
 */
export type HostOs = 'macos' | 'windows';

/**
 One host entry read from the hosts file.
 */
export type HostEntry = {
  readonly alias: string;
  readonly backends: readonly HostBackendKind[];
};

/**
 The file's example content, shown in the refusal when it is missing.
 */
const HOSTS_FILE_EXAMPLE = `{
  "hosts": {
    "<ssh-alias>": { "backends": ["hyper-v", "windows-sandbox"] }
  }
}`;

//endregion Constants

//region Parsing the file

/**
 Says whether a value names one of the host backends.

 @param value - candidate word

 @returns whether it is a host backend kind

 @example
 ```ts
 isHostBackendKind('utm'); // true
 ```
 */
export function isHostBackendKind(value: string,): value is HostBackendKind {
  return HOST_BACKEND_KINDS.some(function same(kind,) {
    return kind === value;
  },);
}

/**
 Removes JSON comments from JSONC text, keeping strings intact.

 @param text - file content

 @returns JSON text for `JSON.parse`
 */
function withoutComments(text: string,): string {
  /**
   Output characters collected so far.
   */
  let out = '';
  /**
   Whether the scanner is inside a string literal.
   */
  let inString = false;
  /**
   Whether the previous output character was a backslash inside a string.
   */
  let escaped = false;
  for (let index = 0; index < text.length; index += 1) {
    /**
     Current character.
     */
    const character = text.charAt(index,);
    /**
     Following character, empty at the end.
     */
    const next = text.charAt(index + 1,);
    if (inString) {
      out += character;
      if (escaped) {
        escaped = false;
      }
      else if (character === '\\') {
        escaped = true;
      }
      else if (character === '"') {
        inString = false;
      }
      continue;
    }
    if (character === '"') {
      inString = true;
      out += character;
      continue;
    }
    if ((character === '/') && (next === '/')) {
      while ((index < text.length) && (text.charAt(index,) !== '\n'))
        index += 1;
      out += '\n';
      index -= 1;
      continue;
    }
    if ((character === '/') && (next === '*')) {
      index += 2;
      while ((index < text.length)
        && (!((text.charAt(index,) === '*') && (text.charAt(index + 1,) === '/')))) {
        if (text.charAt(index,) === '\n')
          out += '\n';
        index += 1;
      }
      index += 1;
      continue;
    }
    out += character;
  }
  return out;
}

/**
 Names a host's alias valid for the file: no whitespace, no wildcard and no
 leading dash that `ssh` would read as an option.

 @param alias - alias to validate

 @returns whether the alias is usable

 @example
 ```ts
 isValidHostAlias('mac-alias'); // true
 ```
 */
export function isValidHostAlias(alias: string,): boolean {
  if ((alias === '') || alias.startsWith('-',))
    return false;
  for (const character of alias) {
    /**
     Whether this character may appear in an alias.
     */
    const allowed = ((character >= 'a') && (character <= 'z'))
      || ((character >= 'A') && (character <= 'Z'))
      || ((character >= '0') && (character <= '9'))
      || (character === '.')
      || (character === '_')
      || (character === '-');
    if (!allowed)
      return false;
  }
  return true;
}

/**
 Reads one host entry from a parsed value.

 @param alias - key the file used

 @param value - parsed entry value

 @returns the host entry

 @throws Error when the entry is damaged
 */
function hostEntryOf({
  alias,
  value,
}: {
  readonly alias: string;
  readonly value: unknown;
},): HostEntry {
  if (((typeof value) !== 'object') || (value === null)) {
    throw new Error(`host ${alias} in the hosts file must be an object with a backends list`,);
  }
  if ((!('backends' in value)) || (!Array.isArray(value.backends,))) {
    throw new Error(`host ${alias} in the hosts file names no backends list`,);
  }
  /**
   Backends this host may be used for.
   */
  const backends: HostBackendKind[] = [];
  for (const entry of value.backends) {
    if (((typeof entry) !== 'string') || (!isHostBackendKind(entry,))) {
      throw new Error(`host ${alias} in the hosts file names an unknown backend ${String(entry,)}; the host backends are ${HOST_BACKEND_KINDS.join(', ',)}`,);
    }
    if (!backends.includes(entry,))
      backends.push(entry,);
  }
  if (backends.length === 0) {
    throw new Error(`host ${alias} in the hosts file names no backend it may be used for`,);
  }
  return {
    alias,
    backends,
  };
}

/**
 The host alias a command asks for, refusing --host on a backend that is not
 reached through a host.

 @param args - backend kind and host alias the command line named

 @returns the alias, empty when none was named

 @throws Error when --host names a backend that is not a host backend
 */
export function hostAliasForKind({
  hostValue,
  kind,
}: {
  readonly hostValue: string;
  readonly kind: string;
},): string {
  if ((hostValue !== '') && (!isHostBackendKind(kind,))) {
    throw new Error(`--host names a host computer only for the host backends (hyper-v, utm, windows-sandbox); the ${kind} backend does not use one`,);
  }
  return hostValue;
}

/**
 Parses the hosts file's text.

 @param text - file content

 @returns hosts by alias, sorted

 @throws Error when the text is not a valid hosts file
 */
export function parseHostsFile(text: string,): readonly HostEntry[] {
  /**
   Parsed JSON value.
   */
  let parsed: unknown;
  try {
    parsed = JSON.parse(withoutComments(text,),);
  }
  catch (error: unknown) {
    throw new Error(
      `the hosts file is damaged: ${error instanceof Error ? error.message : String(error,)}`,
      { cause: error },
    );
  }
  if (((typeof parsed) !== 'object') || (parsed === null)) {
    throw new Error('the hosts file must be an object with a hosts field',);
  }
  if ((!('hosts' in parsed)) || ((typeof parsed.hosts) !== 'object')
    || (parsed.hosts === null)
    || Array.isArray(parsed.hosts,)) {
    throw new Error('the hosts file must hold a hosts object mapping each SSH alias to its backends',);
  }
  /**
   Entries read so far.
   */
  const entries: HostEntry[] = [];
  for (const [alias, value,] of Object.entries(parsed.hosts,)) {
    if (!isValidHostAlias(alias,)) {
      throw new Error(`the hosts file names "${alias}", which is not an SSH alias: use letters, digits, dots, underscores and hyphens, without a leading hyphen`,);
    }
    entries.push(hostEntryOf({
      alias,
      value,
    },),);
  }
  return entries.toSorted(function byAlias(
    left,
    right,
  ) {
    return left.alias
      .localeCompare(right.alias,);
  },);
}

//endregion Parsing the file

//region Reading and selecting

/**
 Where the account's hosts file stands, or the path an override names.

 @returns absolute path of the hosts file

 @example
 ```ts
 hostsFilePath(); // '/home/me/.config/mvm/hosts.jsonc'
 ```
 */
export function hostsFilePath(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[HOSTS_FILE_ENV] ?? '').trim();
  if (override !== '')
    return resolve(override,);
  return join(
    homedir(),
    '.config',
    'mvm',
    'hosts.jsonc',
  );
}

/**
 Reads the hosts file.

 @returns hosts by alias

 @throws Error when the file is missing, with an example of how to write it, or damaged

 @example
 ```ts
 const hosts = await readHostsFile();
 ```
 */
export async function readHostsFile(): Promise<readonly HostEntry[]> {
  /**
   Path of the file.
   */
  const path = hostsFilePath();
  /**
   Text of the file.
   */
  let text: string;
  try {
    text = await readFile(
      path,
      'utf8',
    );
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT')) {
      throw new Error(
        `no hosts file at ${path}: write it naming your SSH aliases and the backends each may be used for, for example:\n${HOSTS_FILE_EXAMPLE}`,
        { cause: error },
      );
    }
    throw new Error(`the hosts file at ${path} could not be read`,);
  }
  try {
    return parseHostsFile(text,);
  }
  catch (error: unknown) {
    throw new Error(
      `${path}: ${error instanceof Error ? error.message : String(error,)}`,
      { cause: error },
    );
  }
}

/**
 Picks the hosts one call asks: the alias it named, or the one host offering the
 backend when the file has only one.

 @param args - backend asked and optional host alias

 @returns the hosts to ask

 @throws Error when no hosts file stands, when the named host is unknown or does not offer the backend, or when several hosts offer it and none was named
 */
export async function hostsForBackend({
  backend,
  host,
}: {
  readonly backend: HostBackendKind;
  readonly host?: string;
},): Promise<readonly HostEntry[]> {
  /**
   Every host the file names.
   */
  const hosts = await readHostsFile();
  if (host !== undefined) {
    /**
     Host entry with that alias, when the file names it.
     */
    const entry = hosts.find(function same(entry,) {
      return entry.alias === host;
    },);
    if (entry === undefined) {
      throw new Error(`the hosts file names no host "${host}"; it names: ${hosts.map(function alias(entry,) {
        return entry.alias;
      },)
        .join(', ',)
        || 'no host'}`,);
    }
    if (!entry.backends
      .includes(backend,)) {
      throw new Error(`host ${host} does not offer the ${backend} backend; it offers: ${entry.backends
        .join(', ',)}`,);
    }
    return [entry,];
  }
  /**
   Every host offering the backend.
   */
  const offering = hosts.filter(function offers(entry,) {
    return entry.backends
      .includes(backend,);
  },);
  if (offering.length === 0) {
    throw new Error(`no host in the hosts file offers the ${backend} backend`,);
  }
  if (offering.length > 1) {
    throw new Error(`several hosts offer the ${backend} backend; name one with --host: ${offering.map(function alias(entry,) {
      return entry.alias;
    },)
      .join(', ',)}`,);
  }
  return offering;
}

/**
 Operating system of a host, from the backend being used: `utm` runs on the Mac, and the two Windows backends on the Windows computer.

 @param backend - host backend being used

 @returns the host's operating system
 */
export function hostOsFor(backend: HostBackendKind,): HostOs {
  return (backend === 'utm') ? 'macos' : 'windows';
}

//endregion Reading and selecting
