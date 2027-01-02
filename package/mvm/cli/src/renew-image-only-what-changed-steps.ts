/**
 Shared steps of renewing one registry image only when what it is made from
 changed: checking one base image against its publisher once per update, leaving
 it as it is with one logged line when the publisher cannot be reached, and
 adopting an unchanged template with a bake record.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  type ImageRenewal,
  renewImageIfChanged,
} from './image.ts';
import type { FixedImageSpec, } from './registry.ts';
import {
  NO_TEMPLATE_BAKE_RECORD,
  type TemplateBakeRecord,
  TEMPLATE_BAKE_RECORD_VERSION,
  templateBakedAtMs,
  writeTemplateBakeRecord,
} from './template-bake-record.ts';

//region Shapes

/**
 Logger the renewal reports through.
 */
export type InfoLogger = { readonly info: (message: string,) => void; };

/**
 Outcome of checking one cached base image with its publisher.
 */
export type ImageRenewalOutcome = ImageRenewal | typeof NO_IMAGE_RENEWAL;

//endregion Shapes

//region Constants

/**
 Returned when the publisher check leaves the cached image bytes as they were.
 */
export const NO_IMAGE_RENEWAL: unique symbol = Symbol(
  'publisher could not be reached, so cached image bytes stay as they were',
);

//endregion Constants

//region Shared steps

/**
 Error text flattened to one line, so one failed image takes one line in a
 journal or an error message.

 @param error - caught value

 @returns its text with whitespace runs collapsed

 @example
 ```ts
 oneLineOf(new Error('a\nb')); // 'a b'
 ```
 */
export function oneLineOf(error: unknown,): string {
  return caughtValueText(error,)
    .replaceAll(
    '\n',
    ' ',
    )
    .replaceAll(
    '\r',
    ' ',
    )
    .replaceAll(
    '\t',
    ' ',
    )
    .replaceAll(
    '\f',
    ' ',
    )
    .replaceAll(
    '\v',
    ' ',
    )
    .trim()
    .split(' ',)
    .filter(function nonEmpty(part,) {
      return part.length > 0;
    },)
    .join(' ',);
}

/**
 Checks one base image, turning an unreachable publisher into one logged line
 and no change.

 @param name - registry name of the image

 @param spec - image specification

 @param rl - logger to report through

 @returns the renewal, or {@link NO_IMAGE_RENEWAL} when the publisher failed
 */
async function renewOrLeaveImage({
  name,
  rl,
  spec,
}: {
  readonly name: string;
  readonly rl: InfoLogger;
  readonly spec: FixedImageSpec;
},): Promise<ImageRenewalOutcome> {
  try {
    return await renewImageIfChanged(spec,);
  }
  catch (error: unknown) {
    rl.info(`leaving ${name} as it is because its publisher could not be reached: ${oneLineOf(error,)}`,);
    return NO_IMAGE_RENEWAL;
  }
}

/**
 Checks one base image against its publisher, leaving the image and its
 templates as they are with one line when the publisher cannot be reached. A
 cached image two registry entries share is checked once per update, so a
 replacement this run downloaded is reported as downloaded to both entries.

 @param name - registry name of the image

 @param spec - image specification

 @param rl - logger to report through

 @param outcomes - this update's base image outcomes, keyed by cached file

 @returns what the check found, or {@link NO_IMAGE_RENEWAL} when the publisher
 could not be reached

 @example
 ```ts
 const renewal = await cachedBaseOf({ name: 'alpine', spec: IMAGES.alpine, rl, outcomes });
 ```
 */
export async function cachedBaseOf({
  name,
  outcomes,
  rl,
  spec,
}: {
  readonly name: string;
  readonly outcomes: Map<string, Promise<ImageRenewalOutcome>>;
  readonly rl: InfoLogger;
  readonly spec: FixedImageSpec;
},): Promise<ImageRenewalOutcome> {
  /**
   Key naming the cached base file and its publisher, so two registry entries
   sharing one image share one check.
   */
  const key = `${spec.fileName}\u0000${spec.url}`;
  /**
   The shared check, started when this is the first entry to ask.
   */
  const pending = outcomes.get(key,);
  if (pending !== undefined)
    return await pending;
  /**
   Check started for this image, shared with later entries that use its file.
   */
  const started = renewOrLeaveImage({
    name,
    rl,
    spec,
  },);
  outcomes.set(
    key,
    started,
  );
  return await started;
}

/**
 Writes the bake record of a template kept because its base image and bake
 recipe already matched, so a later change is noticed.

 @param templatePath - template being kept

 @param baseImageDigest - digest of the base image bytes now cached

 @param bakeRecipeDigest - digest of the way the template is baked

 @param record - record already beside the template, or
 {@link NO_TEMPLATE_BAKE_RECORD} when it had none

 @param rl - logger to report through

 @param name - registry name of the image

 @example
 ```ts
 await keepTemplate({ bakeRecipeDigest, baseImageDigest, name: 'alpine', record, rl, templatePath });
 ```
 */
export async function keepTemplate({
  bakeRecipeDigest,
  baseImageDigest,
  name,
  record,
  rl,
  templatePath,
}: {
  readonly bakeRecipeDigest: string;
  readonly baseImageDigest: string;
  readonly name: string;
  readonly record: TemplateBakeRecord | typeof NO_TEMPLATE_BAKE_RECORD;
  readonly rl: InfoLogger;
  readonly templatePath: string;
},): Promise<void> {
  if (record === NO_TEMPLATE_BAKE_RECORD) {
    /**
     Moment the existing template was baked, read from its name or its file time.
     */
    const bakedAt = await templateBakedAtMs({
      record,
      templatePath,
    },);
    await writeTemplateBakeRecord({
      record: {
        bakeRecipeDigest,
        bakedAt: new Date(bakedAt,).toISOString(),
        baseImageDigest,
        version: TEMPLATE_BAKE_RECORD_VERSION,
      },
      templatePath,
    },);
  }
  rl.info(`${name} is unchanged: keeping template ${templatePath}`,);
}

//endregion Shared steps
