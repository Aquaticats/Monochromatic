/**
 The labels a Google Cloud `run-commit` puts on a boot disk and a machine as it
 creates them: the name of its run, so `remove-template` removes a leftover disk
 by that name, and a mark of the data folder that made it, so a later run of the
 same name knows which leftovers its own lock proves abandoned.

 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  mkdir,
  readlink,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { DATA_DIR, } from '../../config.ts';
import { RUN_COMMIT_COMMAND_USER_KEY, } from '../run-commit/exec-context.ts';
import { gcloudLabelsOf, } from './create-arguments.ts';
import type { GcloudDisk, } from './types.ts';

//region Labels

/**
 Label key naming the run a disk was made for.
 */
export const RUN_COMMIT_RUN_LABEL = 'mvm-run-commit';

/**
 Label key holding the mark of the data folder whose run made a disk.
 */
export const RUN_COMMIT_HOST_LABEL = 'mvm-run-host';

/**
 Label key marking a disk as a kept `run-commit` worktree template.
 */
export const RUN_COMMIT_TEMPLATE_LABEL = 'mvm-template';

/**
 Bytes in one data folder's random mark.
 */
const HOST_MARK_BYTES = 8;

/**
 The random mark of this data folder, made on first use. It names no computer and
 no account. It stands beside the run-commit locks, because a disk carrying it
 was made by a run those locks cover.

 @returns the mark

 @example
 ```ts
 const mark = await runCommitHostMark();
 ```
 */
export async function runCommitHostMark(): Promise<string> {
  /**
   Folder of the run-commit locks.
   */
  const directory = join(
    DATA_DIR,
    'run-commit-locks',
  );
  await mkdir(
    directory,
    {
      mode: 0o700,
      recursive: true,
    },
  );
  /**
   Link whose target is the mark, so it stands whole from the moment it exists.
   */
  const path = join(
    directory,
    'disk-host-mark',
  );
  try {
    await symlink(
      randomBytes(HOST_MARK_BYTES,)
        .toString('hex',),
      path,
    );
  }
  catch (error: unknown) {
    if (!(Error.isError(error,) && ('code' in error)
      && (error.code === 'EEXIST')))
      throw error;
    // Another call made the mark first; it is read below.
  }
  return await readlink(path,);
}

/**
 The `--labels` value of a run's candidate boot disk.

 @param runName - name of the run, which is its template's name

 @param hostMark - mark of this data folder

 @returns comma-separated labels

 @example
 ```ts
 runCommitDiskLabels({ hostMark: '0123456789abcdef', runName: 'wt-0123456789ab' });
 ```
 */
export function runCommitDiskLabels({
  hostMark,
  runName,
}: {
  readonly hostMark: string;
  readonly runName: string;
},): string {
  return `mvm=true,${RUN_COMMIT_RUN_LABEL}=${runName},${RUN_COMMIT_HOST_LABEL}=${hostMark}`;
}

/**
 The `--labels` value of a run's machine: every mvm machine's labels, and the
 run and data folder that made it, so a later run of the same name knows a
 machine its own lock proves abandoned.

 @param name - machine name without mvm's prefix

 @param runName - name of the run, which is its template's name

 @param hostMark - mark of this data folder

 @returns comma-separated labels

 @example
 ```ts
 runCommitMachineLabels({ hostMark: '0123456789abcdef', name: 'wt-e1a2b3c4', runName: 'wt-0123456789ab' });
 ```
 */
export function runCommitMachineLabels({
  commandUser,
  hostMark,
  name,
  runName,
}: {
  readonly commandUser?: string;
  readonly hostMark: string;
  readonly name: string;
  readonly runName: string;
},): string {
  return `${gcloudLabelsOf(name,)},${RUN_COMMIT_RUN_LABEL}=${runName},${RUN_COMMIT_HOST_LABEL}=${hostMark}${
    (commandUser === undefined) ? '' : `,${RUN_COMMIT_COMMAND_USER_KEY}=${commandUser}`
  }`;
}

/**
 Whether a disk was made for this run name by a run of this data folder. A
 caller holding that name's lock knows such a disk's run is gone, or is itself.

 @param disk - disk read from the listing

 @param hostMark - mark of this data folder

 @param runName - name of the run

 @returns whether the disk is that run's

 @example
 ```ts
 isRunCommitDiskOfThisHost({ disk, hostMark, runName: 'wt-0123456789ab' });
 ```
 */
export function isRunCommitDiskOfThisHost({
  disk,
  hostMark,
  runName,
}: {
  readonly disk: GcloudDisk;
  readonly hostMark: string;
  readonly runName: string;
},): boolean {
  return (disk.labels
    .mvm
    === 'true')
    && (disk.labels[RUN_COMMIT_RUN_LABEL] === runName)
    && (disk.labels[RUN_COMMIT_HOST_LABEL] === hostMark);
}

//endregion Labels
