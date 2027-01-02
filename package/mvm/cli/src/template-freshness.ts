/**
 Whether a cached template still matches the base image and bake recipe it was
 made from, and whether a plain Windows template has aged into its renewal
 window.

 An update that renews only what changed asks these functions before deciding to
 keep a template or bake another.

 @module
 */

import { basename, } from 'node:path';

import {
  devToolsDigestOfTemplateName,
  newestFixedImageTemplate,
  NO_DEV_TOOLS_DIGEST,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import {
  localDevToolsImageNeedsNightlyRenewal,
} from './local-dev-tools-image-age.ts';
import { plainTemplateBakeRecipeDigest, } from './plain-template-recipe.ts';
import type {
  FixedImageSpec,
  LinuxImageSpec,
} from './registry.ts';
import {
  NO_TEMPLATE_BAKE_RECORD,
  type TemplateBakeRecord,
  readTemplateBakeRecord,
  templateBakedAtMs,
} from './template-bake-record.ts';
import { windowsEvaluationTemplateIsDue, } from './windows-evaluation-expiry.ts';

//region Shapes

/**
 Whether a template is current, absent, or stale.

 @example
 ```ts
 const state: TemplateFreshnessState = 'current';
 ```
 */
export type TemplateFreshnessState = 'current' | 'missing' | 'stale';

/**
 What checking one image's newest template found.

 @example
 ```ts
 const answer: TemplateFreshness = { record: NO_TEMPLATE_BAKE_RECORD, state: 'missing' };
 ```
 */
export type TemplateFreshness = {
  /**
   The bake record read beside the template, or {@link NO_TEMPLATE_BAKE_RECORD}
   when it had none.
   */
  readonly record: TemplateBakeRecord | typeof NO_TEMPLATE_BAKE_RECORD;
  /**
   Whether the newest template is current, missing or stale.
   */
  readonly state: TemplateFreshnessState;
  /**
   Path of the newest template, when one stands.
   */
  readonly templatePath?: string;
};

//endregion Shapes

//region Checks

/**
 Whether a template's record matches one base image digest and bake recipe.

 @param record - bake record beside the template

 @param baseImageDigest - digest of the base image bytes now cached

 @param bakeRecipeDigest - digest of the way the template is baked

 @returns whether both digests match the record
 */
function recordMatches({
  bakeRecipeDigest,
  baseImageDigest,
  record,
}: {
  readonly bakeRecipeDigest: string;
  readonly baseImageDigest: string;
  readonly record: TemplateBakeRecord;
},): boolean {
  return (record.baseImageDigest === baseImageDigest)
    && (record.bakeRecipeDigest === bakeRecipeDigest);
}

/**
 Whether a plain image's newest template is current for the cached base image and
 its plain bake recipe, treating an aged Windows evaluation template as stale.

 A template with no bake record is adopted as current when its base image was not
 downloaded during this update, because nothing shows that the template's base
 image changed; the caller writes its record so a later change is noticed.

 @param spec - plain image specification

 @param baseImageDigest - digest of the base image bytes now cached

 @param baseImageDownloaded - whether this update downloaded a replacement base image

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns the freshness answer with the newest template path when one stands

 @example
 ```ts
 const freshness = await plainTemplateFreshness({ baseImageDownloaded: false, spec: IMAGES.alpine, baseImageDigest: digest, nowMs: Date.now() });
 ```
 */
export async function plainTemplateFreshness({
  baseImageDigest,
  baseImageDownloaded,
  nowMs,
  spec,
}: {
  readonly baseImageDigest: string;
  readonly baseImageDownloaded: boolean;
  readonly nowMs: number;
  readonly spec: FixedImageSpec;
},): Promise<TemplateFreshness> {
  /**
   Path of the newest template standing for this image.
   */
  const templatePath = await newestFixedImageTemplate(spec,);
  if (templatePath === NO_FIXED_IMAGE_TEMPLATE)
    return {
      record: NO_TEMPLATE_BAKE_RECORD,
      state: 'missing',
    };
  /**
   Record written beside that template, when one is there.
   */
  const record = await readTemplateBakeRecord(templatePath,);
  if ((record === NO_TEMPLATE_BAKE_RECORD)
    ? baseImageDownloaded
    : (!recordMatches({
      bakeRecipeDigest: plainTemplateBakeRecipeDigest(spec,),
      baseImageDigest,
      record,
    },)))
    return {
      record,
      state: 'stale',
      templatePath,
    };
  if ((spec.osFamily === 'windows')
    && (windowsEvaluationTemplateIsDue({
      bakedAtMs: await templateBakedAtMs({
        record,
        templatePath,
      },),
      nowMs,
    },)))
    return {
      record,
      state: 'stale',
      templatePath,
    };
  return {
    record,
    state: 'current',
    templatePath,
  };
}

/**
 Whether the Linux dev-tools image's newest template is current for the cached
 base image and the recipe digest its name carries.

 A template with no bake record whose name carries the current recipe digest is
 adopted as current when its base image was not downloaded during this update.

 @param spec - dev-tools Linux image specification

 @param baseImageDigest - digest of the base image bytes now cached

 @param baseImageDownloaded - whether this update downloaded a replacement base image

 @param recipeDigest - digest of the dev-tools recipe the lock names

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns the freshness answer with the newest template path when one stands

 @example
 ```ts
 const freshness = await devToolsLinuxTemplateFreshness({ baseImageDownloaded: false, spec, baseImageDigest: digest, nowMs: Date.now(), recipeDigest });
 ```
 */
export async function devToolsLinuxTemplateFreshness({
  baseImageDigest,
  baseImageDownloaded,
  nowMs = Date.now(),
  recipeDigest,
  spec,
}: {
  readonly baseImageDigest: string;
  readonly baseImageDownloaded: boolean;
  readonly nowMs?: number;
  readonly recipeDigest: string;
  readonly spec: LinuxImageSpec;
},): Promise<TemplateFreshness> {
  /**
   Path of the newest dev-tools template standing for this image.
   */
  const templatePath = await newestFixedImageTemplate(spec,);
  if (templatePath === NO_FIXED_IMAGE_TEMPLATE)
    return {
      record: NO_TEMPLATE_BAKE_RECORD,
      state: 'missing',
    };
  /**
   Digest the newest template's name carries.
   */
  const nameDigest = devToolsDigestOfTemplateName({
    name: basename(templatePath,),
    spec,
  },);
  /**
   Record written beside that template, when one is there.
   */
  const record = await readTemplateBakeRecord(templatePath,);
  if ((nameDigest === NO_DEV_TOOLS_DIGEST)
    || (nameDigest !== recipeDigest)
    || ((record === NO_TEMPLATE_BAKE_RECORD)
      ? baseImageDownloaded
      : (!recordMatches({
        bakeRecipeDigest: recipeDigest,
        baseImageDigest,
        record,
      },))))
    return {
      record,
      state: 'stale',
      templatePath,
    };
  /**
   Moment the newest dev-tools template was baked.
   */
  const bakedAtMs = await templateBakedAtMs({
    record,
    templatePath,
  },);
  if (localDevToolsImageNeedsNightlyRenewal({
    madeAtMs: bakedAtMs,
    nowMs,
  },))
    return {
      record,
      state: 'stale',
      templatePath,
    };
  return {
    record,
    state: 'current',
    templatePath,
  };
}

//endregion Checks
