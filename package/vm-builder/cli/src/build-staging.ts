/**
 One run's own place to build in, and the promotion of what it built to the one path `:import` reads.

 Since the owner's answer of 2026-11-29 the output lives in the account's cache folder, so two builds started from
 two checkouts write the same folder. Each run therefore builds into a directory of its own under
 `building/` and promotes the finished files by renaming them into place: a rename inside one filesystem replaces
 the name atomically, so a reader of the promoted path finds either the whole earlier image or the whole new one,
 and the last run to finish is the one `:import` copies. No lock is taken, so a run that crashes cannot leave one
 behind (`AGENTS.md` rule `NLK`).
 */
import { randomUUID, } from 'node:crypto';
import {
  mkdir,
  rename,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  BUILDER_MANIFEST_FILE_NAME,
  BUILT_QCOW2_RELATIVE_PATH,
} from './dev-vm.ts';
import {
  type CommandRunner,
  exec,
} from './exec.ts';
import { l, } from './logger.ts';
import { handBackCacheFolder, } from './output-ownership.ts';

//region Absence

/**
 Filesystem code node puts on the error of a path nothing stands at.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Reports whether a caught value is the filesystem's answer for a path nothing stands at.

 The code is read without a type assertion, so a value that is not an object carrying a `code` answers `false` instead
 of a guess.

 @param error - value a filesystem call raised

 @returns Whether the raised value carries {@link MISSING_PATH_CODE}
 */
function isMissingPath({ error, }: { readonly error: unknown; },): boolean {
  if ((typeof error) !== 'object')
    return false;
  if (error === null)
    return false;
  if (!('code' in error))
    return false;
  /**
   The code the raised value carries, which a filesystem answer spells as a string.
   */
  const code: unknown = error.code;
  return ((typeof code) === 'string') && (code === MISSING_PATH_CODE);
}

//endregion Absence

//region Failures

/**
 Raised when a converter that reported success left no qcow2 where it was told to write one.

 A failed run is better than a promotion that renames nothing and leaves an older image where the person believes
 the new one is.

 @example
 ```ts
 throw new StagedImageMissingError({ stagedQcow2Path: '/cache/building/9f/qcow2/disk.qcow2' });
 ```
 */
export class StagedImageMissingError extends Error {
  /**
   @param stagedQcow2Path - file the converter was to have written
   */
  constructor(
    { stagedQcow2Path, }: { readonly stagedQcow2Path: string; },
  ) {
    super(
      `bootc-image-builder finished without writing ${stagedQcow2Path}; nothing was promoted, so the image at the output path is the one an earlier run left`,
    );
    this.name = 'StagedImageMissingError';
  }
}

//endregion Failures

//region Staging

/**
 Makes the directory one run converts into.

 The name is a fresh identifier, so two runs from two checkouts never share a directory and neither waits for the
 other.

 @param stagingParentDirectory - folder the run's own directories are made in, from `devVmDiskPaths`

 @returns Absolute path of this run's staging directory, created

 @example
 ```ts
 const stagingDirectory = await createStagingDirectory({ stagingParentDirectory: '/cache/monochromatic-dev/vm-builder/building' },);
 ```
 */
export async function createStagingDirectory(
  { stagingParentDirectory, }: { readonly stagingParentDirectory: string; },
): Promise<string> {
  /**
   This run's own directory, named by an identifier nothing else can pick.
   */
  const stagingDirectory = join(
    stagingParentDirectory,
    randomUUID(),
  );
  await mkdir(
    stagingDirectory,
    { recursive: true, },
  );
  return stagingDirectory;
}

//endregion Staging

//region Promotion

/**
 Renames the image a run built, and the manifest beside it, onto the paths `:import` and a person read.

 The rename replaces an image an earlier run promoted, which is what makes two builds at once safe: both finish,
 the later one is what stays, and no reader ever opens a half-written file. The manifest is renamed after the image,
 so a promotion interrupted between the two leaves a manifest from the other run beside a whole image rather than a
 manifest describing a file that is not there.

 The staging directory is removed once its files have moved, so a successful run leaves nothing under `building/`.

 @param stagingDirectory - directory this run converted into

 @param outputDirectory - directory every run promotes into

 @throws {@link StagedImageMissingError} when the staging directory holds no qcow2 at `qcow2/disk.qcow2`

 @example
 ```ts
 await promoteBuiltImage({ stagingDirectory: '/cache/monochromatic-dev/vm-builder/building/9f', outputDirectory: '/cache/monochromatic-dev/vm-builder/output' },);
 ```
 */
export async function promoteBuiltImage(
  {
    stagingDirectory,
    outputDirectory,
  }: {
    readonly stagingDirectory: string;
    readonly outputDirectory: string;
  },
): Promise<void> {
  /**
   Logger for this function's own records.
   */
  const rl = tagged({
    tag: promoteBuiltImage.name,
    l,
  },);
  /**
   Image the converter was to have written.
   */
  const stagedQcow2Path = join(
    stagingDirectory,
    BUILT_QCOW2_RELATIVE_PATH,
  );
  /**
   Path the promoted image is read from.
   */
  const promotedQcow2Path = join(
    outputDirectory,
    BUILT_QCOW2_RELATIVE_PATH,
  );
  /**
   Manifest the converter was to have written beside the image.
   */
  const stagedManifestPath = join(
    stagingDirectory,
    BUILDER_MANIFEST_FILE_NAME,
  );
  await mkdir(
    join(
      outputDirectory,
      'qcow2',
    ),
    { recursive: true, },
  );
  try {
    await rename(
      stagedQcow2Path,
      promotedQcow2Path,
    );
  }
  catch (error) {
    if (isMissingPath({ error, },))
      throw new StagedImageMissingError({ stagedQcow2Path, },);
    throw error;
  }
  try {
    await rename(
      stagedManifestPath,
      join(
        outputDirectory,
        BUILDER_MANIFEST_FILE_NAME,
      ),
    );
  }
  catch (error) {
    if (isMissingPath({ error, },)) {
      rl.debug(`the converter left no manifest in ${stagingDirectory}`,);
    }
    else {
      console.warn(
        `[vm-builder] could not promote the manifest from ${stagingDirectory} to ${outputDirectory}, so the image is there without the manifest ${BUILDER_MANIFEST_FILE_NAME} a converter usually leaves beside it: ${caughtValueText(error,)}`,
      );
    }
  }
  await rm(
    stagingDirectory,
    {
      recursive: true,
      force: true,
    },
  );
}

/**
 Gives up on a run that failed inside the rootful steps: hands the cache folder back to the account, then removes
 what this run had staged.

 Neither step may hide the failure that got here, so a step that fails is reported at warning level beside it and
 the caller rethrows its own error. The warning names the command that repairs what it could not.

 @param stagingDirectory - directory this run converted into

 @param cacheDirectory - folder a rootful step may have written root-owned files into

 @param owner - login name the cache folder is handed back to

 @param runner - command runner; tests pass one that records the call instead of changing ownership

 @example
 ```ts
 await discardFailedBuild({ stagingDirectory: '/cache/monochromatic-dev/vm-builder/building/9f', cacheDirectory: '/cache/monochromatic-dev/vm-builder', owner: 'user', },);
 ```
 */
export async function discardFailedBuild(
  {
    stagingDirectory,
    cacheDirectory,
    owner,
    runner = exec,
  }: {
    readonly stagingDirectory: string;
    readonly cacheDirectory: string;
    readonly owner: string;
    readonly runner?: CommandRunner;
  },
): Promise<void> {
  try {
    await handBackCacheFolder({
      cacheDirectory,
      owner,
      runner,
    },);
  }
  catch (error) {
    console.warn(
      `[vm-builder] could not hand ${cacheDirectory} back to ${owner} after the failed build, so part of it may be root-owned; repair it with: sudo chown --recursive ${owner}:${owner} ${cacheDirectory} (${caughtValueText(error,)})`,
    );
  }
  try {
    await rm(
      stagingDirectory,
      {
        recursive: true,
        force: true,
      },
    );
  }
  catch (error) {
    console.warn(
      `[vm-builder] could not remove the failed build's staging directory ${stagingDirectory}; remove it with: rm --recursive --force ${stagingDirectory} (${caughtValueText(error,)})`,
    );
  }
}

//endregion Promotion
