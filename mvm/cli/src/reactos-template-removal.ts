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
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { IMAGES_DIR, } from './config.ts';
import {
  DISKS_UNREADABLE,
  machinesByBackingFile,
} from './machine-disks-and-their-backing-files.ts';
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
      const named = await machinesByBackingFile();
      if (named !== DISKS_UNREADABLE) {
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
          const [id,] = FAILED_RECORD_EXTENSIONS
            .filter(function endsName(extension,) {
              return name.startsWith(FAILED_RECORD_PREFIX,) && name.endsWith(extension,);
            },)
            .map(function idOf(extension,) {
              return name.slice(
                FAILED_RECORD_PREFIX.length,
                -extension.length,
              );
            },);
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
