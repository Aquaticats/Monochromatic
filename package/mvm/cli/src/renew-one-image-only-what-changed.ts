/**
 Renewing one registry image only when something about it changed: the publisher
 offers other bytes for its base image, the plain way it is baked changed, its
 dev-tools recipe digest changed, or a Windows evaluation template reached the
 age at which it is renewed.

 @module
 */

import {
  devToolsImageChoiceOf,
  isDevToolsImage,
} from './dev-tools-image.ts';
import {
  newestFixedImageTemplate,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import { plainTemplateBakeRecipeDigest, } from './plain-template-recipe.ts';
import type {
  FixedImageSpec,
  LinuxImageSpec,
  WindowsImageSpec,
} from './registry.ts';
import {
  cachedBaseOf,
  type ImageRenewalOutcome,
  type InfoLogger,
  keepTemplate,
  NO_IMAGE_RENEWAL,
} from './renew-image-only-what-changed-steps.ts';
import {
  devToolsLinuxTemplateFreshness,
  plainTemplateFreshness,
} from './template-freshness.ts';
import { refreshTemplate, } from './template.ts';
import { refreshWindowsDevToolsTemplate, } from './windows-dev-tools-template.ts';
import { plainWindowsSpecOf, } from './windows-dev-tools-template-definition.ts';

//region One image of each kind

/**
 Renews the Windows dev-tools layer only when its recipe digest changed, never
 installing Windows again for a tool release.

 @param name - registry name of the layer image

 @param spec - layer image specification

 @param rl - logger to report through

 @param outcomes - this update's shared base image outcomes

 @param nowMs - current clock reading, in milliseconds since the Unix epoch
 */
async function renewWindowsDevToolsLayer({
  name,
  nowMs,
  outcomes,
  rl,
  spec,
}: {
  readonly name: string;
  readonly nowMs: number;
  readonly outcomes: Map<string, Promise<ImageRenewalOutcome>>;
  readonly rl: InfoLogger;
  readonly spec: WindowsImageSpec;
},): Promise<void> {
  /**
   Plain Windows specification the layer stands on.
   */
  const plainSpec = plainWindowsSpecOf({ spec, },);
  if ((await newestFixedImageTemplate(plainSpec,)) === NO_FIXED_IMAGE_TEMPLATE) {
    rl.info(`${name}: no plain Windows template stands to build the layer on, so none is baked`,);
    return;
  }
  /**
   Publisher check and renewal of the evaluation ISO the plain template is installed from.
   */
  const renewal = await cachedBaseOf({
    name,
    outcomes,
    rl,
    spec: plainSpec,
  },);
  if (renewal === NO_IMAGE_RENEWAL)
    return;
  /**
   Digest of the base image bytes now cached.
   */
  const { hex: baseImageDigest, } = renewal.digest;
  /**
   Whether the plain template still matches its base image, bake recipe and age.
   */
  const freshness = await plainTemplateFreshness({
    baseImageDigest,
    baseImageDownloaded: renewal.downloaded,
    nowMs,
    spec: plainSpec,
  },);
  /**
   Bake recipe digest of the plain Windows template.
   */
  const bakeRecipeDigest = plainTemplateBakeRecipeDigest(plainSpec,);
  if ((freshness.state === 'current') && (freshness.templatePath !== undefined)) {
    await keepTemplate({
      bakeRecipeDigest,
      baseImageDigest,
      name,
      record: freshness.record,
      rl,
      templatePath: freshness.templatePath,
    },);
  }
  else if (freshness.state === 'stale') {
    rl.info(`${name}: plain Windows template is stale or reached its renewal age, renewing it`,);
    await refreshTemplate({
      nowMs,
      spec: plainSpec,
    },);
  }
  /**
   Path of the kept or newly baked dev-tools layer template.
   */
  const templatePath = await refreshWindowsDevToolsTemplate({ spec, },);
  rl.info(`${name}: dev-tools template is ${templatePath}`,);
}

/**
 Renews a plain image's base image and template only when the publisher offers
 other bytes or the way it is baked changed, and renews an aged Windows
 evaluation template.

 @param name - registry name of the image

 @param spec - plain image specification

 @param rl - logger to report through

 @param outcomes - this update's shared base image outcomes

 @param nowMs - current clock reading, in milliseconds since the Unix epoch
 */
async function renewPlainImage({
  name,
  nowMs,
  outcomes,
  rl,
  spec,
}: {
  readonly name: string;
  readonly nowMs: number;
  readonly outcomes: Map<string, Promise<ImageRenewalOutcome>>;
  readonly rl: InfoLogger;
  readonly spec: FixedImageSpec;
},): Promise<void> {
  if ((spec.osFamily === 'windows')
    && ((await newestFixedImageTemplate(spec,)) === NO_FIXED_IMAGE_TEMPLATE)) {
    rl.info(`${name}: no plain Windows template stands, so none is installed`,);
    return;
  }
  /**
   Publisher check and renewal of the cached base image.
   */
  const renewal = await cachedBaseOf({
    name,
    outcomes,
    rl,
    spec,
  },);
  if (renewal === NO_IMAGE_RENEWAL)
    return;
  /**
   Digest of the base image bytes now cached.
   */
  const { hex: baseImageDigest, } = renewal.digest;
  /**
   Whether the newest template still matches the base image and bake recipe.
   */
  const freshness = await plainTemplateFreshness({
    baseImageDigest,
    baseImageDownloaded: renewal.downloaded,
    nowMs,
    spec,
  },);
  /**
   Bake recipe digest of a plain template.
   */
  const bakeRecipeDigest = plainTemplateBakeRecipeDigest(spec,);
  if ((freshness.state === 'current') && (freshness.templatePath !== undefined)) {
    await keepTemplate({
      bakeRecipeDigest,
      baseImageDigest,
      name,
      record: freshness.record,
      rl,
      templatePath: freshness.templatePath,
    },);
    return;
  }
  rl.info(
    (freshness.state === 'missing')
      ? `${name}: no template stands, baking one`
      : `${name}: template is stale, baking a replacement`,
  );
  /**
   Path of the newly baked template.
   */
  const templatePath = await refreshTemplate({
    nowMs,
    spec,
  },);
  rl.info(`${name}: template renewed at ${templatePath}`,);
}

/**
 Renews the Linux dev-tools image: the base image only when the publisher offers
 other bytes, and the template only when its base image or recipe digest
 changed.

 @param name - registry name of the image

 @param spec - Linux dev-tools specification

 @param rl - logger to report through

 @param outcomes - this update's shared base image outcomes

 @param nowMs - current clock reading, in milliseconds since the Unix epoch
 */
async function renewLinuxDevTools({
  name,
  nowMs,
  outcomes,
  rl,
  spec,
}: {
  readonly name: string;
  readonly nowMs: number;
  readonly outcomes: Map<string, Promise<ImageRenewalOutcome>>;
  readonly rl: InfoLogger;
  readonly spec: LinuxImageSpec;
},): Promise<void> {
  /**
   Publisher check and renewal of the cached base image.
   */
  const renewal = await cachedBaseOf({
    name,
    outcomes,
    rl,
    spec,
  },);
  if (renewal === NO_IMAGE_RENEWAL)
    return;
  /**
   Digest of the base image bytes now cached.
   */
  const { hex: baseImageDigest, } = renewal.digest;
  /**
   Whether the lock names a dev-tools recipe or the plain fallback applies.
   */
  const choice = await devToolsImageChoiceOf({ spec, },);
  if (choice.kind === 'plain') {
    /**
     Whether the plain fallback template still matches its base image.
     */
    const freshness = await plainTemplateFreshness({
      baseImageDigest,
      baseImageDownloaded: renewal.downloaded,
      nowMs,
      spec: choice.spec,
    },);
    /**
     Bake recipe digest of the plain fallback template.
     */
    const bakeRecipeDigest = plainTemplateBakeRecipeDigest(choice.spec,);
    if ((freshness.state === 'current') && (freshness.templatePath !== undefined)) {
      await keepTemplate({
        bakeRecipeDigest,
        baseImageDigest,
        name,
        record: freshness.record,
        rl,
        templatePath: freshness.templatePath,
      },);
      return;
    }
    /**
     Path of the newly baked plain fallback template.
     */
    const templatePath = await refreshTemplate({
      nowMs,
      spec,
    },);
    rl.info(`${name}: template renewed at ${templatePath}`,);
    return;
  }
  /**
   Digest of the dev-tools recipe the lock names.
   */
  const { digest: recipeDigest, } = choice.recipe;
  /**
   Whether the newest dev-tools template still matches its base image and recipe digest.
   */
  const freshness = await devToolsLinuxTemplateFreshness({
    baseImageDigest,
    baseImageDownloaded: renewal.downloaded,
    nowMs,
    recipeDigest,
    spec,
  },);
  if ((freshness.state === 'current') && (freshness.templatePath !== undefined)) {
    await keepTemplate({
      bakeRecipeDigest: recipeDigest,
      baseImageDigest,
      name,
      record: freshness.record,
      rl,
      templatePath: freshness.templatePath,
    },);
    return;
  }
  rl.info(`${name}: template is ${freshness.state === 'missing' ? 'missing' : 'stale'}, baking a replacement`,);
  /**
   Path of the newly baked dev-tools template, forced past the same-digest check
   when only its base image changed.
   */
  const templatePath = await refreshTemplate({
    force: true,
    nowMs,
    spec,
  },);
  rl.info(`${name}: template renewed at ${templatePath}`,);
}

//endregion One image of each kind

//region The entry point

/**
 Renews one registry image only when what it is made from changed.

 A dev-tools layer renews from its recipe digest; a Linux dev-tools image or a
 plain image renews from its base image and bake recipe; a Windows evaluation
 template also renews once its age reaches the evaluation renewal window.

 @param name - registry name of the image

 @param spec - image specification

 @param rl - logger to report through

 @param outcomes - this update's shared base image outcomes

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @example
 ```ts
 await renewOneImageOnlyWhatChanged({ name: 'alpine', spec: IMAGES.alpine, rl, outcomes });
 ```
 */
export async function renewOneImageOnlyWhatChanged({
  name,
  nowMs = Date.now(),
  outcomes,
  rl,
  spec,
}: {
  readonly name: string;
  readonly nowMs?: number;
  readonly outcomes: Map<string, Promise<ImageRenewalOutcome>>;
  readonly rl: InfoLogger;
  readonly spec: FixedImageSpec;
},): Promise<void> {
  if ((spec.osFamily === 'windows') && (spec.devToolsLayer === true)) {
    await renewWindowsDevToolsLayer({
      name,
      nowMs,
      outcomes,
      rl,
      spec,
    },);
    return;
  }
  if ((spec.osFamily === 'linux') && isDevToolsImage(spec,)) {
    await renewLinuxDevTools({
      name,
      nowMs,
      outcomes,
      rl,
      spec,
    },);
    return;
  }
  await renewPlainImage({
    name,
    nowMs,
    outcomes,
    rl,
    spec,
  },);
}

//endregion The entry point
