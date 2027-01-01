/**
 Workspace compiler shared by the type-checking side of the deepmerge-ts
 sidecar.

 The package sits four folders below the repository root, whose installed
 `tsrs` launcher is the compiler its package tasks use. The launcher under
 the package itself is JavaScript that Node runs; the `.bin` shim is a shell
 script.

 @module
 */

import {
  join,
  resolve,
} from 'node:path';

/**
 Repository root above this package.
 */
const REPOSITORY_ROOT: string = resolve(
  import.meta.dirname,
  '../../../..',
);

/**
 Workspace `tsrs` launcher, the same compiler a package's `lint:types` task
 runs.

 @example
 ```ts
 WORKSPACE_TSRS; // '<repo>/node_modules/tsrs/bin/tsrs'
 ```
 */
export const WORKSPACE_TSRS: string = join(
  REPOSITORY_ROOT,
  'node_modules',
  'tsrs',
  'bin',
  'tsrs',
);
