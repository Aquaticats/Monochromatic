/**
 Path of the mvm CLI entry the VM lifecycle suite runs with `node`.

 The suite creates real guests, so the path is built here where a plain unit test can ask whether it exists without
 starting one. The mvm package sits beside this one under `package/`, and each package keeps its source entry at
 `src/cli.ts`.
 */
import { join, } from 'node:path';

/**
 Absolute path of the mvm CLI entry script.

 @param packageRoot - the vmsync package root the path is resolved from

 @returns the path of `package/mvm/cli/src/cli.ts` from the vmsync package root under `package/`

 @example
 ```ts
 mvmCliEntryPath({ packageRoot: '/repo/package/vmsync/cli' }); // '/repo/package/mvm/cli/src/cli.ts'
 ```
 */
export function mvmCliEntryPath({
  packageRoot,
}: {
  readonly packageRoot: string;
}): string {
  return join(
    packageRoot,
    '..',
    '..',
    'mvm',
    'cli',
    'src',
    'cli.ts',
  );
}
