import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  DATA_IMAGES_DIR,
  IMAGES_DIR,
  VMS_DIR,
} from './config.ts';
import {
  refreshImage,
  refreshVirtioWin,
} from './image.ts';
import {
  DISKS_UNREADABLE,
  machinesBackedBy,
} from './machine-disks-and-their-backing-files.ts';
import { moveImagesIntoTheCacheFolder, } from './move-images-into-the-cache-folder.ts';
import { installedReactosTemplates, } from './reactos-image-files.ts';
import { reactosTemplateForCreate, } from './reactos-templates.ts';
import {
  type FixedImageSpec,
  IMAGES,
  type ImageSpec,
  REACTOS_IMAGE,
  type ReactosImageSpec,
  VIRTIO_WIN_FILENAME,
} from './registry.ts';
import { refreshTemplate, } from './template.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Updates all template images unconditionally by downloading each replacement
 base image beside the cached one and rebuilding each template beside the
 cached template, replacing each file only when it is whole. A failed or
 interrupted update therefore leaves the cached images and templates that were
 already there working. Builds templates for every fixed image in the registry,
 even those that were never previously used; the ReactOS template is renewed
 last, and only when one is already here (`renewReactosIfInstalled`).

 A template a guest's disk is an overlay on is kept, because replacing it would
 change the data under that guest: the update renews everything else and then
 throws {@link TemplatesKeptForGuestsError} naming the guests. A disk under the
 machines folder that cannot be read keeps every template the same way.
 
 For Linux images, re-downloads cloud images and re-bakes templates with
 qemu-guest-agent. For Windows images, re-downloads the evaluation ISO
 and virtio-win ISO, then performs a full unattended reinstall.
 
 Use this command to:
 - Refresh Windows evaluation ISOs before they expire (180-day limit)
 - Pick up new cloud image releases for Linux distros
 - Rebuild templates after a virtio-win driver update
 
 @throws Error when any download or template creation fails, leaving any
 previously cached files whole; a ReactOS failure is thrown after every other
 image is renewed

 @throws TemplatesKeptForGuestsError when a template was kept for a guest that uses it
 
 @example
 ```ts
 await update();
 ```
 */
export async function update(): Promise<void> {
  /**
   Logger scoped to this update call so each per-image step is namespaced.
   */
  const rl = tagged({
    tag: update.name,
    l,
  },);

  rl.info('updating all template images unconditionally',);

  // Before any replacement: an image an earlier mvm left in the data folder has
  // to be in the cache folder first, so its old working template is the file
  // refreshed here and its old data path keeps leading to the replacement.
  await moveImagesIntoTheCacheFolder({
    cacheImagesFolder: IMAGES_DIR,
    dataImagesFolder: DATA_IMAGES_DIR,
  },);

  rl.info(`refreshing cached virtio-win ISO: ${VIRTIO_WIN_FILENAME}`,);
  await refreshVirtioWin();

  /**
   Materialised registry entries; iterated serially below and counted for the final summary.
   */
  // Rebuild all templates sequentially (each may spawn a VM that occupies shared resources)
  const fixedEntries = Object.entries(IMAGES,)
    .filter(isFixedEntry,);
  /**
   Why each template a guest's disk may still be using was kept, in order.
   */
  const kept: string[] = [];
  for (const [name, spec,] of fixedEntries) {
    rl.info(`refreshing cached base image for ${name}: ${spec.fileName}`,);
    // oxlint-disable-next-line no-await-in-loop -- images refresh sequentially to avoid resource contention
    await refreshImage(spec,);
    /**
     Why this template must stay, when a guest's disk may be using it.
     */
    // oxlint-disable-next-line no-await-in-loop -- each template is checked just before it would be replaced
    const reason = await whyTemplateStays(spec,);
    if (reason !== TEMPLATE_FREE) {
      rl.info(reason,);
      kept.push(reason,);
      continue;
    }
    rl.info(`rebuilding template for ${name}...`,);
    // oxlint-disable-next-line no-await-in-loop -- templates must build sequentially to avoid resource contention
    await refreshTemplate(spec,);
    rl.info(`template for ${name} rebuilt successfully`,);
  }

  rl.info(`${String(fixedEntries.length - kept.length,)} of ${String(fixedEntries.length,)} fixed-image templates updated`,);
  await renewReactosIfInstalled(REACTOS_IMAGE,);
  if (kept.length > 0)
    throw new TemplatesKeptForGuestsError({ reasons: kept, },);
}

/**
 Thrown by an update that renewed everything it could but kept one or more
 templates a guest's disk may still be using.
 */
export class TemplatesKeptForGuestsError extends Error {
  /**
   @param reasons - one sentence per kept template, naming its guests
   */
  constructor({ reasons, }: { readonly reasons: readonly string[]; },) {
    super(`mvm update renewed everything else and kept ${String(reasons.length,)} template${(reasons.length === 1) ? '' : 's'}: ${reasons.join('; ',)}`,);
    this.name = 'TemplatesKeptForGuestsError';
  }
}

/**
 Returned when no guest's disk uses a template, so it may be replaced.
 */
const TEMPLATE_FREE: unique symbol = Symbol('a template no guest disk uses',);

/**
 Why a template must not be replaced now: a create's guest is a qcow2 overlay on
 its template, so replacing the template changes the data under the guest.

 @param spec - the image whose template would be rebuilt

 @returns the sentence naming the guests and what to do, or {@link TEMPLATE_FREE}

 @example
 ```ts
 const reason = await whyTemplateStays(IMAGES.ubuntu);
 ```
 */
async function whyTemplateStays(spec: FixedImageSpec,): Promise<string | typeof TEMPLATE_FREE> {
  /**
   The guests whose disks are overlays on the template.
   */
  const holders = await machinesBackedBy(join(
    IMAGES_DIR,
    spec.templateFileName,
  ),);
  if (holders === DISKS_UNREADABLE) {
    return `kept ${spec.templateFileName}, because a disk under ${VMS_DIR} could not be read to tell whether it is an overlay on it; make that disk readable, or destroy its machine, and run mvm update again`;
  }
  if (holders.length === 0)
    return TEMPLATE_FREE;
  return `kept ${spec.templateFileName}, because the disks of ${holders.join(', ',)} are overlays on it and replacing it would change the data under them; destroy ${(holders.length === 1) ? 'that guest' : 'those guests'} (mvm --backend libvirt destroy ${holders.join(' ',)}) and run mvm update again`;
}

/**
 Whether a registry entry is an image with one fixed file to download.

 @param entry - a registry name and its image

 @returns whether the image is not ReactOS

 @example
 ```ts
 Object.entries(IMAGES).filter(isFixedEntry);
 ```
 */
function isFixedEntry(entry: readonly [
  string,
  ImageSpec,
],): entry is [
  string,
  FixedImageSpec,
] {
  return entry[1]
    .osFamily
    !== 'reactos';
}

/**
 Renews the ReactOS template last, and only on a machine that already has one,
 so a person who never made a ReactOS guest is not handed a ReactOS install or
 its failures.

 It renews the way a create does: the newest build of `master` is baked when its
 template is not here, the build before it is tried when it fails, and a build
 list that cannot be read keeps the template here and is no failure.

 @param spec - the ReactOS image

 @throws Error when both of the newest builds failed; every other image is already renewed

 @example
 ```ts
 await renewReactosIfInstalled(REACTOS_IMAGE);
 ```
 */
async function renewReactosIfInstalled(spec: ReactosImageSpec,): Promise<void> {
  /**
   Logger scoped to this step.
   */
  const rl = tagged({
    tag: renewReactosIfInstalled.name,
    l,
  },);
  if ((await installedReactosTemplates(spec,)).length === 0) {
    rl.info('no ReactOS template is on this machine, so none is made',);
    return;
  }
  /**
   What the renewal used, and what it says about it.
   */
  const choice = await reactosTemplateForCreate({ spec, },);
  for (const note of choice.notes) {
    rl.info(note,);
  }
  rl.info(`the ReactOS template is ${choice.templatePath}`,);
}
