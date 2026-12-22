/**
 Atomic file publication and cleanup for settings and private rollback records.

 Temporary siblings carry a fresh per-call name and are created exclusively. Only a path this
 call created itself is removed.
 */

import { randomUUID, } from 'node:crypto';
import {
  chmod,
  mkdir,
  open,
  rename,
  rmdir,
  unlink,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isErrorCode,
  SettingsInstallationError,
} from './install-settings-error.ts';
import { PRIVATE_DIRECTORY_MODE, } from './install-settings-paths.ts';

//region Directory and removal helpers

/**
 Creates a directory tree for a validated target or private state directory.

 @param path - directory to create

 @param label - description used in a refusal

 @throws SettingsInstallationError when creation fails

 @example
 ```ts
 await ensureDirectory({ path: '/fixture/user/.pi/agent/extensions', label: 'extensions directory' });
 ```
 */
export async function ensureDirectory({
  path,
  label,
}: {
  readonly path: string;
  readonly label: string;
},): Promise<void> {
  try {
    await mkdir(
      path,
      {
        recursive: true,
        mode: PRIVATE_DIRECTORY_MODE,
      },
    );
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The ${label} ${path} could not be created: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

/**
 Removes a file or symlink when present.

 @param path - path to unlink

 @param label - description used in a refusal

 @throws SettingsInstallationError when unlink fails for a reason other than absence

 @example
 ```ts
 await removeFileIfExists({ path: '/fixture/user/.pi/agent/settings.json', label: 'Pi settings file' });
 ```
 */
export async function removeFileIfExists({
  path,
  label,
}: {
  readonly path: string;
  readonly label: string;
},): Promise<void> {
  try {
    await unlink(path,);
  }
  catch (error) {
    if (isErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      return;
    }
    throw new SettingsInstallationError({
      operation: 'rollback',
      message: `The ${label} ${path} could not be removed: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

/**
 Removes a directory only when it is empty.

 @param path - directory to remove

 @param label - description used in a refusal

 @throws SettingsInstallationError when rmdir fails for a reason other than absence or non-empty

 @example
 ```ts
 await removeEmptyDirectory({ path: '/fixture/user/.pi/agent/extensions', label: 'extensions directory' });
 ```
 */
export async function removeEmptyDirectory({
  path,
  label,
}: {
  readonly path: string;
  readonly label: string;
},): Promise<void> {
  try {
    await rmdir(path,);
  }
  catch (error) {
    if (isErrorCode({
      error,
      code: 'ENOENT',
    },) || isErrorCode({
      error,
      code: 'ENOTEMPTY',
    },)) {
      return;
    }
    throw new SettingsInstallationError({
      operation: 'rollback',
      message: `The ${label} ${path} could not be removed: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

//endregion Directory and removal helpers

//region Fresh temporary siblings

/**
 Builds a fresh hidden sibling path for one temporary entry.

 @param path - target path whose directory receives the temporary sibling

 @param kind - short suffix naming the temporary entry's role

 @returns an unused-looking sibling path carrying this process and a random identifier

 @example
 ```ts
 const tempPath = freshTemporarySibling({ path: '/fixture/user/settings.json', kind: 'tmp' });
 ```
 */
export function freshTemporarySibling({
  path,
  kind,
}: {
  readonly path: string;
  readonly kind: 'tmp';
},): string {
  return join(
    dirname(path,),
    `.${basename(path,)}.${String(process.pid,)}-${randomUUID()}.pi-resource-limit.${kind}`,
  );
}

/**
 Creates the cleanup guard for a temporary path this call created.

 @param tempPath - temporary path owned by this call

 @returns asynchronous disposable removing only that path

 @example
 ```ts
 await using cleanup = ownedTemporaryCleanup({ tempPath });
 ```
 */
export function ownedTemporaryCleanup({
  tempPath,
}: { readonly tempPath: string; },): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      await removeFileIfExists({
        path: tempPath,
        label: 'temporary file',
      },);
    },
  };
}

//endregion Fresh temporary siblings

//region Atomic file publication

/**
 Publishes text through a fresh exclusive temporary file and an atomic rename.

 @param path - final target path

 @param text - complete document text

 @param mode - permission mode for the final file

 @throws SettingsInstallationError when publishing fails

 @example
 ```ts
 await atomicWriteFile({ path: '/fixture/user/.pi/agent/settings.json', text: '{}\n', mode: 0o600 });
 ```
 */
export async function atomicWriteFile({
  path,
  text,
  mode,
}: {
  readonly path: string;
  readonly text: string;
  readonly mode: number;
},): Promise<void> {
  /**
   Temporary sibling path owned by this call.
   */
  const tempPath = freshTemporarySibling({
    path,
    kind: 'tmp',
  },);
  try {
    /**
     Exclusively opened handle for the fresh temporary file.
     */
    await using handle = await open(
      tempPath,
      'wx',
      mode,
    );
    /**
     Guard that removes only this call's temporary file on exit.
     */
    await using _cleanup = ownedTemporaryCleanup({ tempPath, },);
    await handle.writeFile(
      text,
      { encoding: 'utf8', },
    );
    await chmod(
      tempPath,
      mode,
    );
    await rename(
      tempPath,
      path,
    );
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The file ${path} could not be written: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

//endregion Atomic file publication
