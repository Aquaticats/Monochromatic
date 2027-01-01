/**
 Programs an integration test needs from the computer it runs on.

 An integration test says what it needs and ends with one clear line where a
 program is missing, instead of failing inside a spawn with a stack trace.

 @module
 */

import { constants, } from 'node:fs';
import {
  access,
  stat,
} from 'node:fs/promises';
import {
  delimiter,
  join,
  resolve,
} from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Module logger for the required-program checks.
 */
const l = tagged({ tag: 'fixture.required-programs', },);

/**
 Reports whether one path is an executable regular file.

 @param path - Candidate executable path.

 @returns Whether it exists, is regular, and can be executed.

 @example
 ```ts
 await isExecutableFile({ path: '/usr/bin/true' });
 ```
 */
async function isExecutableFile({ path, }: { readonly path: string; },): Promise<boolean> {
  try {
    /**
     Metadata of the candidate file.
     */
    const metadata = await stat(path,);
    if (!metadata.isFile())
      return false;
    await access(
      path,
      constants.X_OK,
    );
    return true;
  }
  catch (error) {
    l.debug(`candidate ${path} is not an executable regular file: ${String(error,)}`,);
    return false;
  }
}

/**
 Finds which of the named programs are absent from the search path.

 The search path is the process's `PATH`, with empty and relative entries
 resolved as a shell resolves them.

 @param names - Program names to look for.

 @returns Names absent from the search path, in the order asked.

 @example
 ```ts
 await missingPrograms({ names: ['bash', 'sh'] });
 ```
 */
export async function missingPrograms({ names, }: { readonly names: readonly string[]; },): Promise<readonly string[]> {
  /**
   Search path of the process.
   */
  const searchPath = process.env
    .PATH
    ?? '';
  /**
   Directories of the process's search path.
   */
  const directories = searchPath
    .split(delimiter,)
    .map(function directoryOf(entry,): string {
      return entry === '' ? process.cwd() : resolve(entry,);
    },);
  /**
   Whether each named program was found in one of those directories.
   */
  const checks = await Promise.all(
    names.map(async function present(name,): Promise<{
      readonly name: string;
      readonly found: boolean;
    }> {
      /**
       Whether this program is executable in at least one directory.
       */
      const executable = await Promise.all(
        directories.map(function check(directory,): Promise<boolean> {
          /**
           Candidate path in this directory.
           */
          const candidate = join(
            directory,
            name,
          );
          return isExecutableFile({ path: candidate, },);
        },),
      );
      return {
        name,
        found: executable.some(Boolean,),
      };
    },),
  );
  /**
   Names whose program was found in no directory.
   */
  const absent = checks
    .filter(function missing(check,): boolean {
      return !check.found;
    },)
    .map(function nameOf(check,): string {
      return check.name;
    },);
  return absent;
}

/**
 Names the programs an integration test needs and misses in one clear line,
 and marks the run as failed so the caller does not run the cases.

 @param what - Name of the integration test.

 @param needed - Programs it needs.

 @param missing - Programs absent from the search path.

 @example
 ```ts
 endWithMissingPrograms({ what: 'shell quoting', needed: ['bash'], missing: ['bash'] });
 ```
 */
export function endWithMissingPrograms(
  {
    what,
    needed,
    missing,
  }: {
    readonly what: string;
    readonly needed: readonly string[];
    readonly missing: readonly string[];
  },
): void {
  process.stderr
    .write(`wg-quicker ${what} integration needs ${needed.join(', ',)} on PATH; missing: ${missing.join(', ',)}\n`,);
  process.exitCode = 1;
}
