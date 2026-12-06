/**
 Whether the lint check's range holds a Rust source file: the question the quick job guards its Rust toolchain step by.

 The linter's closure rule `rust/avoidable-closure` runs `cargo dylint` once per Cargo package it is handed a `.rs` file
 of, and that needs the compiler `toolchain.lock.json` names in `RUSTUP_TOOLCHAIN` plus the `rust-src` component
 (`package/linter/monochromatic-lint/README.md`, "Closure check"). A range of Markdown and workflow files alone never
 loads the rule, so a push holding no Rust file must pay nothing for a toolchain it never uses
 (owner, 2026-12-06T18:22Z, "Quick job, when needed":
 `doc/planning/where-ci-wastes-runs-cache-and-checkout-time-measured-2026-12-06.md`,
 "Owner decisions, 2026-12-06T18:22Z").

 The Rust pathspecs are read out of the lint check's own list rather than typed here beside it, so a pathspec added to
 {@link STATIC_PATHSPECS} is answered without a second edit. Git matches a pathspec holding a wildcard against the whole
 path, with `*` crossing folder separators, so what such a pathspec names is the text after its last wildcard matched
 against the end of a path.

 The answer may be true for a path a narrower Rust pathspec would not name, and that direction is the safe one: the
 guard then installs a toolchain the range did not need, where the other direction would leave a Rust file checked
 without one. Today's only Rust pathspec is `*.rs`, which names exactly the paths the answer counts.

 @module
 */

import { STATIC_PATHSPECS, } from './ci-push-checks-lint-files.ts';
import {
  type ChangedPaths,
  type CheckDecision,
  WHOLE_TREE_START,
} from './ci-push-checks-types.ts';

//region The check whose range decides the toolchain

/**
 The id of the check whose range decides whether the job needs the Rust toolchain.

 The lint of the changed static files is the one check whose step runs the linter's closure rule `rust/avoidable-closure`,
 which compiles Rust packages with `cargo dylint`. The plan publishes whether that check's range holds a Rust file, which
 is what the quick job's toolchain step is guarded by (owner, 2026-12-06T18:22Z: "Quick job, when needed"). A case in
 `ci-push-checks.unit.test.ts` reads the id back out of the catalogue, so renaming the check fails that case.
 */
export const LINT_CHECK_ID = 'lint';

/**
 The name of the plan's line that says whether the lint check's range holds a Rust source file.

 It follows the line names a check's own answer is published under, and it derives from that check's id, so a renamed
 check renames the line with it. The workflow's toolchain step is guarded by this name.
 */
export const LINT_READS_RUST_LINE: string = `check-${LINT_CHECK_ID}-reads-rust`;

//endregion The check whose range decides the toolchain

//region The pathspecs that name Rust source

/**
 The file-name suffix a Rust source file carries, which is how a Rust pathspec of the lint check's list is told from the
 ones naming Markdown and the workflows.
 */
export const RUST_SOURCE_SUFFIX = '.rs';

/**
 The character every wildcard of the lint check's pathspecs is written with, which Git matches against any run of
 characters including folder separators.
 */
const WILDCARD = '*';

/**
 The lint check's pathspecs that name Rust source files.

 @example
 ```ts
 RUST_PATHSPECS; // ['*.rs']
 ```
 */
export const RUST_PATHSPECS: readonly string[] = STATIC_PATHSPECS.filter(function isRustPathspec(pathspec: string,): boolean {
  return pathspec.endsWith(RUST_SOURCE_SUFFIX,);
},);

/**
 What each Rust pathspec names, as the text after its last wildcard, which Git matches against the end of a path at any
 depth.

 @example
 ```ts
 RUST_PATH_SUFFIXES; // ['.rs']
 ```
 */
export const RUST_PATH_SUFFIXES: readonly string[] = RUST_PATHSPECS.map(function suffixOf(pathspec: string,): string {
  return pathspec.slice(pathspec.lastIndexOf(WILDCARD,) + 1,);
},);

/**
 Whether one repository path is a Rust source file, as a Rust pathspec of the lint check's list reads it.

 @param path - one repository-relative path

 @returns whether the path ends the way a Rust pathspec of the list names

 @example
 ```ts
 pathIsRust({ path: 'package/mpm-shadow/cli/src/error.rs' }); // true
 ```
 */
export function pathIsRust({ path, }: { readonly path: string; },): boolean {
  return RUST_PATH_SUFFIXES.some(function names(pathSuffix: string,): boolean {
    return path.endsWith(pathSuffix,);
  },);
}

/**
 Whether any path of one range is a Rust source file.

 @param paths - the paths a range changed

 @returns whether the range holds a Rust source file

 @example
 ```ts
 async function holds(paths: Iterable<string>): boolean
 ```
 */
export function pathsHoldRust({ paths, }: { readonly paths: Iterable<string>; },): boolean {
  for (const path of paths) {
    if (pathIsRust({ path, },)) return true;
  }
  return false;
}

//endregion The pathspecs that name Rust source

//region The answer the workflow reads

/**
 Whether the lint check's range holds a Rust source file, which is what the quick job's toolchain step is guarded by.

 Three answers are given without reading a path, because the range itself says them:

 - the check does not run at this head, so no file of its range is linted;
 - the check's range is the whole tree, which holds every Rust file the checkout tracks;
 - the range the check read is unknown, which the caller only passes when it kept no range: the answer is then true, so
   a toolchain the range might need is installed rather than a Rust file left without one.

 @param decision - the lint check's own answer for this head

 @param changed - the range the check read, when the plan kept it

 @returns whether the range holds a Rust source file

 @example
 ```ts
 const needsRust = lintRangeHoldsRust({ decision, changed });
 ```
 */
export function lintRangeHoldsRust({
  decision,
  changed,
}: {
  readonly decision: CheckDecision;
  readonly changed?: ChangedPaths;
},): boolean {
  if (!decision.run) return false;
  if (decision.start === WHOLE_TREE_START) return true;
  if (changed === undefined) return true;
  return pathsHoldRust({ paths: changed.paths, },);
}

//endregion The answer the workflow reads
