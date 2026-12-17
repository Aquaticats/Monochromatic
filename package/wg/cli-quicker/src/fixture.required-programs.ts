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
    const metadata = await stat(path,);
    await access(path, constants.X_OK,);
    return metadata.isFile();
  }
  catch {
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
   Directories of the process's search path.
   */
  const directories = (process.env.PATH ?? '').split(delimiter,)
    .map(function directoryOf(entry,): string {
      return entry === '' ? process.cwd() : resolve(entry,);
    },);
  const checks = await Promise.all(names.map(async function present(name,): Promise<{ readonly name: string; readonly found: boolean; }> {
    const executable = await Promise.all(directories.map(function check(directory,): Promise<boolean> {
      return isExecutableFile({ path: join(directory, name,), },);
    },),);
    return { name, found: executable.some(Boolean,), };
  },),);
  return checks.filter(function absent(check,): boolean {
    return !check.found;
  },)
    .map(function nameOf(check,): string {
      return check.name;
    },);
}

/**
 Ends an integration test with one clear line naming the programs it needs and misses.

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
): never {
  process.stderr.write(
    `wg-quicker ${what} integration needs ${needed.join(', ',)} on PATH; missing: ${missing.join(', ',)}\n`,
  );
  process.exit(1,);
}
