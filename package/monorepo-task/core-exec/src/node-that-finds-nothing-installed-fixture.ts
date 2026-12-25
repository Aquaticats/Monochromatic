/**
 For tests of programs a job runs without installing the workspace's packages: Node told to resolve paths and its own
 modules alone. A type import is gone before anything is resolved, so it stays allowed.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

/**
 The module Node loads before the program, which refuses every specifier an install would have to provide.
 */
const RESOLVES_NOTHING_INSTALLED = `
import { isBuiltin, registerHooks } from 'node:module';
registerHooks({
  resolve(specifier, context, nextResolve) {
    const isPath = specifier.startsWith('.') || specifier.startsWith('/') || specifier.startsWith('file:');
    if (!isPath && !isBuiltin(specifier)) throw new Error('nothing is installed: ' + specifier + ' from ' + context.parentURL);
    return nextResolve(specifier, context);
  },
});
`;

/**
 Writes that module and answers the `NODE_OPTIONS` that load it into a Node process, and into every Node process that one
 starts.

 @param folder - where the module is written, a disposable one

 @returns the value of `NODE_OPTIONS`

 @example
 ```ts
 const env = { NODE_OPTIONS: await nodeOptionsThatFindNothingInstalled(fixture.runnerTemp) };
 ```
 */
export async function nodeOptionsThatFindNothingInstalled(folder: string,): Promise<string> {
  /**
   The module as a file.
   */
  const hooks = join(
    folder,
    'resolves-nothing-installed.mjs',
  );
  await writeFile(
    hooks,
    RESOLVES_NOTHING_INSTALLED,
  );
  return `--import=${hooks}`;
}
