/**
 Removes ReactOS templates other than the newest two, but only when no disk under
 the machines folder names one as its backing file and every such disk could be
 read, and the records and pictures of failed builds that are no longer among
 the newest.

 Run after a template is published, by the create that published it.

 @module
 */

import {
  readdir,
  rm,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import {
  IMAGES_DIR,
  VMS_DIR,
} from './config.ts';
import {
  NO_BACKING_FILE,
  qcow2BackingFileName,
} from './qcow2-backing-file.ts';
import type { ReactosBuild, } from './reactos-builds.ts';
import {
  FAILED_RECORD_EXTENSIONS,
  FAILED_RECORD_PREFIX,
  installedReactosTemplates,
  REACTOS_BUILDS_TRIED,
} from './reactos-image-files.ts';
import type { ReactosImageSpec, } from './registry.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 How many installed templates are always kept.
 */
const TEMPLATES_KEPT = 2;

//region Removal

/**
 Every qcow2 disk under the machines folder: each machine's own, and a bake's.

 @returns the disks' paths

 @example
 ```ts
 const disks = await disksUnderMachines();
 ```
 */
async function disksUnderMachines(): Promise<readonly string[]> {
  /**
   The machines folder's entries, or none when it does not exist yet.
   */
  const folders = await (async function listed(): Promise<readonly string[]> {
    try {
      return await readdir(VMS_DIR,);
    }
    catch (error) {
      if (hasErrorCode({
        code: 'ENOENT',
        error,
      },)) {
        tagged({
          tag: disksUnderMachines.name,
          l,
        },)
          .debug(`no machines folder yet: ${String(error,)}`,);
        return [];
      }
      throw error;
    }
  })();
  /**
   Each folder's disks.
   */
  const perFolder = await Promise.all(folders.map(async function disksIn(folder,): Promise<readonly string[]> {
    /**
     The folder's path.
     */
    const path = join(
      VMS_DIR,
      folder,
    );
    if (!(await stat(path,)).isDirectory())
      return [];
    return (await readdir(path,))
      .filter(function isDisk(name,) {
        return name.endsWith('.qcow2',);
      },)
      .map(function inFolder(name,) {
        return join(
          path,
          name,
        );
      },);
  },),);
  return perFolder.flat();
}

/**
 The files whose identity, device and inode, some disk under the machines folder
 names as its backing file; a disk that cannot be read makes the answer unknown.

 @returns the identities as `device:inode`, or `unknown`

 @example
 ```ts
 const named = await backingFilesInUse();
 ```
 */
async function backingFilesInUse(): Promise<ReadonlySet<string> | 'unknown'> {
  /**
   Logger scoped to this check.
   */
  const rl = tagged({
    tag: backingFilesInUse.name,
    l,
  },);
  /**
   Identities named so far.
   */
  const named = new Set<string>();
  for (const disk of await disksUnderMachines()) {
    try {
      /**
       The file this disk names as its backing file.
       */
      // oxlint-disable-next-line no-await-in-loop -- one header read per disk; a disk that cannot be read ends the check
      const backing = await qcow2BackingFileName(disk,);
      if (backing === NO_BACKING_FILE)
        continue;
      /**
       The backing file, relative to the disk's folder when its name is relative.
       */
      // oxlint-disable-next-line no-await-in-loop -- one stat per disk
      const target = await stat(resolve(
        dirname(disk,),
        backing,
      ),);
      named.add(`${String(target.dev,)}:${String(target.ino,)}`,);
    }
    catch (error) {
      rl.info(`${disk} could not be read, so no ReactOS template is removed now: ${String(error,)}`,);
      return 'unknown';
    }
  }
  return named;
}

/**
 Removes ReactOS templates other than the newest two that no disk names, and the
 records and pictures of failed builds that are no longer among the newest.

 A removal that fails is logged: the template a create needed is already chosen.

 @param builds - the newest builds of `master`, newest first

 @param spec - the ReactOS image

 @example
 ```ts
 await removeOldReactosFiles({ builds, spec });
 ```
 */
export async function removeOldReactosFiles({
  builds,
  spec,
}: {
  readonly builds: readonly ReactosBuild[];
  readonly spec: ReactosImageSpec;
},): Promise<void> {
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: removeOldReactosFiles.name,
    l,
  },);
  try {
    /**
     The order of each build in `master`, newest first.
     */
    const rank = new Map(builds.map(function rankOf(
      build,
      index,
    ) {
      return [
        build.id,
        index,
      ] as const;
    },),);
    /**
     Templates here, newest build first; a build no longer listed counts as older
     than every listed one.
     */
    const templates = (await installedReactosTemplates(spec,)).toSorted(function byBuild(
      a,
      b,
    ) {
      return (rank.get(a.id,) ?? builds.length) - (rank.get(b.id,) ?? builds.length);
    },);
    /**
     Templates beyond the newest two.
     */
    const older = templates.slice(TEMPLATES_KEPT,);
    if (older.length > 0) {
      /**
       Files some disk names as its backing file.
       */
      const named = await backingFilesInUse();
      if (named !== 'unknown') {
        await Promise.all(older.map(async function removeUnlessNamed(template,) {
          /**
           The template's identity.
           */
          const identity = await stat(template.path,);
          if (named.has(`${String(identity.dev,)}:${String(identity.ino,)}`,))
            return;
          await rm(
            template.path,
            { force: true, },
          );
          rl.info(`removed the ReactOS template ${template.path}: no machine's disk names it, and two newer templates are kept`,);
        },),);
      }
    }
    /**
     Builds whose failure records are still read.
     */
    const current = new Set(builds.slice(
      0,
      REACTOS_BUILDS_TRIED,
    )
      .map(function idOf(build,) {
        return build.id;
      },),);
    await Promise.all(
      (await readdir(IMAGES_DIR,))
        .filter(function isStaleRecord(name,) {
          /**
           The build a record or picture is about, or `undefined` for any other file.
           */
          const id = FAILED_RECORD_EXTENSIONS
            .filter(function endsName(extension,) {
              return name.startsWith(FAILED_RECORD_PREFIX,) && name.endsWith(extension,);
            },)
            .map(function idOf(extension,) {
              return name.slice(
                FAILED_RECORD_PREFIX.length,
                -extension.length,
              );
            },)[0];
          return (id !== undefined) && (!current.has(id,));
        },)
        .map(async function removeRecord(name,) {
          await rm(
            join(
              IMAGES_DIR,
              name,
            ),
            { force: true, },
          );
        },),
    );
  }
  catch (error) {
    rl.info(`old ReactOS files could not all be removed; they are tried again after the next new build: ${String(error,)}`,);
  }
}

//endregion Removal
