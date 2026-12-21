/**
 Atomic file publication and cleanup for settings, links, and private rollback records.
 */

import {
  chmod,
  mkdir,
  rename,
  rmdir,
  symlink,
  unlink,
  writeFile,
} from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isErrorCode,
  SettingsInstallationError,
} from './install-settings-error.ts';
import {
  PRIVATE_DIRECTORY_MODE,
  type SettingsPaths,
} from './install-settings-paths.ts';

//region Atomic operations

/**
 Creates a directory tree for a validated target or private state directory.

 @param path - directory to create

 @param label - description used in a refusal

 @throws SettingsInstallationError when creation fails

 @example
 ```ts
 await ensureDirectory({ path: '/home/user/.pi/agent/bin', label: 'launcher directory' });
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
 await removeFileIfExists({ path: '/home/user/.pi/agent/.settings.json.pi-resource-limit.tmp', label: 'temporary file' });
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
 Cleans a temporary file after a failed publish without hiding the first failure.

 @param error - failure that brought the publish path here

 @param tempPath - temporary path to remove

 @param path - target path named in a combined refusal

 @throws SettingsInstallationError when cleanup also fails
 */
async function discardTemporaryFile({
  error,
  tempPath,
  path,
}: {
  readonly error: unknown;
  readonly tempPath: string;
  readonly path: string;
},): Promise<void> {
  try {
    await unlink(tempPath,);
  }
  catch (cleanupError) {
    if (isErrorCode({
      error: cleanupError,
      code: 'ENOENT',
    },)) {
      return;
    }
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The file ${path} could not be written: ${caughtValueText(error,)}; cleaning ${tempPath} also failed: ${caughtValueText(cleanupError,)}.`,
      cause: error,
    },);
  }
}

/**
 Publishes text through a temporary file in the target directory and a rename.

 @param path - final target path

 @param tempPath - sibling temporary path

 @param text - complete document text

 @param mode - permission mode for the final file

 @throws SettingsInstallationError when publishing fails

 @example
 ```ts
 await atomicWriteFile({ path: '/home/user/.pi/agent/settings.json', tempPath, text: '{}\n', mode: 0o600 });
 ```
 */
export async function atomicWriteFile({
  path,
  tempPath,
  text,
  mode,
}: {
  readonly path: string;
  readonly tempPath: string;
  readonly text: string;
  readonly mode: number;
},): Promise<void> {
  await removeFileIfExists({
    path: tempPath,
    label: 'temporary file',
  },);
  try {
    await writeFile(
      tempPath,
      text,
      {
        encoding: 'utf8',
        flag: 'wx',
        mode,
      },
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
    await discardTemporaryFile({
      error,
      tempPath,
      path,
    },);
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The file ${path} could not be written: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

/**
 Replaces a symlink atomically through a sibling temporary symlink.

 @param linkPath - final launcher link path

 @param tempPath - sibling temporary symlink path

 @param target - symlink target text

 @throws SettingsInstallationError when creation or rename fails

 @example
 ```ts
 await atomicReplaceSymlink({ linkPath: '/home/user/.pi/agent/bin/pi', tempPath, target: '/repo/launcher' });
 ```
 */
export async function atomicReplaceSymlink({
  linkPath,
  tempPath,
  target,
}: {
  readonly linkPath: string;
  readonly tempPath: string;
  readonly target: string;
},): Promise<void> {
  await removeFileIfExists({
    path: tempPath,
    label: 'temporary symlink',
  },);
  try {
    await symlink(
      target,
      tempPath,
    );
    await rename(
      tempPath,
      linkPath,
    );
  }
  catch (error) {
    await discardTemporaryFile({
      error,
      tempPath,
      path: linkPath,
    },);
    throw new SettingsInstallationError({
      operation: 'write',
      message: `The launcher link ${linkPath} could not be published: ${caughtValueText(error,)}.`,
      cause: error,
    },);
  }
}

//endregion Atomic operations

//region Cleanup

/**
 Removes a directory only when it is empty.

 @param path - directory to remove

 @param label - description used in a refusal

 @throws SettingsInstallationError when rmdir fails for a reason other than absence or non-empty

 @example
 ```ts
 await removeEmptyDirectory({ path: '/home/user/.pi/agent/bin', label: 'launcher directory' });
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

/**
 Removes every known temporary file left by an interrupted write.

 @param paths - paths whose temporary siblings are cleaned

 @throws SettingsInstallationError when unlinking a temporary path fails

 @example
 ```ts
 await cleanupTemporaryFiles({ paths });
 ```
 */
export async function cleanupTemporaryFiles({ paths, }: { readonly paths: SettingsPaths; },): Promise<void> {
  await removeFileIfExists({
    path: paths.settingsTemp,
    label: 'temporary settings file',
  },);
  await removeFileIfExists({
    path: paths.processesTemp,
    label: 'temporary processes configuration',
  },);
  await removeFileIfExists({
    path: paths.launcherTemp,
    label: 'temporary launcher link',
  },);
  await removeFileIfExists({
    path: paths.stateTemp,
    label: 'temporary rollback record',
  },);
}

//endregion Cleanup
