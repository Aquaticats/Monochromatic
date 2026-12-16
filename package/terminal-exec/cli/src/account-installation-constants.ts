/**
 Constants and failure type shared by the account launcher installation.

 @module
 */

import { join, } from 'node:path';

//region Paths and modes

/**
 Folder under the home directory that holds the account links and the bundle.
 */
export const ACCOUNT_BIN_RELATIVE_DIRECTORY: string = join(
  '.local',
  'bin',
);

/**
 Private bundle folder that holds the installed modules and other diagnostics.
 */
export const BUNDLE_DIRECTORY_NAME: string = '.terminal-launches';

/**
 Entry point the account links point at.
 */
export const ENTRY_POINT_NAME: string = 'index.mjs';

/**
 Library entry built beside the entry point, replaced before the entry point.
 */
export const LIBRARY_ENTRY_NAME: string = 'launch.mjs';

/**
 Names the account exposes, both linked to the bundle's entry point.
 */
export const ACCOUNT_LINK_NAMES: readonly string[] = [
  'terminal-exec',
  'xdg-terminal-exec',
] as const;

/**
 Relative target of each account link.
 */
export const ACCOUNT_LINK_TARGET: string = `${BUNDLE_DIRECTORY_NAME}/${ENTRY_POINT_NAME}`;

/**
 Suffix of the modules a build of this package writes.
 */
export const BUILT_FILE_SUFFIX: string = '.mjs';

/**
 Hidden manifest recording the digests this installation wrote.
 */
export const MANIFEST_FILE_NAME: string = '.terminal-exec-build.json';

/**
 Mode of the private bundle directory.
 */
export const PRIVATE_DIRECTORY_MODE: number = 0o700;

/**
 Mode of the installed entry point, which callers execute.
 */
export const EXECUTABLE_FILE_MODE: number = 0o700;

/**
 Mode of every other installed module and of the manifest.
 */
export const MODULE_FILE_MODE: number = 0o600;

/**
 Error code naming an entry that does not exist.
 */
export const MISSING_FILE_CODE: string = 'ENOENT';

//endregion Paths and modes

//region Sentinels for absence

/**
 Returned by an entry lookup when nothing is at the path.
 */
export const ENTRY_ABSENT: unique symbol = Symbol('account installation entry absent',);

/**
 Returned by a file read when nothing is at the path.
 */
export const FILE_ABSENT: unique symbol = Symbol('account installation file absent',);

/**
 Returned by a manifest read when no manifest has been written yet.
 */
export const NO_MANIFEST: unique symbol = Symbol('account installation has no manifest',);

//endregion Sentinels for absence

//region Recorded pre-manifest build

/**
 Digests of the files the 2026-12-13 build produced, from package source at
 commit `2d9561a7901`.

 They let the task replace the account copy made before an installed manifest
 existed. The digests are the `sha256sum` output of `dist/final/node/*.mjs`
 built from that commit and match the installed files recorded in
 `doc/troubleshooting/glib-terminal-true-ignores-kde-default.md`. A file whose
 digest matches neither the manifest, the new build, nor this record was not
 written by a build of this package and is never replaced.
 */
export const PRE_MANIFEST_BUILD_SHA256: ReadonlyMap<string, string> = new Map([
  [
    'index.mjs',
    '91f013fe3ed5af19a5eefe2c253a86c150cc42e00cf11fa5addaf4fdb2330a4a',
  ],
  [
    'launch.mjs',
    '542472207bdf208ccf3c1cc867f81722da9b6379463c552a5d67e894a88da308',
  ],
  [
    'resolve-CsOW2cMX.mjs',
    'e87ebba75ba7449b7a3250af35c209abedf23855d023b67c14851febdfec6f26',
  ],
],);

//endregion Recorded pre-manifest build

//region Failure class

/**
 Failure the task reports instead of replacing a path it must not touch.
 */
export class InstallLauncherError extends Error {
  /**
   Builds one failure with its message and optional cause.

   @param message - text naming the path and why nothing changed

   @param options - error options such as the caught cause

   @example
   ```ts
   new InstallLauncherError('refused');
   ```
   */
  constructor(
    message: string,
    options?: ErrorOptions,
  ) {
    super(
      message,
      options,
    );
    this.name = 'InstallLauncherError';
  }
}

//endregion Failure class
