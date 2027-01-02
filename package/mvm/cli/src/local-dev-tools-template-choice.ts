/**
 Which standing dev-tools templates a create or the nightly update may use: a
 template older than a day is refused by a create, reported beside the plain
 template it falls back to, and renewed by the update.

 @module
 */

import type { FixedImageSpec, } from './registry.ts';
import {
  devToolsDigestOfTemplateName,
  type InstalledFixedImageTemplate,
} from './fixed-image-templates.ts';
import {
  localDevToolsImageIsTooOld,
} from './local-dev-tools-image-age.ts';
import {
  readTemplateBakeRecord,
  templateBakedAtMs,
} from './template-bake-record.ts';

//region Shapes

/**
 Standing dev-tools templates fresh enough for a create, with the recipe digest
 each name carries, and the newest template too old for one.

 @example
 ```ts
 const choice = await freshDevToolsTemplates({ nowMs: Date.now(), spec: IMAGES.ubuntu, templates });
 ```
 */
export type FreshDevToolsTemplates = {
  /**
   Fresh templates, newest first, each with the digest its name carries.
   */
  readonly images: readonly {
    readonly digest: string;
    readonly path: string;
  }[];
  /**
   Newest standing template older than a day, present when one stands.
   */
  readonly expiredTemplatePath?: string;
};

//endregion Shapes

//region Choice

/**
 Whether one standing dev-tools template is older than a day.

 @param templatePath - template file whose age is judged

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns whether a create must leave the template alone and the update renew it

 @example
 ```ts
 await devToolsTemplateIsTooOld({ nowMs: Date.now(), templatePath: '/cache/template.qcow2' });
 ```
 */
export async function devToolsTemplateIsTooOld({
  nowMs,
  templatePath,
}: {
  readonly nowMs: number;
  readonly templatePath: string;
},): Promise<boolean> {
  /**
   Record written beside the template, when one is there.
   */
  const record = await readTemplateBakeRecord(templatePath,);
  /**
   Moment the template was baked.
   */
  const madeAtMs = await templateBakedAtMs({
    record,
    templatePath,
  },);
  return localDevToolsImageIsTooOld({
    madeAtMs,
    nowMs,
  },);
}

/**
 Splits the standing templates of one dev-tools image into those fresh enough
 for a create and the newest one older than a day.

 @param templates - standing templates, newest first

 @param spec - dev-tools image specification

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns the fresh templates with the digest each name carries and the expired one

 @example
 ```ts
 const { expiredTemplatePath, images } = await freshDevToolsTemplates({ nowMs: Date.now(), spec, templates });
 ```
 */
export async function freshDevToolsTemplates({
  nowMs,
  spec,
  templates,
}: {
  readonly nowMs: number;
  readonly spec: FixedImageSpec;
  readonly templates: readonly InstalledFixedImageTemplate[];
},): Promise<FreshDevToolsTemplates> {
  /**
   Fresh templates with the digest each name carries.
   */
  const images: {
    readonly digest: string;
    readonly path: string;
  }[] = [];
  /**
   Newest standing template older than a day, present when one stands.
   */
  const expired: string[] = [];
  for (const template of templates) {
    /**
     Recipe digest the template's name carries.
     */
    const digest = devToolsDigestOfTemplateName({
      name: template.name,
      spec,
    },);
    if ((typeof digest) !== 'string')
      continue;
    /**
     Whether this standing template is older than a day.
     */
    // oxlint-disable-next-line no-await-in-loop -- one standing template at a time
    const tooOld = await devToolsTemplateIsTooOld({
      nowMs,
      templatePath: template.path,
    },);
    if (tooOld) {
      expired.push(template.path,);
      continue;
    }
    images.push({
      digest,
      path: template.path,
    },);
  }
  /**
   Newest standing template older than a day, absent when none is
   */
  const [expiredTemplatePath,] = expired;
  return {
    images,
    ...((expiredTemplatePath === undefined) ? {} : { expiredTemplatePath, }),
  };
}

//endregion Choice
