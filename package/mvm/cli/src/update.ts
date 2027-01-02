import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { CACHYOS_IMAGE_NAME, } from './cachyos-image-name.ts';
import {
  DATA_IMAGES_DIR,
  IMAGES_DIR,
} from './config.ts';
import {
  refreshImage,
  refreshVirtioWin,
} from './image.ts';
import { moveImagesIntoTheCacheFolder, } from './move-images-into-the-cache-folder.ts';
import { PLAIN_CACHYOS_IMAGE_NAME, } from './plain-cachyos-image-name.ts';
import { installedReactosTemplates, } from './reactos-image-files.ts';
import { reactosTemplateForCreate, } from './reactos-templates.ts';
import {
  type FixedImageSpec,
  IMAGES,
  type ImageSpec,
  REACTOS_IMAGE,
  type ReactosImageSpec,
  VIRTIO_WIN_FILENAME,
  WINDOWS_PLAIN_IMAGES,
} from './registry.ts';
import {
  type CachyosImageName,
  renewTheCachyosImagesOfAnUpdate,
} from './renew-the-cachyos-images-of-an-update.ts';
import { oneLineOf, } from './renew-image-only-what-changed-steps.ts';
import { refreshTemplate, } from './template.ts';
import { updateEntriesOnlyWhatChanged, } from './update-only-what-changed.ts';
import { refreshWindowsDevToolsTemplate, } from './windows-dev-tools-template.ts';

export * from './plain-template-recipe.ts';
export * from './renew-the-cachyos-images-of-an-update.ts';
export * from './template-bake-record.ts';
export * from './template-freshness.ts';
export * from './windows-evaluation-expiry.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Lines of a caught failure, one for each image that failed.

 @param error - caught value

 @returns the failure's message lines

 @example
 ```ts
 failureLinesOf(new Error('a\nb')); // ['a', 'b']
 ```
 */
function failureLinesOf(error: unknown,): readonly string[] {
  return caughtValueText(error,)
    .split('\n',);
}

/**
 Environment variable naming the registry images an update renews, separated
 by commas: a test hook so a live run can renew one image without downloading
 every other image's installer.
 */
const UPDATE_ONLY_IMAGES_ENV = 'MVM_TEST_UPDATE_ONLY_IMAGES';

/**
 A registry name and its fixed image.
 */
type FixedImageEntry = readonly [
  string,
  FixedImageSpec,
];

/**
 Options of one `mvm update` run.

 @example
 ```ts
 const options: UpdateOptions = { onlyWhatChanged: true };
 ```
 */
export type UpdateOptions = {
  /**
   Renew only what changed: a base image only when its publisher offers other
   bytes, a template only when its base image or bake recipe changed, and an aged
   Windows evaluation template; false or absent downloads every image again and
   rebakes every template, except a dev-tools template that already carries the
   recipe digest.
   */
  readonly onlyWhatChanged?: boolean;
};

/**
 Renews the Podman dev-tools image when the registry entries this update renews
 include the Ubuntu image it is built from, as every update did before the
 `--only-what-changed` flag existed.

 @param selectedEntries - fixed-image entries this update renews

 @param rl - logger to report through

 @throws Error when the lock cannot be read, listing fails, or a build fails
 */
async function renewPodmanDevToolsIfUbuntuSelected({
  rl,
  selectedEntries,
}: {
  readonly rl: { readonly info: (message: string,) => void; };
  readonly selectedEntries: readonly FixedImageEntry[];
},): Promise<void> {
  if (!selectedEntries.some(function isUbuntu([name,],) {
    return name === 'ubuntu';
  },))
    return;
  /**
   Podman dev-tools image update, loaded only when the Ubuntu image is renewed.
   */
  const { updatePodmanDevToolsImage, } = await import('./backend/podman/default-image.ts');
  /**
   Current Podman dev-tools image reference, baked when its digest changed.
   */
  const podmanImage = await updatePodmanDevToolsImage();
  rl.info(`podman dev-tools image is ${podmanImage}`,);
}

/**
 Updates all template images by downloading each replacement base image beside
 the cached one and baking each template under a new dated name beside the cached
 ones, publishing each file only when it is whole. With `onlyWhatChanged`, a base
 image is downloaded only when its publisher offers other bytes and a template is
 baked only when its base image or bake recipe changed, or a Windows evaluation
 template aged into its renewal window; without it every image is downloaded again
 and every template rebaked, except a dev-tools template that already carries
 the current recipe digest.
 A failed or interrupted update therefore leaves the cached images and templates
 that were already there working. Builds templates for every fixed image in the
 registry, even those that were never previously used; the ReactOS template is
 renewed last, and only when one is already here (`renewReactosIfInstalled`).

 CachyOS is renewed first, and only what of it already stands
 (`renew-the-cachyos-images-of-an-update.ts`); its failure is held until every
 other image had its turn.

 Old templates of an image are removed once no guest's disk names them as its
 backing file; a template a guest's disk names is kept without error, so an
 update always renews the image. A disk under the machines folder that cannot be
 read keeps every old template.
 
 For Linux images, re-downloads cloud images and re-bakes templates with
 qemu-guest-agent. For Windows images, re-downloads the evaluation ISO
 and virtio-win ISO, then performs a full unattended reinstall.
 
 Use this command to:
 - Refresh Windows evaluation ISOs before they expire (180-day limit)
 - Pick up new cloud image releases for Linux distros
 - Rebuild templates after a virtio-win driver update
 
 Both updates that renew the Ubuntu dev-tools recipe also renew the Podman
 dev-tools image when its digest changed, and a lock makes them take turns so
 two never build one Podman image at the same time.
 
 @param onlyWhatChanged - whether to renew only what changed, false or absent to
 renew all
 
 @throws Error when any download or template creation fails, leaving any
 previously cached files whole; every other image still gets its turn and the
 error names each failed image on a line of its own
 
 @example
 ```ts
 await update();
 await update({ onlyWhatChanged: true });
 ```
 */
export async function update({ onlyWhatChanged = false, }: UpdateOptions = {},): Promise<void> {
  /**
   Logger scoped to this update call so each per-image step is namespaced.
   */
  const rl = tagged({
    tag: update.name,
    l,
  },);

  rl.info(
    onlyWhatChanged
      ? 'updating template images only where their source changed'
      : 'updating all template images unconditionally',
  );

  // Before any replacement: an image an earlier mvm left in the data folder has
  // to be in the cache folder first, so its old working template is the file
  // refreshed here and its old data path keeps leading to the replacement.
  await moveImagesIntoTheCacheFolder({
    cacheImagesFolder: IMAGES_DIR,
    dataImagesFolder: DATA_IMAGES_DIR,
  },);

  /**
   Failure lines of every image that failed, one per line of the error thrown
   after every image had its turn.
   */
  const failures: string[] = [];
  try {
    await renewTheCachyosImagesOfAnUpdate({
      names: cachyosImagesToRenew(),
      onlyWhatChanged,
    },);
  }
  catch (error: unknown) {
    failures.push(...failureLinesOf(error,),);
  }
  try {
    await renewRegistryImages({
      onlyWhatChanged,
      rl,
    },);
  }
  catch (error: unknown) {
    failures.push(...failureLinesOf(error,),);
  }
  if (failures.length > 0)
    throw new Error(failures.join('\n',),);
}

/**
 Renews every image the registry holds, the Podman dev-tools image built from
 one of them, and the ReactOS template.

 @param onlyWhatChanged - whether to renew only what changed

 @param rl - logger of the update

 @throws Error when a download, a build or a template creation fails
 */
async function renewRegistryImages({
  onlyWhatChanged,
  rl,
}: {
  readonly onlyWhatChanged: boolean;
  readonly rl: { readonly info: (message: string,) => void; };
},): Promise<void> {
  /**
   Materialised registry entries; iterated serially below and counted for the final summary.
   */
  // Rebuild all templates sequentially (each may spawn a VM that occupies shared resources)
  const fixedEntries = Object.entries(IMAGES,)
    .filter(isFixedEntry,);
  /**
   The entries this run renews: every fixed image, or those the test hook names.
   An update that renews only what changed also covers the plain Windows images
   and renews plain templates before the dev-tools layers built over them.
   */
  const selectedEntries = onlyWhatChanged
    ? entriesToRenew(entriesForOnlyWhatChanged(fixedEntries,),)
    : entriesToRenew(fixedEntries,);
  /**
   Failure lines of the images that failed, one for each image.
   */
  const failures: string[] = [];
  if (onlyWhatChanged) {
    try {
      await updateEntriesOnlyWhatChanged({
        entries: selectedEntries,
        rl,
      },);
    }
    catch (error: unknown) {
      failures.push(...failureLinesOf(error,),);
    }
    try {
      await renewPodmanDevToolsIfUbuntuSelected({
        rl,
        selectedEntries,
      },);
    }
    catch (error: unknown) {
      failures.push(...failureLinesOf(error,),);
    }
    try {
      await renewReactosIfInstalled(REACTOS_IMAGE,);
    }
    catch (error: unknown) {
      failures.push(`renewing the ReactOS template failed: ${oneLineOf(caughtValueText(error,))}`,);
    }
    if (failures.length > 0)
      throw new Error(failures.join('\n',),);
    return;
  }
  /**
   Whether any selected image is a Windows image, which alone uses the virtio-win ISO.
   */
  const refreshesWindows = selectedEntries.some(function isWindows([, spec,],) {
    return (spec.osFamily === 'windows') && (spec.devToolsLayer !== true);
  },);
  if (refreshesWindows) {
    rl.info(`refreshing cached virtio-win ISO: ${VIRTIO_WIN_FILENAME}`,);
    await refreshVirtioWin();
  }
  else {
    rl.info('skipping the virtio-win ISO refresh because no selected image uses it',);
  }

  for (const [name, spec,] of selectedEntries) {
    try {
      if ((spec.osFamily === 'windows') && (spec.devToolsLayer === true)) {
        rl.info(`refreshing the Windows dev tools layer for ${name} when its digest changed...`,);
        // oxlint-disable-next-line no-await-in-loop -- images refresh sequentially to avoid resource contention
        rl.info(`dev tools template for ${name} is ${await refreshWindowsDevToolsTemplate({ spec, },)}`,);
        continue;
      }
      rl.info(`refreshing cached base image for ${name}: ${spec.fileName}`,);
      // oxlint-disable-next-line no-await-in-loop -- images refresh sequentially to avoid resource contention
      await refreshImage(spec,);
      rl.info(`rebuilding template for ${name}...`,);
      /**
       Path of the new dated template this image's update published.
       */
      // oxlint-disable-next-line no-await-in-loop -- templates must build sequentially to avoid resource contention
      const templatePath = await refreshTemplate({ spec, },);
      rl.info(`template for ${name} rebuilt successfully at ${templatePath}`,);
    }
    catch (error: unknown) {
      failures.push(`renewing ${name} failed: ${oneLineOf(caughtValueText(error,))}`,);
    }
  }

  try {
    await renewPodmanDevToolsIfUbuntuSelected({
      rl,
      selectedEntries,
    },);
  }
  catch (error: unknown) {
    failures.push(...failureLinesOf(error,),);
  }
  rl.info(`${String(selectedEntries.length,)} of ${String(selectedEntries.length,)} fixed-image templates updated`,);
  try {
    await renewReactosIfInstalled(REACTOS_IMAGE,);
  }
  catch (error: unknown) {
    failures.push(`renewing the ReactOS template failed: ${oneLineOf(caughtValueText(error,))}`,);
  }
  if (failures.length > 0)
    throw new Error(failures.join('\n',),);
}

/**
 The image names the test hook {@link UPDATE_ONLY_IMAGES_ENV} asks for.

 @returns the names, empty when the hook is unset or names none
 */
function namesTheTestHookAsksFor(): readonly string[] {
  return (process.env[UPDATE_ONLY_IMAGES_ENV] ?? '')
    .split(',')
    .map(function trimmed(name,) {
      return name.trim();
    },)
    .filter(function named(name,) {
      return name.length > 0;
    },);
}

/**
 The CachyOS images an update renews: both, or those the test hook names.

 @returns the selected CachyOS names
 */
function cachyosImagesToRenew(): readonly CachyosImageName[] {
  /**
   Both names CachyOS is created by.
   */
  const every: readonly CachyosImageName[] = [
    CACHYOS_IMAGE_NAME,
    PLAIN_CACHYOS_IMAGE_NAME,
  ];
  /**
   Names the test hook asks for.
   */
  const only = namesTheTestHookAsksFor();
  if (only.length === 0)
    return every;
  return every.filter(function asked(name,) {
    return only.includes(name,);
  },);
}

/**
 The fixed-image entries an update renews: every entry, or the ones named in
 {@link UPDATE_ONLY_IMAGES_ENV} when the test hook is set.

 @param entries - every fixed-image registry entry

 @returns the selected entries

 @throws Error when the hook names an image that is neither a fixed image nor CachyOS

 @example
 ```ts
 const selected = entriesToRenew(fixedEntries);
 ```
 */
function entriesToRenew(entries: readonly FixedImageEntry[],): readonly FixedImageEntry[] {
  /**
   Names the test hook asks for, empty when it is unset or names none.
   */
  const only = namesTheTestHookAsksFor();
  if (only.length === 0)
    return entries;
  /**
   Names of CachyOS, which has no fixed entry and its own renewal.
   */
  const cachyosNames: readonly string[] = cachyosImagesToRenew();
  /**
   Names the hook asks for that a fixed entry has to answer.
   */
  const fixedOnly = only.filter(function isFixedName(name,) {
    return !cachyosNames.includes(name,);
  },);
  return fixedOnly.map(function entryFor(name,): FixedImageEntry {
    /**
     The matching fixed-image entry, absent when the hook names no fixed image.
     */
    const entry = entries.find(function hasName([entryName,],) {
      return entryName === name;
    },);
    if (entry === undefined) {
      /**
       Names of every fixed image, listed in the refusal.
       */
      const fixedNames = entries.map(function nameOf([entryName,],) {
        return entryName;
      },);
      throw new Error(`${UPDATE_ONLY_IMAGES_ENV} names "${name}", which is not one of the fixed images: ${fixedNames.join(', ',)}`,);
    }
    return entry;
  },);
}

/**
 The fixed-image entries an update that renews only what changed visits: plain
 images first, including the plain Windows images, then the dev-tools templates
 built over their base images.

 @param fixedEntries - fixed images of {@link IMAGES}

 @returns the entries in renewal order

 @example
 ```ts
 const entries = entriesForOnlyWhatChanged(fixedEntries);
 ```
 */
function entriesForOnlyWhatChanged(
  fixedEntries: readonly FixedImageEntry[],
): readonly FixedImageEntry[] {
  /**
   Registry images without a dev-tools recipe or layer.
   */
  const plainLinux = fixedEntries.filter(function isPlainLinux([, spec,],) {
    return (!((spec.osFamily === 'linux') && (spec.devTools === true)))
      && (!((spec.osFamily === 'windows') && (spec.devToolsLayer === true)));
  },);
  /**
   Plain Windows images, renewed before the dev-tools layers that stand on them.
   */
  const plainWindows: readonly FixedImageEntry[] = Object.entries(WINDOWS_PLAIN_IMAGES,);
  /**
   Dev-tools recipes and layers, renewed after the templates they stand on.
   */
  const devTools = fixedEntries.filter(function isDevTools([, spec,],) {
    return ((spec.osFamily === 'linux') && (spec.devTools === true))
      || ((spec.osFamily === 'windows') && (spec.devToolsLayer === true));
  },);
  return [
    ...plainLinux,
    ...plainWindows,
    ...devTools,
  ];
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
