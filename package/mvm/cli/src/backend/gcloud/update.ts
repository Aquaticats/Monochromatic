/**
 Google Cloud image and rate reporting.

 Compute Engine manages images server-side, so there is nothing to download or
 bake locally. `update` validates the `gcloud` credential and project by a
 read-only listing, reads the current public image name for the default image
 family when the command answers, and reports the pinned price table's read date
 and that nothing is built locally.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { readGcloudPriceList, } from '../price-lists/gcloud-price-list.ts';
import {
  GCLOUD_DEFAULT_IMAGE_FAMILY,
  GCLOUD_DEFAULT_IMAGE_PROJECT,
  LIST_TIMEOUT_MS,
} from './config.ts';
import {
  gcloudPriceListClause,
  gcloudPriceListInfoOf,
} from './price-rows.ts';
import { listGcloudMachines, } from './machine-presence.ts';
import { readGcloudStoredImagesAt, } from './stored-image-store.ts';
import { isRecord, } from './record-fields.ts';
import { parseGcloudJson, } from './records.ts';
import {
  resolveGcloudProject,
  runGcloud,
} from './runner.ts';
import { resolveGcloudZones, } from './zones.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Current image

/**
 Reads the current public image name for the default Ubuntu family, or says why
 the read did not answer.

 @returns the image name when gcloud answered, or a clause saying why it did not

 @example
 ```ts
 const current = await currentDefaultImage();
 ```
 */
async function currentDefaultImage(): Promise<string> {
  /**
   What the image describe command answered.
   */
  const answer = await runGcloud({
    args: [
      'compute',
      'images',
      'describe-from-family',
      GCLOUD_DEFAULT_IMAGE_FAMILY,
      `--project=${GCLOUD_DEFAULT_IMAGE_PROJECT}`,
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  try {
    /**
     Parsed image record.
     */
    const record = parseGcloudJson({
      answer,
      what: 'images describe-from-family',
    },);
    if (isRecord(record,) && ((typeof record.name) === 'string')
      && (record.name !== ''))
      return record.name;
    return 'the image answer printed no name';
  }
  catch (error: unknown) {
    return `the current image name could not be read: ${caughtValueText(error,)}`;
  }
}

//endregion Current image

//region Update

/**
 Confirms the `gcloud` credential and project answer by a read-only listing, and
 reports the current default image and the pinned rate table's read date.

 @throws Error when the `gcloud` command cannot be run, the project cannot be
 resolved, or the listing fails

 @example
 ```ts
 await gcloudUpdate();
 ```
 */
export async function gcloudUpdate(): Promise<void> {
  /**
   Logger scoped to this report so output is namespaced.
   */
  const rl = tagged({
    tag: gcloudUpdate.name,
    l,
  },);
  /**
   The project the read-only listing runs in.
   */
  const project = await resolveGcloudProject();
  /**
   Ordered zones searched by the read-only listing.
   */
  const zones = await resolveGcloudZones({ project, },);
  /**
   Read-only listing that confirms the credential and project answer.
   */
  const machines = await listGcloudMachines({
    project,
    zones,
  },);
  /**
   Current default image name, or why it could not be read.
   */
  const imageName = await currentDefaultImage();
  rl.info(
    `Google Cloud manages images server-side; ${String(machines.length,)} mvm-owned machines listed in project ${project.shortForm}, nothing to build locally.`,
  );
  rl.info(
    `current image for ${GCLOUD_DEFAULT_IMAGE_FAMILY} in ${GCLOUD_DEFAULT_IMAGE_PROJECT}: ${imageName}`,
  );
  /**
   Time this update ages stored dev-tools images at.
   */
  const nowMs = Date.now();
  try {
    /**
     Stored images after the expired ones the listing meets were removed.
     */
    const stored = await readGcloudStoredImagesAt({
      nowMs,
      project,
      rl,
    },);
    rl.info(
      `stored dev-tools images: ${String(stored.fresh
        .length,)} fresh, ${String(stored.removed
          .length,)} expired removed${(stored.failures
            .length
            === 0) ? '' : `, ${String(stored.failures
              .length,)} expired could not be removed`}`,
    );
  }
  catch (error: unknown) {
    rl.info(`the stored dev-tools images could not be listed, so no expired image was removed: ${caughtValueText(error,)}`,);
  }
  /**
   Google Cloud's own price list read at this update's choice.
   */
  const prices = await readGcloudPriceList();
  rl.info(
    `${gcloudPriceListClause(gcloudPriceListInfoOf(prices,),)}; every create line names that list's read date, its region and its hourly figure excluding tax.`,
  );
}

//endregion Update
