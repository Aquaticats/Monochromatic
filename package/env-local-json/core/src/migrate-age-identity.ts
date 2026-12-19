/**
 Copies the legacy mise age identity to the monochromatic-dev configuration
 directory, preserving its mode and leaving the old file in place for rollback.

 The migration never overwrites a file already at the new path and never puts
 key material in an outcome, an error, or a log.

 @module
 */

import {
  constants,
  type Stats,
} from 'node:fs';
import {
  chmod,
  copyFile,
  lstat,
  mkdir,
  rm,
  stat,
} from 'node:fs/promises';
import { dirname, } from 'node:path';

import {
  EnvLocalJsonAgeIdentityMigrationError,
} from './errors.ts';
import { defaultAgeIdentityLocations, } from './identity.ts';
import type { EnvLocalJsonEnvironment, } from './types.ts';

//region Constants

/**
 Error codes that say a path is absent rather than unreachable.
 */
const ABSENT_ERROR_CODES: ReadonlySet<string> = new Set([
  'ENOENT',
  'ENOTDIR',
]);

/**
 Permission bits preserved when the legacy identity mode is copied.
 */
const FILE_MODE_MASK = 0o777;

//endregion Constants

//region Types

/**
 Options for {@link migrateAgeIdentity}.
 */
export type MigrateAgeIdentityOptions = {
  /**
   Environment holding the optional XDG configuration override.
   */
  readonly env: EnvLocalJsonEnvironment;

  /**
   Home directory holding the legacy and new configuration directories.
   */
  readonly home: string;
};

/**
 Outcome of one age identity migration attempt.
 */
export type AgeIdentityMigrationOutcome =
  | {
    readonly status: 'copied';

    /**
     Legacy identity path left in place for rollback.
     */
    readonly from: string;

    /**
     New identity path that received the copy.
     */
    readonly to: string
  }
    | {
      readonly status: 'destination-exists';

      /**
       Legacy identity path left unchanged.
       */
      readonly from: string;

      /**
       New identity path already present.
       */
      readonly to: string
    }
    | {
      readonly status: 'legacy-absent';

      /**
       Legacy identity path that was not found.
       */
      readonly from: string;

      /**
       New identity path that was not created.
       */
      readonly to: string
    };

/**
 What inspecting the legacy identity found: either missing, or its metadata.
 */
type LegacyIdentityState =
  | { readonly absent: true }
    | { readonly metadata: Stats };

//endregion Types

//region Helpers

/**
 Extracts a Node error code without printing a value.

 @param error - caught value

 @returns error code, or empty text when none is present

 @example
 ```ts
 errorCodeOf(error); // 'ENOENT'
 ```
 */
function errorCodeOf(error: unknown,): string {
  if ((!Error.isError(error)) || (!('code' in error)))
    return '';
  return ((typeof error.code) === 'string') ? error.code : '';
}

/**
 Whether a file already stands at the destination, without following a link.

 @param from - legacy identity path named by a failure

 @param to - destination path to inspect

 @returns `true` when the destination exists in any form

 @throws EnvLocalJsonAgeIdentityMigrationError when the destination cannot be inspected
 */
async function destinationIsPresent({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): Promise<boolean> {
  try {
    await lstat(to,);
    return true;
  }
  catch (error) {
    if (ABSENT_ERROR_CODES.has(errorCodeOf(error,),))
      return false;
    throw new EnvLocalJsonAgeIdentityMigrationError({
      from,
      to,
      reason: 'destination-unusable',
      cause: error,
    },);
  }
}

/**
 Inspects the legacy identity path, telling absence from an unreadable path.

 @param from - legacy identity path to inspect

 @param to - destination identity path named by a failure

 @returns whether the legacy path is absent or its metadata

 @throws EnvLocalJsonAgeIdentityMigrationError when the legacy path cannot be read
 */
async function legacyIdentityState({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): Promise<LegacyIdentityState> {
  try {
    return { metadata: await stat(from,), };
  }
  catch (error) {
    if (ABSENT_ERROR_CODES.has(errorCodeOf(error,),))
      return { absent: true, };
    throw new EnvLocalJsonAgeIdentityMigrationError({
      from,
      to,
      reason: 'legacy-unreadable',
      cause: error,
    },);
  }
}

/**
 Copies the legacy identity to a new path with the legacy mode, refusing to
 overwrite an existing destination.

 @param from - legacy identity path

 @param to - destination identity path

 @param mode - permission bits to preserve

 @returns whether the copy happened or the destination raced into existence

 @throws EnvLocalJsonAgeIdentityMigrationError when the copy or mode change fails
 */
async function copyIdentityFile({
  from,
  to,
  mode,
}: {
  readonly from: string;
  readonly to: string;
  readonly mode: number;
},): Promise<'copied' | 'destination-exists'> {
  try {
    await copyFile(
      from,
      to,
      constants.COPYFILE_EXCL,
    );
  }
  catch (error) {
    if (errorCodeOf(error,) === 'EEXIST')
      return 'destination-exists';
    throw new EnvLocalJsonAgeIdentityMigrationError({
      from,
      to,
      reason: 'copy-failed',
      cause: error,
    },);
  }
  try {
    await chmod(
      to,
      mode,
    );
  }
  catch (error) {
    await rm(
      to,
      { force: true, },
    );
    throw new EnvLocalJsonAgeIdentityMigrationError({
      from,
      to,
      reason: 'copy-failed',
      cause: error,
    },);
  }
  return 'copied';
}

//endregion Helpers

//region Migration

/**
 Copies the legacy mise age identity to the monochromatic-dev configuration
 directory, preserving the legacy file's mode and leaving the legacy copy in
 place for rollback.

 @param env - environment holding the optional XDG configuration override

 @param home - home directory holding both configuration directories

 @returns what the migration did, naming paths only

 @throws EnvLocalJsonAgeIdentityMigrationError when the legacy file is not a
 regular file, cannot be read, or the copy cannot be made

 @example
 ```ts
 const outcome = await migrateAgeIdentity({ env: process.env, home: os.homedir() });
 ```
 */
export async function migrateAgeIdentity({
  env,
  home,
}: MigrateAgeIdentityOptions,): Promise<AgeIdentityMigrationOutcome> {
  /**
   Legacy identity path copied from and left in place.
   */
  const {
    legacy: { path: from, },
    preferred: { path: to, },
  } = defaultAgeIdentityLocations({
    env,
    home,
  },);

  if (await destinationIsPresent({
    from,
    to,
  },)) {
    return {
      status: 'destination-exists',
      from,
      to,
    };
  }

  /**
   What inspecting the legacy identity path found.
   */
  const legacyState = await legacyIdentityState({
    from,
    to,
  },);
  if ('absent' in legacyState) {
    return {
      status: 'legacy-absent',
      from,
      to,
    };
  }
  /**
   Metadata of the legacy identity file.
   */
  const { metadata, } = legacyState;
  if (!metadata.isFile()) {
    throw new EnvLocalJsonAgeIdentityMigrationError({
      from,
      to,
      reason: 'legacy-not-a-file',
    },);
  }

  try {
    await mkdir(
      dirname(to,),
      {
        recursive: true,
        mode: 0o700,
      },
    );
  }
  catch (error) {
    throw new EnvLocalJsonAgeIdentityMigrationError({
      from,
      to,
      reason: 'destination-unusable',
      cause: error,
    },);
  }

  /**
   Legacy file mode, including any permission bits the new copy must keep.
   */
  const mode = metadata.mode & FILE_MODE_MASK;
  /**
   Whether the copy happened or the destination raced into existence.
   */
  const copyOutcome = await copyIdentityFile({
    from,
    to,
    mode,
  },);
  if (copyOutcome === 'destination-exists') {
    return {
      status: 'destination-exists',
      from,
      to,
    };
  }

  return {
    status: 'copied',
    from,
    to,
  };
}

//endregion Migration
