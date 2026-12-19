/**
 Task-name and reference helpers for the Pants BUILD-file generator.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-function-root-let -- scoped suppression justified in README.md */
/* oxlint-disable typescript/strict-boolean-expressions -- scoped suppression justified in README.md */

import type {
  RepositoryTasks,
} from './types.ts';

//region CLI words

/**
 Shell metacharacters that require a shell rather than an argv list.
 */
const SHELL_META = new Set([
  '|',
  '&',
  ';',
  '<',
  '>',
  '$',
  '`',
  '(',
  ')',
  '[',
  ']',
  '{',
  '}',
  '*',
  '?',
  '~',
  '\n',
  '\r',
]);

/**
 Split a command line into argv words, rejecting shell syntax outside quotes.

 @param command - command string from a mise task

 @returns argv words, or null when the command needs a shell

 @example
 ```ts
 simpleArgv("node x.ts --asset-template '{crate}-{version}'");
 ```
 */
export function simpleArgv(command: string): string[] | null {
  /**
   Words value computed for this task.
   */
  const words: string[] = [];
  /**
   Current value computed for this task.
   */
  let current = '';
  /**
   Quote value computed for this task.
   */
  let quote: string | null = null;
  /**
   Started value computed for this task.
   */
  let started = false;
  for (let index = 0; index < command.length; index += 1) {
    /**
     Char value computed for this task.
     */
    const char = command[index] ?? '';
    if (quote !== null) {
      if (char === quote) {
        quote = null;
      }
      else if ((char === '\\') && (quote === '"')
        && ((index + 1) < command.length)) {
        index += 1;
        current += command[index];
      }
      else if (((char === '$') || (char === '`')) && (quote === '"')) {
        return null;
      }
      else {
        current += char;
      }
      continue;
    }
    if ((char === '"') || (char === "'")) {
      quote = char;
      started = true;
      continue;
    }
    if ((char === '\\') && ((index + 1) < command.length)) {
      index += 1;
      current += command[index];
      started = true;
      continue;
    }
    if (SHELL_META.has(char)) {
      return null;
    }
    if (/\s/u.test(char)) {
      if ((current !== '') || started) {
        words.push(current,);
        current = '';
        started = false;
      }
      continue;
    }
    current += char;
    started = true;
  }
  if (quote !== null) {
    return null;
  }
  if ((current !== '') || started) {
    words.push(current,);
  }
  return words.length === 0 ? null : words;
}

/**
 Read a `sh -c "exec <command> $usage_args"` wrapper as the no-argument command
 Pants can run.

 @param command - command string from a mise task

 @returns argv words before `$usage_args`, or null for any other command

 @example
 ```ts
 forwardedUsageArgv('sh -c "exec cargo nextest run $usage_args"');
 ```
 */
export function forwardedUsageArgv(command: string): string[] | null {
  /**
   Prefix value computed for this task.
   */
  const prefix = 'sh -c "exec ';
  /**
   Suffix value computed for this task.
   */
  const suffix = ' $usage_args"';
  if (!(command.startsWith(prefix,) && command.endsWith(suffix,))) {
    return null;
  }
  /**
   Inner value computed for this task.
   */
  const inner = command.slice(
    prefix.length,
    command.length - suffix.length,
  );
  if (inner.includes('"',)
    || inner.includes("'",)
    || inner.includes('\\',)) {
    return null;
  }
  return simpleArgv(inner,);
}

//endregion CLI words

//region References

/**
 Rename a mise task name to a Pants target name.

 @param name - mise task name

 @returns target name with dots for colons

 @example
 ```ts
 targetName('lint:types'); // 'lint.types'
 ```
 */
export function targetName(name: string): string {
  return name.replaceAll(
    ':',
    '.',
  );
}

/**
 Turn an executable name into a safe root system_binary target name.

 @param binary - executable name

 @returns target name with only allowed characters

 @example
 ```ts
 binaryTargetName('cargo-nextest'); // 'cargo-nextest'
 ```
 */
export function binaryTargetName(binary: string): string {
  return binary.replaceAll(
    /[^A-Za-z0-9_.-]/gu,
    '_',
  );
}

/**
 Host programs whose every probe invocation exits nonzero, so Pants excludes
 every candidate as a `system_binary` target; workspace tasks still find them
 on `PATH`.
 */
const UNPROBED_HOST_PROGRAMS = new Set([
  'dbus-monitor',
  'dbus-send',
  'gdbus',
],);

/**
 Whether the generator declares a `system_binary` target for a host program.

 @param binary - executable name

 @returns false for a program Pants cannot fingerprint

 @example
 ```ts
 hasSystemBinaryTarget('dbus-send'); // false
 ```
 */
export function hasSystemBinaryTarget(binary: string,): boolean {
  return !UNPROBED_HOST_PROGRAMS.has(binary,);
}

/**
 Probe arguments for a host program, when `--version` does not work.
 */
const SYSTEM_BINARY_FINGERPRINT_ARGS: Readonly<Record<string, readonly string[]>> = {
  sh: ['-c', 'true',],
};

/**
 Arguments Pants uses to fingerprint a `system_binary` candidate.

 @param binary - executable name

 @returns probe arguments that exit zero

 @example
 ```ts
 systemBinaryFingerprintArgs('sh'); // ['-c', 'true']
 ```
 */
export function systemBinaryFingerprintArgs(binary: string,): readonly string[] {
  return SYSTEM_BINARY_FINGERPRINT_ARGS[binary] ?? ['--version',];
}

/**
 Resolve a task reference to a Pants address when it exists.

 @param reference - local task name or `//package/...:task` spec

 @param packagePath - package containing the task

 @param repo - repository task index

 @returns address, or null when the task does not exist

 @example
 ```ts
 resolveAddress({ reference: '//package/logger/core:build', packagePath: 'package/me', repo: repo, },);
 ```
 */
export function resolveAddress({
  reference,
  packagePath,
  repo,
}: {
  readonly reference: string;
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
},): string | null {
  if (reference.startsWith('//',)) {
    /**
     Rest value computed for this task.
     */
    const rest = reference.slice(2,);
    /**
     Colon value computed for this task.
     */
    const colon = rest.indexOf(':',);
    /**
     Path value computed for this task.
     */
    const path = colon === (-1) ? rest : rest.slice(
      0,
      colon,
    );
    /**
     Name value computed for this task.
     */
    const name = colon === (-1) ? '' : rest.slice(colon + 1,);
    if (!repo.namesByPackage
      .get(path,)
      ?.has(name,)) {
      return null;
    }
    return path === '' ? `//:${targetName(name,)}` : `//${path}:${targetName(name,)}`;
  }
  if (repo.namesByPackage
    .get(packagePath,)
    ?.has(reference,)) {
    return `:${targetName(reference,)}`;
  }
  return null;
}

/**
 Expand a wildcard task reference against the tasks of one config.

 @param reference - reference that may end in `*`

 @param packagePath - package containing the task

 @param repo - repository task index

 @returns matching addresses

 @example
 ```ts
 expandWildcard({ reference: 'prepare:pnpm:others:*', packagePath: '', repo: repo, },);
 ```
 */
export function expandWildcard({
  reference,
  packagePath,
  repo,
}: {
  readonly reference: string;
  readonly packagePath: string;
  readonly repo: RepositoryTasks;
},): string[] {
  if (!reference.endsWith('*',)) {
    /**
     Address value computed for this task.
     */
    const address = resolveAddress({
      reference,
      packagePath,
      repo,
    },);
    return address === null ? [] : [address,];
  }
  /**
   Prefix value computed for this task.
   */
  const prefix = reference.slice(
    0,
    -1,
  );
  /**
   Names value computed for this task.
   */
  const names = [...repo.namesByPackage
    .get(packagePath,)
    ?? []];
  return names
    .filter(function hasPrefix(name: string,) {
      return name.startsWith(prefix,);
    },)
    .map(function addressOf(name: string,) {
      return `:${targetName(name,)}`;
    },);
}

//endregion References
