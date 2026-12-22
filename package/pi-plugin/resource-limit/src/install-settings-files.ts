/**
 Ownership checks and filesystem observations for settings installation and rollback.
 */

import type { Stats, } from 'node:fs';

import {
  lstat,
  readFile,
  readlink,
} from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  currentUserId,
  isErrorCode,
  SettingsInstallationError,
} from './install-settings-error.ts';
import {
  FILE_MODE_MASK,
  type FileSnapshot,
  type LinkObservation,
} from './install-settings-paths.ts';

//region Constants

/**
 Permission bits that mark a file executable.
 */
const EXECUTABLE_BITS = 0o111;

//endregion Constants

//region Observations

/**
 Reads file metadata, reporting absence without hiding other failures.

 @param path - path to inspect

 @param label - description used in a refusal

 @returns whether the path exists and its metadata
 */
async function fileDetails({
  path,
  label,
}: {
  readonly path: string;
  readonly label: string;
},): Promise<
  | { readonly present: false }
    | {
      readonly present: true;
      readonly value: Stats
    }
  > {
  try {
    /**
     Metadata of the inspected path.
     */
    const value = await lstat(path,);
    return {
      present: true,
      value,
    };
  }
  catch (error) {
    if (isErrorCode({
      error,
      code: 'ENOENT',
    },)) {
      return { present: false, };
    }
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} could not be inspected: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

/**
 Requires an existing regular executable file owned by the current user.

 @param path - absolute artifact path

 @param label - description used in a refusal

 @throws SettingsInstallationError when the artifact is absent, foreign, or not executable

 @example
 ```ts
 await validateOwnedExecutable({ path: '/repo/package/pi-plugin/resource-limit/bin/pi', label: 'launcher artifact' });
 ```
 */
export async function validateOwnedExecutable({
  path,
  label,
}: {
  readonly path: string;
  readonly label: string;
},): Promise<void> {
  /**
   Metadata of the artifact path.
   */
  const details = await fileDetails({
    path,
    label,
  },);
  if (!details.present) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} does not exist; nothing was changed.`,
    },);
  }
  /**
   Metadata of the existing artifact.
   */
  const info = details.value;
  if ((!info.isFile()) || info.isSymbolicLink()) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} is not a regular file; nothing was changed.`,
    },);
  }
  if (info.uid !== currentUserId()) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} is not owned by the current user; nothing was changed.`,
    },);
  }
  if ((info.mode & EXECUTABLE_BITS) === 0) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} is not executable; nothing was changed.`,
    },);
  }
}

/**
 Requires an existing directory owned by the current user and not a symlink.

 @param path - absolute directory path

 @param label - description used in a refusal

 @throws SettingsInstallationError when the directory is absent, foreign, or not a directory

 @example
 ```ts
 await validateOwnedDirectory({ path: '/fixture/user/.pi/agent', label: 'Pi agent directory' });
 ```
 */
export async function validateOwnedDirectory({
  path,
  label,
}: {
  readonly path: string;
  readonly label: string;
},): Promise<void> {
  /**
   Metadata of the directory path.
   */
  const details = await fileDetails({
    path,
    label,
  },);
  if (!details.present) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} does not exist; nothing was changed.`,
    },);
  }
  /**
   Metadata of the existing directory.
   */
  const info = details.value;
  if ((!info.isDirectory()) || info.isSymbolicLink()) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} is not a directory; nothing was changed.`,
    },);
  }
  if (info.uid !== currentUserId()) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} is not owned by the current user; nothing was changed.`,
    },);
  }
}

/**
 Reads one regular file, or records that it is absent.

 @param path - absolute file path

 @param label - description used in a refusal

 @returns the file snapshot with its mode

 @throws SettingsInstallationError when the path is not an owned regular file

 @example
 ```ts
 const snapshot = await readFileSnapshot({ path: '/fixture/user/.pi/agent/settings.json', label: 'Pi settings file' });
 ```
 */
export async function readFileSnapshot({
  path,
  label,
}: {
  readonly path: string;
  readonly label: string;
},): Promise<FileSnapshot> {
  /**
   Metadata of the inspected file.
   */
  const details = await fileDetails({
    path,
    label,
  },);
  if (!details.present) {
    return { kind: 'absent', };
  }
  /**
   Metadata of the existing file.
   */
  const info = details.value;
  if (!info.isFile()) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} exists and is not a regular file owned by the current user; nothing was changed.`,
    },);
  }
  if (info.uid !== currentUserId()) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} is not owned by the current user; nothing was changed.`,
    },);
  }
  try {
    /**
     Text read from the file.
     */
    const text = await readFile(
      path,
      { encoding: 'utf8', },
    );
    return {
      kind: 'present',
      text,
      mode: info.mode & FILE_MODE_MASK,
    };
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'read',
      message: `The ${label} ${path} could not be read: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

/**
 Observes the launcher link path without following a symlink.

 @param path - absolute launcher link path

 @param label - description used in a refusal

 @returns what exists at the path

 @example
 ```ts
 const observation = await readLinkObservation({ path: '/fixture/user/.pi/agent/bin/pi', label: 'launcher link' });
 ```
 */
export async function readLinkObservation({
  path,
  label,
}: {
  readonly path: string;
  readonly label: string;
},): Promise<LinkObservation> {
  /**
   Metadata of the inspected link path.
   */
  const details = await fileDetails({
    path,
    label,
  },);
  if (!details.present) {
    return { kind: 'absent', };
  }
  if (!details.value
    .isSymbolicLink()) {
    return { kind: 'other', };
  }
  try {
    /**
     Symlink target text.
     */
    const target = await readlink(path,);
    return {
      kind: 'symlink',
      target,
      userId: details.value
        .uid,
    };
  }
  catch (error) {
    throw new SettingsInstallationError({
      operation: 'read',
      message: `The ${label} ${path} could not be read: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

/**
 Says whether a directory exists, refusing a non-directory or foreign owner.

 @param path - directory path

 @param label - description used in a refusal

 @returns whether the directory exists

 @throws SettingsInstallationError when the path exists but is not an owned directory

 @example
 ```ts
 const exists = await directoryExistsOrAbsent({ path: '/fixture/user/.pi/agent/extensions', label: 'extensions directory' });
 ```
 */
export async function directoryExistsOrAbsent({
  path,
  label,
}: {
  readonly path: string;
  readonly label: string;
},): Promise<boolean> {
  /**
   Metadata of the inspected directory.
   */
  const details = await fileDetails({
    path,
    label,
  },);
  if (!details.present) {
    return false;
  }
  if ((!details.value
    .isDirectory())
    || details.value
      .isSymbolicLink()) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} exists and is not a directory; nothing was changed.`,
    },);
  }
  if (details.value
    .uid
    !== currentUserId()) {
    throw new SettingsInstallationError({
      operation: 'validate',
      message: `The ${label} ${path} is not owned by the current user; nothing was changed.`,
    },);
  }
  return true;
}

//endregion Observations
