/**
 Beam image reporting.

 Beam manages VM images server-side, so there is nothing to download or bake
 locally. `update` reads the workspace's machine listing to confirm the `beam`
 command answers, and reports that images are Beam's own.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { readBeamPriceList, } from '../price-lists/beam-price-list.ts';
import { throwWhenExpiredImagesStayed, } from '../stored-cloud-images/expired-images-that-stayed.ts';
import { listBeamMachines, } from './machine-presence.ts';
import { BEAM_PRICE_REGION, } from './size.ts';
import {
  readBeamTemplatesAt,
  type ExpiredTemplateRemovalFailure,
} from './stored-image-store.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Removes the expired stored dev-tools templates, says how many went and stayed,
 and answers what is left undone.

 @param rl - logger the numbers go to

 @returns the templates that stayed, and why the listing failed when it did

 @example
 ```ts
 const undone = await removeExpiredStoredTemplates({ rl, },);
 ```
 */
async function removeExpiredStoredTemplates({ rl, }: {
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<{
  readonly failures: readonly ExpiredTemplateRemovalFailure[];
  readonly listingFailure?: string;
}> {
  try {
    /**
     Stored templates after the expired ones the listing meets were removed.
     */
    const stored = await readBeamTemplatesAt({
      nowMs: Date.now(),
      rl,
    },);
    rl.info(
      `stored dev-tools templates: ${String(stored.fresh
        .length,)} fresh, ${String(stored.removed
          .length,)} expired removed, ${String(stored.failures
            .length,)} expired could not be removed`,
    );
    return { failures: stored.failures, };
  }
  catch (error: unknown) {
    /**
     Reason the listing failed.
     */
    const listingFailure = caughtValueText(error,);
    rl.info(`the stored dev-tools templates could not be listed, so no expired template was removed: ${listingFailure}`,);
    return {
      failures: [],
      listingFailure,
    };
  }
}

/**
 Confirms the `beam` command answers and reports that Beam manages images
 server-side.
 
 Unlike the libvirt backend, there is no local image cache or template build.
 
 @throws Error when the `beam` command cannot be run or its listing fails

 @throws {@link ExpiredImagesStayedError} After everything else, when an expired stored template stands or may stand
 
 @example
 ```ts
 await beamUpdate();
 ```
 */
export async function beamUpdate(): Promise<void> {
  /**
   Logger scoped to this report so output is namespaced.
   */
  const rl = tagged({
    tag: beamUpdate.name,
    l,
  },);
  /**
   The machines the workspace lists, read to confirm the command answers.
   */
  const machines = await listBeamMachines();
  /**
   Beam's published tier price list read from its dated copy or pricing page.
   */
  const prices = await readBeamPriceList();
  rl.info(
    `Beam manages images server-side; ${String(machines.length,)} mvm-owned machines listed, nothing to build locally.`,
  );
  rl.info(
    (prices.status === 'unavailable')
      ? `Beam price list could not be read (${prices.reason ?? 'unknown reason'}); a create names that fallback and uses spot, shared, performance order`
      : `Beam price list read on ${prices.readOn ?? 'an unrecorded date'}${(prices.status === 'stale') ? ` (stale: ${prices.reason ?? 'refresh failed'})` : ''}; every create line names that date, region ${BEAM_PRICE_REGION} and its hourly figure excluding tax.`,
  );
  throwWhenExpiredImagesStayed({
    backend: 'beam',
    ...await removeExpiredStoredTemplates({ rl, },),
    what: 'dev-tools templates',
  },);
}
