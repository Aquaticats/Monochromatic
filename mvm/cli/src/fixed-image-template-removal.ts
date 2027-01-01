/**
 Removing old fixed-image templates after a fresh bake, keeping every template
 a machine's disk still names as its backing file.

 The removal reads each template's copies by file identity, so a template an
 older mvm stored under the data folder's images folder goes with its cache copy
 only when no disk names either.

 @module
 */

import { rm, } from 'node:fs/promises';
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import {
  DATA_IMAGES_DIR,
  VMS_DIR,
} from './config.ts';
import {
  DISKS_UNREADABLE,
  fileIdentityOf,
  machinesByBackingFile,
} from './machine-disks-and-their-backing-files.ts';
import { devToolsReleasesSidecarPath, } from './dev-tools-template-releases.ts';
import { installedFixedImageTemplates, } from './fixed-image-templates.ts';
import { templateBakeRecordPathOf, } from './template-bake-record.ts';
import type { FixedImageSpec, } from './registry.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Returned when no file stands at a path.
 */
const NO_FILE_IDENTITY: unique symbol = Symbol('a path with no file standing at it',);

//region Removal

/**
 Removes every template of one image except the one just baked that no disk under
 the machines folder names as its backing file, and keeps every old template when
 such a disk cannot be read.

 For an undated template an earlier mvm baked, the name under the data folder's
 images folder goes with it when the copy in the cache folder goes, so a guest
 that still records that old path keeps both until it is destroyed.

 @param keepPath - the template just baked, which stays

 @param spec - the image whose old templates are removed

 @example
 ```ts
 await removeOldFixedImageTemplates({ spec: IMAGES.ubuntu, keepPath: newPath });
 ```
 */
export async function removeOldFixedImageTemplates({
  keepPath,
  spec,
}: {
  readonly keepPath: string;
  readonly spec: FixedImageSpec;
},): Promise<void> {
  /**
   Logger scoped to this removal.
   */
  const rl = tagged({
    tag: removeOldFixedImageTemplates.name,
    l,
  },);
  /**
   Templates older than the one just baked.
   */
  const old = (await installedFixedImageTemplates(spec,))
    .filter(function isNotKept(template,) {
      return template.path !== keepPath;
    },);
  if (old.length === 0)
    return;
  /**
   Files some machine's disk names as its backing file.
   */
  const named = await machinesByBackingFile();
  if (named === DISKS_UNREADABLE) {
    rl.info(`kept every older template of ${spec.templateFileName}, because a disk under ${VMS_DIR} could not be read to tell whether it is an overlay on one`,);
    return;
  }
  await Promise.all(old.map(async function removeUnlessNamed(template,) {
    /**
     Identities of the template's copies: the cache file, and for an undated
     template the old name under the data folder that a guest may record.
     */
    const identities = new Set<string>();
    /**
     The cache file's identity, absent when another process already removed it.
     */
    const identity = await identityIfPresent(template.path,);
    if (identity !== NO_FILE_IDENTITY)
      identities.add(identity,);
    /**
     Path of an undated template's old name under the data folder, or
     {@link NO_FILE_IDENTITY} for a dated one.
     */
    const dataPath = (template.dated)
      ? NO_FILE_IDENTITY
      : join(
        DATA_IMAGES_DIR,
        template.name,
      );
    if (dataPath !== NO_FILE_IDENTITY) {
      /**
       The old name's identity, absent when nothing stands there.
       */
      const dataIdentity = await identityIfPresent(dataPath,);
      if (dataIdentity !== NO_FILE_IDENTITY)
        identities.add(dataIdentity,);
    }
    if (identities.size === 0)
      return;
    /**
     Machines whose disks name any copy of this template.
     */
    const holders = [...identities].flatMap(function machinesOf(known,) {
      return named.get(known,) ?? [];
    },);
    if (holders.length > 0) {
      rl.info(`kept ${template.path}, because the disks of ${[...new Set(holders,)].join(', ',)} are overlays on it`,);
      return;
    }
    await rm(
      template.path,
      { force: true, },
    );
    await rm(
      devToolsReleasesSidecarPath(template.path,),
      { force: true, },
    );
    await rm(
      templateBakeRecordPathOf(template.path,),
      { force: true, },
    );
    rl.info(`removed the old template ${template.path}: no machine's disk names it`,);
    if (dataPath !== NO_FILE_IDENTITY) {
      await rm(
        dataPath,
        { force: true, },
      );
    }
  },),);
}

/**
 A file's identity when it stands there, or none when nothing does.

 @param path - the file

 @returns the identity as `device:inode`, or {@link NO_FILE_IDENTITY} when no
 entry stands there

 @example
 ```ts
 const identity = await identityIfPresent('/cache/template-ubuntu.qcow2');
 ```
 */
async function identityIfPresent(path: string,): Promise<string | typeof NO_FILE_IDENTITY> {
  try {
    return await fileIdentityOf(path,);
  }
  catch (error) {
    if (hasErrorCode({
      code: 'ENOENT',
      error,
    },))
      return NO_FILE_IDENTITY;
    if (hasErrorCode({
      code: 'ENOTDIR',
      error,
    },))
      return NO_FILE_IDENTITY;
    throw error;
  }
}

//endregion Removal
