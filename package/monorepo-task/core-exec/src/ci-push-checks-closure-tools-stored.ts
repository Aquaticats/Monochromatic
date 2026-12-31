/**
 What the closure rule check stores between jobs: the two tools every job would otherwise build from source before it
 checks a package, which took 75 seconds in a typical job.

 The tools are the Dylint driver, which `cargo dylint` keeps for each Rust toolchain in the home folder, and the rule's
 own library with what it is compiled from, which stands below the target folder the check builds into.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { toolLockRowsDigestOf, } from './ci-push-checks-tool-lock-rows-digest.ts';

/**
 The rows of `chromapm.lock.json` that decide what the two tools are: the Rust toolchain that compiles them, the
 `cargo-dylint` whose version the driver must have, and the linker wrapper that names the library after its toolchain.
 */
export const CLOSURE_TOOLS_LOCK_ROWS: readonly string[] = [
  'rust',
  'cargo:cargo-dylint',
  'cargo:dylint-link',
];

/**
 The digest of those rows, which the key of the stored tools holds beside `hashFiles` of the rule's own source.

 @param lockText - the text of `chromapm.lock.json`

 @returns the lowercase hexadecimal digest

 @throws {@link Error} When the text is no tool lock

 @example
 ```ts
 closureToolsRowsDigestOf({ lockText }).length; // 64
 ```
 */
export function closureToolsRowsDigestOf({ lockText, }: { readonly lockText: string; },): string {
  return toolLockRowsDigestOf({
    lockText,
    names: CLOSURE_TOOLS_LOCK_ROWS,
    keyOwner: 'closure rule tools',
  },);
}
