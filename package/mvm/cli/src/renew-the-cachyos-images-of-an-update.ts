/**
 What `mvm --backend libvirt update` renews of CachyOS: the base image and the
 templates of this computer's x86-64 level that already stand, so that nobody
 who never asked for CachyOS gets its download or its bake.

 CachyOS has no entry in the registry's fixed images, because which image
 applies is only known at run time.

 @module
 */

import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { CACHYOS_IMAGE_NAME, } from './cachyos-image-name.ts';
import {
  CACHYOS_DEV_TOOLS_IMAGES,
  cachyosPlainImageForHost,
} from './cachyos-server-edition.ts';
import { IMAGES_DIR, } from './config.ts';
import { devToolsImageChoiceOf, } from './dev-tools-image.ts';
import { installedFixedImageTemplates, } from './fixed-image-templates.ts';
import { refreshImage, } from './image.ts';
import { pathExists, } from './path-exists.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from './plain-cachyos-image-name.ts';
import type { LinuxImageSpec, } from './registry.ts';
import {
  cachedBaseOf,
  type ImageRenewalOutcome,
} from './renew-image-only-what-changed-steps.ts';
import { renewOneImageOnlyWhatChanged, } from './renew-one-image-only-what-changed.ts';
import { refreshTemplate, } from './template.ts';

/**
 Logger root of this module.
 */
const l = tagged({ tag: 'mvm', },);

//region Shapes

/**
 A name a create knows a CachyOS image by.

 @example
 ```ts
 const name: CachyosImageName = 'cachyos-plain';
 ```
 */
export type CachyosImageName = typeof CACHYOS_IMAGE_NAME | typeof PLAIN_CACHYOS_IMAGE_NAME;

/**
 Logger the renewal reports through.
 */
type RenewalLogger = {
  readonly info: (message: string,) => void;
  readonly warn: (message: string,) => void;
};

/**
 One part of the CachyOS renewal that failed, with what it threw.
 */
type FailedRenewal = {
  readonly cause: unknown;
  readonly what: string;
};

//endregion Shapes

//region Failures

/**
 The failure of an update in which part of CachyOS could not be renewed. Its
 message names every such part and why.
 */
export class CachyosRenewalError extends Error {
  /**
   @param failures - every renewal that failed, in the order they ran
   */
  constructor(failures: readonly FailedRenewal[],) {
    super(
      failures
        .map(function sentence({
          cause,
          what,
        },) {
          return `renewing the ${what} failed: ${caughtValueText(cause,)}`;
        },)
        .join('\n',),
      {
        cause: new AggregateError(
          failures.map(function thrown({ cause, },) {
            return cause;
          },),
          'the CachyOS renewals of this update that failed',
        ),
      },
    );
    this.name = 'CachyosRenewalError';
  }
}

/**
 Runs one part of the renewal, so that its failure keeps no later part from its
 turn.

 @param renew - the part to run

 @param rl - logger to report through

 @param what - name of the part in the report

 @returns the failure, or nothing when the part succeeded
 */
async function failuresOf({
  renew,
  rl,
  what,
}: {
  readonly renew: () => Promise<unknown>;
  readonly rl: RenewalLogger;
  readonly what: string;
},): Promise<readonly FailedRenewal[]> {
  try {
    await renew();
    return [];
  }
  catch (error: unknown) {
    rl.warn(`renewing the ${what} failed, and every other image still has its turn: ${caughtValueText(error,)}`,);
    return [{
      cause: error,
      what,
    },];
  }
}

//endregion Failures

//region Renewal

/**
 Renews the dev-tools template that stands, only when a lock names its recipe:
 without one a renewal would bake the plain template, which nobody here asked
 for.

 @param onlyWhatChanged - whether to bake only when the base image or the recipe changed

 @param outcomes - this update's base image outcomes

 @param rl - logger to report through

 @param spec - dev-tools image of this computer's level
 */
async function renewBakedTemplate({
  nowMs,
  onlyWhatChanged,
  outcomes,
  rl,
  spec,
}: {
  readonly nowMs: number;
  readonly onlyWhatChanged: boolean;
  readonly outcomes: Map<string, Promise<ImageRenewalOutcome>>;
  readonly rl: RenewalLogger;
  readonly spec: LinuxImageSpec;
},): Promise<void> {
  if ((await devToolsImageChoiceOf({ spec, },)).kind === 'plain') {
    rl.info(`${CACHYOS_IMAGE_NAME}: no chromapm.lock.json was found, so its template stays as it is`,);
    return;
  }
  if (onlyWhatChanged) {
    await renewOneImageOnlyWhatChanged({
      name: CACHYOS_IMAGE_NAME,
      nowMs,
      outcomes,
      rl,
      spec,
    },);
    return;
  }
  await refreshTemplate({
    nowMs,
    spec,
  },);
}

/**
 Renews the CachyOS base image and the templates of this computer's x86-64 level
 that stand. A computer holding neither a template nor the base image gets
 nothing, and one holding only the plain template gets no dev-tools bake.

 @param arch - host architecture in `process.arch` spelling; defaults to this process's

 @param names - CachyOS images this update renews

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @param onlyWhatChanged - whether to renew only what changed

 @throws {@link CachyosRenewalError} after the plain and the dev-tools template
 each had their turn, when a renewal failed

 @example
 ```ts
 await renewTheCachyosImagesOfAnUpdate({ names: ['cachyos', 'cachyos-plain'], onlyWhatChanged: true });
 ```
 */
export async function renewTheCachyosImagesOfAnUpdate({
  arch = process.arch,
  names,
  nowMs = Date.now(),
  onlyWhatChanged,
}: {
  readonly arch?: string;
  readonly names: readonly CachyosImageName[];
  readonly nowMs?: number;
  readonly onlyWhatChanged: boolean;
},): Promise<void> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: renewTheCachyosImagesOfAnUpdate.name,
    l,
  },);
  if (names.length === 0) {
    rl.info('this update names no CachyOS image, so CachyOS is left as it is',);
    return;
  }
  if (arch !== 'x64') {
    rl.info(`CachyOS publishes Server Edition images for x86-64 only, so this "${arch}" computer has none to renew`,);
    return;
  }
  /**
   Level of this computer's processor and its plain image.
   */
  const {
    level,
    spec: plainSpec,
  } = await cachyosPlainImageForHost({ arch, },);
  /**
   Dev-tools image of the same level.
   */
  const bakedSpec = CACHYOS_DEV_TOOLS_IMAGES[level];
  /**
   What of CachyOS is on this computer.
   */
  const [plainTemplates, bakedTemplates, hasBaseImage,] = await Promise.all([
    installedFixedImageTemplates(plainSpec,),
    installedFixedImageTemplates(bakedSpec,),
    pathExists(join(
      IMAGES_DIR,
      plainSpec.fileName,
    ),),
  ],);
  /**
   Whether neither a base image nor a template of CachyOS is here.
   */
  const nothingStands = (!hasBaseImage)
    && (plainTemplates.length === 0)
    && (bakedTemplates.length === 0);
  if (nothingStands) {
    rl.info('no CachyOS template or base image is on this machine, so none is made',);
    return;
  }
  /**
   Base image outcome the two templates share, so CachyOS is asked once.
   */
  const outcomes = new Map<string, Promise<ImageRenewalOutcome>>();
  /**
   Failure of the base image renewal, which both templates are baked from.
   */
  const baseFailures = await failuresOf({
    renew: async function renewBaseImage() {
      if (onlyWhatChanged) {
        await cachedBaseOf({
          name: PLAIN_CACHYOS_IMAGE_NAME,
          outcomes,
          rl,
          spec: plainSpec,
        },);
        return;
      }
      await refreshImage(plainSpec,);
    },
    rl,
    what: 'CachyOS base image',
  },);
  if (baseFailures.length > 0)
    throw new CachyosRenewalError(baseFailures,);
  /**
   Failure of the plain template, when one stands.
   */
  const plainFailures = (names.includes(PLAIN_CACHYOS_IMAGE_NAME,) && (plainTemplates.length > 0))
    ? await failuresOf({
      renew: async function renewPlainTemplate() {
        if (onlyWhatChanged) {
          await renewOneImageOnlyWhatChanged({
            name: PLAIN_CACHYOS_IMAGE_NAME,
            nowMs,
            outcomes,
            rl,
            spec: plainSpec,
          },);
          return;
        }
        await refreshTemplate({
          nowMs,
          spec: plainSpec,
        },);
      },
      rl,
      what: `${PLAIN_CACHYOS_IMAGE_NAME} template`,
    },)
    : [];
  /**
   Failure of the dev-tools template, when one stands.
   */
  const bakedFailures = (names.includes(CACHYOS_IMAGE_NAME,) && (bakedTemplates.length > 0))
    ? await failuresOf({
      renew: async function renewDevToolsTemplate() {
        await renewBakedTemplate({
          nowMs,
          onlyWhatChanged,
          outcomes,
          rl,
          spec: bakedSpec,
        },);
      },
      rl,
      what: `${CACHYOS_IMAGE_NAME} template`,
    },)
    : [];
  /**
   Every template renewal that failed.
   */
  const failures = [
    ...plainFailures,
    ...bakedFailures,
  ];
  if (failures.length > 0)
    throw new CachyosRenewalError(failures,);
}

//endregion Renewal
