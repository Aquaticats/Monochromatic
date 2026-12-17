import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  DATA_IMAGES_DIR,
  IMAGES_DIR,
} from './config.ts';
import {
  refreshImage,
  refreshVirtioWin,
} from './image.ts';
import { moveImagesIntoTheCacheFolder, } from './move-images-into-the-cache-folder.ts';
import {
  IMAGES,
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
 already there working. Builds templates for all images in the registry, even
 those that were never previously used.
 
 For Linux images, re-downloads cloud images and re-bakes templates with
 qemu-guest-agent. For Windows images, re-downloads the evaluation ISO
 and virtio-win ISO, then performs a full unattended reinstall.
 
 Use this command to:
 - Refresh Windows evaluation ISOs before they expire (180-day limit)
 - Pick up new cloud image releases for Linux distros
 - Rebuild templates after a virtio-win driver update
 
 @throws Error when any download or template creation fails, leaving any
 previously cached files whole
 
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
  const imageEntries = Object.entries(IMAGES,);
  for (const [name, spec,] of imageEntries) {
    rl.info(`refreshing cached base image for ${name}: ${spec.fileName}`,);
    // oxlint-disable-next-line no-await-in-loop -- images refresh sequentially to avoid resource contention
    await refreshImage(spec,);
    rl.info(`rebuilding template for ${name}...`,);
    // oxlint-disable-next-line no-await-in-loop -- templates must build sequentially to avoid resource contention
    await refreshTemplate(spec,);
    rl.info(`template for ${name} rebuilt successfully`,);
  }

  rl.info(`all ${String(imageEntries.length,)} templates updated successfully`,);
}
