/**
 The Linux and Windows templates mvm keeps in the images folder: one dated file
 per bake, with an undated file an earlier mvm baked counting as the oldest.

 An update writes a new dated template and removes older ones through
 `fixed-image-template-removal.ts`, so a running guest keeps its backing file
 while a new guest gets the newest template.

 @module
 */

import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { compareBy, } from '@monochromatic-dev/compare-by-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { hasErrorCode, } from '@monochromatic-dev/type-guard-core/ts';

import { IMAGES_DIR, } from './config.ts';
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
  if ((digest === undefined) || (!isLowerHexOfLength({
    length: DEV_TOOLS_DIGEST_NAME_LENGTH,
    text: digest,
  })))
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
export const NO_DEV_TOOLS_DIGEST: unique symbol = Symbol('a template name carries no dev-tools recipe digest',);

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
  if ((!hasDevTools) && (name === spec.templateFileName))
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
    || (!isLowerHexOfLength({
      length: DEV_TOOLS_DIGEST_NAME_LENGTH,
      text: digestPart,
    })))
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
 Reads whether one installed template is dated.

 @param template - template to read

 @returns one for a dated template and zero for an undated one
 */
function templateDatedRank(template: InstalledFixedImageTemplate,): number {
  return Number(template.dated,);
}

/**
 Reads one installed template's file name.

 @param template - template to read

 @returns its file name
 */
function templateName(template: InstalledFixedImageTemplate,): string {
  return template.name;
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
  return templates.toSorted(compareBy<InstalledFixedImageTemplate>({
    keys: [
      {
        select: templateDatedRank,
        direction: 'descending',
      },
      {
        select: templateName,
        direction: 'descending',
        strings: 'code-unit',
      },
    ],
    label: 'newestFirst',
  },),);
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
