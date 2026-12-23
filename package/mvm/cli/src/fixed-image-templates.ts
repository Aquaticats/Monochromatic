/**
 The Linux and Windows templates mvm keeps in the images folder: one dated file
 per bake, with an undated file an earlier mvm baked counting as the oldest, and
 the removal of old ones no guest's disk names.

 An update writes a new dated template and removes older ones only when no disk
 under the machines folder names them, so a running guest keeps its backing file
 while a new guest gets the newest template. A disk that cannot be read keeps
 every old template.

 @module
 */

import {
  readdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import {
  DATA_IMAGES_DIR,
  IMAGES_DIR,
  VMS_DIR,
} from './config.ts';
import {
  DISKS_UNREADABLE,
  fileIdentityOf,
  machinesByBackingFile,
} from './machine-disks-and-their-backing-files.ts';
import { devToolsReleasesSidecarPath, } from './dev-tools-template-releases.ts';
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
 Ending of every template file mvm bakes.
 */
const TEMPLATE_EXTENSION = '.qcow2';

/**
 Returned when no template of a fixed image is in the images folder.
 */
export const NO_FIXED_IMAGE_TEMPLATE: unique symbol = Symbol('a fixed image with no template in the images folder',);

/**
 Returned when no file stands at a path.
 */
const NO_FILE_IDENTITY: unique symbol = Symbol('a path with no file standing at it',);

/**
 One template of a fixed image that is in the images folder.
 */
export type InstalledFixedImageTemplate = {
  /**
   Whether the name carries a bake date; an undated template is the one an
   earlier mvm wrote.
   */
  readonly dated: boolean;
  /**
   The file's name inside the images folder.
   */
  readonly name: string;
  /**
   The file's absolute path.
   */
  readonly path: string;
};

//region Names and listing

/**
 Start of every dated template name of one image, such as `template-ubuntu-`.

 @param spec - the image

 @returns the prefix a dated template name begins with

 @example
 ```ts
 datedTemplatePrefixOf(IMAGES.ubuntu); // 'template-ubuntu-'
 ```
 */
function datedTemplatePrefixOf(spec: FixedImageSpec,): string {
  /**
   The undated name, which a dated name extends.
   */
  const { templateFileName, } = spec;
  /**
   The undated name without its extension.
   */
  const stem = templateFileName.slice(
    0,
    -TEMPLATE_EXTENSION.length,
  );
  return `${stem}-`;
}

/**
 The name a dated template baked at a moment carries, sortable by name.

 @param spec - the image

 @param when - the bake's clock reading

 @returns the template's file name

 @example
 ```ts
 datedTemplateFileName({ spec: IMAGES.ubuntu, when: new Date('2026-12-19T04:09:54.123Z'), digest: 'a'.repeat(32) });
 // => 'template-ubuntu-2026-12-19T04-09-54.123Z-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.qcow2'
 ```
 */
export function datedTemplateFileName({
  digest,
  spec,
  when,
}: {
  readonly digest?: string;
  readonly spec: FixedImageSpec;
  readonly when: Date;
},): string {
  /**
   Whether this image's templates carry a recipe digest.
   */
  const hasDevTools = (spec.osFamily === 'linux') && (spec.devTools === true);
  if (!hasDevTools)
    return `${datedTemplatePrefixOf(spec,)}${bakeStampOf(when,)}${TEMPLATE_EXTENSION}`;
  if ((digest === undefined) || (!isLowerHexOfLength({ length: DEV_TOOLS_DIGEST_NAME_LENGTH, text: digest, })))
    throw new Error(`a dev-tools template of ${spec.templateFileName} needs its 32-character lower-case hexadecimal digest`,);
  return `${datedTemplatePrefixOf(spec,)}${bakeStampOf(when,)}-${digest}${TEMPLATE_EXTENSION}`;
}

/**
 Hexadecimal characters of a dev-tools recipe digest a template name carries.
 */
const DEV_TOOLS_DIGEST_NAME_LENGTH = 32;

/**
 Returned when a template name carries no dev-tools recipe digest.
 */
export const NO_DEV_TOOLS_DIGEST: unique symbol = Symbol('NO_DEV_TOOLS_DIGEST',);

/**
 Whether text is exactly lower-case hexadecimal digits of one length.

 @param text - text to inspect

 @param length - required character count

 @returns whether every character is a lower-case hex digit and the length matches

 @example
 ```ts
 isLowerHexOfLength({ length: 32, text: 'a'.repeat(32) }); // true
 ```
 */
function isLowerHexOfLength({
  length,
  text,
}: {
  readonly length: number;
  readonly text: string;
},): boolean {
  if (text.length !== length)
    return false;
  for (const character of text) {
    if (!(((character >= '0') && (character <= '9')) || ((character >= 'a') && (character <= 'f'))))
      return false;
  }
  return true;
}

/**
 A clock reading as a dated template name carries it: the ISO time with the
 colons of its clock written as dashes, which a file name may hold everywhere.

 @param when - the bake's clock reading

 @returns the stamp

 @example
 ```ts
 bakeStampOf(new Date('2026-12-19T04:09:54.123Z')); // => '2026-12-19T04-09-54.123Z'
 ```
 */
function bakeStampOf(when: Date,): string {
  return when.toISOString()
    .replaceAll(
    ':',
    '-',
    );
}

/**
 Whether a text is exactly a stamp `bakeStampOf` writes, so a file a person named
 `template-ubuntu-mine.qcow2` is never read as one of mvm's templates and never
 removed.

 @param stamp - the text between a dated name's prefix and its extension

 @returns whether it is a bake stamp

 @example
 ```ts
 isBakeStamp('2026-12-19T04-09-54.123Z'); // => true
 isBakeStamp('mine'); // => false
 ```
 */
function isBakeStamp(stamp: string,): boolean {
  /**
   The stamp's day and its clock, split at the one `T` an ISO time has.
   */
  const [day = '', clock = '', ...rest] = stamp.split('T',);
  if (rest.length > 0)
    return false;
  /**
   The moment the stamp would name, with its clock's colons put back.
   */
  const moment = new Date(`${day}T${clock.replaceAll(
    '-',
    ':',
  )}`,);
  return (!Number.isNaN(moment.getTime(),)) && (bakeStampOf(moment,) === stamp);
}

/**
 Whether a name in the images folder is a template of this image, dated or undated.

 @param name - an entry name in the images folder

 @param spec - the image

 @returns whether the name is one of this image's templates

 @example
 ```ts
 isFixedImageTemplateName({ name: 'template-ubuntu-2026-12-19T04-09-54.123Z.qcow2', spec: IMAGES.ubuntu }); // true
 ```
 */
function isFixedImageTemplateName({
  name,
  spec,
}: {
  readonly name: string;
  readonly spec: FixedImageSpec;
},): boolean {
  /**
   Whether this image's templates carry a recipe digest.
   */
  const hasDevTools = (spec.osFamily === 'linux') && (spec.devTools === true);
  if (!hasDevTools && (name === spec.templateFileName))
    return true;
  /**
   Prefix every dated template name of this image begins with.
   */
  const prefix = datedTemplatePrefixOf(spec,);
  if (!(name.startsWith(prefix,) && name.endsWith(TEMPLATE_EXTENSION,)))
    return false;
  /**
   Text between the prefix and the extension.
   */
  const middle = name.slice(
    prefix.length,
    -TEMPLATE_EXTENSION.length,
  );
  if (!hasDevTools)
    return isBakeStamp(middle,);
  if (middle.length <= (DEV_TOOLS_DIGEST_NAME_LENGTH + 1))
    return false;
  /**
   Digest suffix after the last dash.
   */
  const digestPart = middle.slice(-DEV_TOOLS_DIGEST_NAME_LENGTH,);
  if ((middle.at(-(DEV_TOOLS_DIGEST_NAME_LENGTH + 1),) !== '-')
    || (!isLowerHexOfLength({ length: DEV_TOOLS_DIGEST_NAME_LENGTH, text: digestPart, })))
    return false;
  return isBakeStamp(middle.slice(
    0,
    -(DEV_TOOLS_DIGEST_NAME_LENGTH + 1),
  ),);
}

/**
 The dev-tools recipe digest a template name carries, or none for another image
 or a name without one.

 @param name - an entry name in the images folder

 @param spec - the image

 @returns the 32-character digest, or {@link NO_DEV_TOOLS_DIGEST}

 @example
 ```ts
 devToolsDigestOfTemplateName({ name: 'template-ubuntu-2026-12-19T04-09-54.123Z-aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.qcow2', spec: IMAGES.ubuntu });
 ```
 */
export function devToolsDigestOfTemplateName({
  name,
  spec,
}: {
  readonly name: string;
  readonly spec: FixedImageSpec;
},): string | typeof NO_DEV_TOOLS_DIGEST {
  if (!((spec.osFamily === 'linux') && (spec.devTools === true)))
    return NO_DEV_TOOLS_DIGEST;
  if (!isFixedImageTemplateName({
    name,
    spec,
  },))
    return NO_DEV_TOOLS_DIGEST;
  return name.slice(
    -TEMPLATE_EXTENSION.length - DEV_TOOLS_DIGEST_NAME_LENGTH,
    -TEMPLATE_EXTENSION.length,
  );
}

/**
 Every name in the images folder, or none when the folder does not exist yet.

 @returns the entry names

 @example
 ```ts
 const names = await namesInImagesFolder();
 ```
 */
async function namesInImagesFolder(): Promise<readonly string[]> {
  try {
    return await readdir(IMAGES_DIR,);
  }
  catch (error) {
    if (hasErrorCode({
      code: 'ENOENT',
      error,
    },)) {
      tagged({
        tag: namesInImagesFolder.name,
        l,
      },)
        .debug(`no images folder yet: ${String(error,)}`,);
      return [];
    }
    throw error;
  }
}

/**
 The templates of one image that are in the images folder, newest first, with
 any undated template last.

 @param spec - the image

 @returns the installed templates, newest first

 @example
 ```ts
 const templates = await installedFixedImageTemplates(IMAGES.ubuntu);
 ```
 */
export async function installedFixedImageTemplates(spec: FixedImageSpec,): Promise<readonly InstalledFixedImageTemplate[]> {
  /**
   The templates standing in the images folder.
   */
  const templates = (await namesInImagesFolder())
    .filter(function isTemplateOfImage(name,) {
      return isFixedImageTemplateName({
        name,
        spec,
      },);
    },)
    .map(function describeTemplate(name,): InstalledFixedImageTemplate {
      return {
        dated: ((spec.osFamily === 'linux') && (spec.devTools === true))
          ? true
          : name !== spec.templateFileName,
        name,
        path: join(
          IMAGES_DIR,
          name,
        ),
      };
    },);
  return templates.toSorted(function newestFirst(
    a,
    b,
  ) {
    if (a.dated !== b.dated)
      return a.dated ? -1 : 1;
    if (a.name === b.name)
      return 0;
    return (a.name > b.name) ? -1 : 1;
  },);
}

/**
 The newest template of one image that is in the images folder, or none when no
 template of it is here.

 @param spec - the image

 @returns the newest template's path, or {@link NO_FIXED_IMAGE_TEMPLATE}

 @example
 ```ts
 const templatePath = await newestFixedImageTemplate(IMAGES.ubuntu);
 ```
 */
export async function newestFixedImageTemplate(spec: FixedImageSpec,): Promise<string | typeof NO_FIXED_IMAGE_TEMPLATE> {
  /**
   The newest template, absent when none is here.
   */
  const [newest,] = await installedFixedImageTemplates(spec,);
  if (newest === undefined)
    return NO_FIXED_IMAGE_TEMPLATE;
  return newest.path;
}

/**
 The path a new dated template of one image takes, never one already in the
 images folder.

 @param now - the clock reading the name starts from; a later millisecond is used
 when another template already has that name

 @param spec - the image

 @returns the absent path a bake writes

 @example
 ```ts
 const templatePath = await newDatedTemplatePath({ spec: IMAGES.ubuntu });
 ```
 */
export async function newDatedTemplatePath({
  digest,
  now = new Date(),
  spec,
}: {
  readonly digest?: string;
  readonly now?: Date;
  readonly spec: FixedImageSpec;
},): Promise<string> {
  /**
   Names already in the images folder, so a bake never shares an existing name.
   */
  const taken = new Set(await namesInImagesFolder(),);
  return (function firstFreeTemplatePath(): string {
    /**
     Milliseconds from the clock reading until an unused name is found.
     */
    let milliseconds = now.getTime();
    for (;;) {
      /**
       Candidate file name.
       */
      const name = datedTemplateFileName({
        ...(digest === undefined ? {} : { digest, }),
        spec,
        when: new Date(milliseconds,),
      },);
      if (!taken.has(name,)) {
        return join(
          IMAGES_DIR,
          name,
        );
      }
      milliseconds += 1;
    }
  })();
}

//endregion Names and listing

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
