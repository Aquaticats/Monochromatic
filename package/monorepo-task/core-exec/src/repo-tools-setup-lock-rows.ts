/**
 Reading one field of a tool's row in `toolchain.lock.json`, for the routes of `.github/actions/repo-tools-setup` that
 install a tool rather than unpack a release archive of it.

 The two routes that read a row this way are the cargo-install route (`repo-tools-setup-cargo-installs.ts`, whose rows are
 `cargo:<crate>`) and the npm route (`repo-tools-setup-npm-installs.ts`, whose rows are `npm:<package>`). Both need the
 version the lock records and the program the row names, and both must fail the step before downloading anything when the
 lock records neither.

 Imports only `node:` modules and sibling files that do, because the action runs on a runner with no dependencies
 installed.

 @module
 */

import {
  jsonAt,
  rawJsonTextOrEmpty,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

//region Reading one row

/**
 Reads one field of a tool's row in `toolchain.lock.json`.

 @param row - Lock row id, as the lock spells it

 @param lock - Parsed `toolchain.lock.json`

 @param keys - Field names to follow inside the row

 @returns The text the field holds, empty when the row or the field is missing

 @example
 ```ts
 const version = rowText({ row: 'cargo:cargo-nextest', lock, keys: ['version',], },);
 ```
 */
export function rowText(
  {
    row,
    lock,
    keys,
  }: {
    readonly row: string;
    readonly lock: unknown;
    readonly keys: readonly string[];
  },
): string {
  return rawJsonTextOrEmpty(jsonAt({
    value: lock,
    keys: [
      'tools',
      row,
      ...keys,
    ],
  },),);
}

/**
 Reads the version the lock records for a tool, and ends the step when it records none.

 @param lock - Parsed `toolchain.lock.json`

 @param row - Lock row id of the tool

 @returns The locked version

 @throws {@link StepExitError} With status 1 and a message naming the row when the lock has no version for it

 @example
 ```ts
 const version = lockedVersion({ lock, row: 'cargo:cargo-nextest', },);
 ```
 */
export function lockedVersion(
  {
    lock,
    row,
  }: {
    readonly lock: unknown;
    readonly row: string;
  },
): string {
  /**
   The version of the tool's row.
   */
  const version = rowText({
    row,
    lock,
    keys: ['version',],
  },);
  if (version === '') {
    sayOnStandardError(
      `::error::repo-tools-setup: toolchain.lock.json has no ${row} version; run 'mpm-shadow update'`,
    );
    throw new StepExitError(1,);
  }
  return version;
}

/**
 Reads the program an installed tool leaves on `PATH`: the first of the row's `bins`, and ends the step when the lock
 records none.

 @param lock - Parsed `toolchain.lock.json`

 @param row - Lock row id of the tool

 @returns The program's name, which is also its name on `PATH`

 @throws {@link StepExitError} With status 1 and a message naming the row when the lock has no program for it

 @example
 ```ts
 const program = lockedProgram({ lock, row: 'cargo:cargo-nextest', },); // 'cargo-nextest'
 ```
 */
export function lockedProgram(
  {
    lock,
    row,
  }: {
    readonly lock: unknown;
    readonly row: string;
  },
): string {
  /**
   The programs of the tool's row; the lock records them as a list.
   */
  const bins = jsonAt({
    value: lock,
    keys: [
      'tools',
      row,
      'bins',
    ],
  },);
  /**
   The first program of that list, which is the one an install leaves on `PATH`.
   */
  const program = Array.isArray(bins,) && ((typeof bins[0]) === 'string') ? bins[0] : '';
  if (program === '') {
    sayOnStandardError(
      `::error::repo-tools-setup: toolchain.lock.json has no ${row} bins; run 'mpm-shadow update'`,
    );
    throw new StepExitError(1,);
  }
  return program;
}

//endregion Reading one row
