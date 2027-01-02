/**
 Choosing, building and renewing the Podman image that carries the repository's
 dev tools, and removing an older one once no container uses it.

 @module
 */

import { rm, } from 'node:fs/promises';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  localDevToolsImageIsTooOld,
  localDevToolsImageNeedsNightlyRenewal,
} from '../../local-dev-tools-image-age.ts';
import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';
import { IMAGES_DIR, } from '../../config.ts';
import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import { devToolsRecipeOf, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import { waitForDevToolsTemplateBake, } from '../../dev-tools-template-bake-lock.ts';
import {
  devToolsReleaseDiffLineOf,
  devToolsReleaseRowsFromLock,
  readDevToolsReleasesFile,
  writeDevToolsReleasesFile,
} from '../../dev-tools-template-releases.ts';
import { NO_LOCK_ROOT } from '../run-commit/run-commit-work-needs.ts';
import {
  ensurePodmanDevToolsImage,
  type PodmanCachyosImageOptions,
  podmanBaseImageOf,
  podmanDevToolsImageNameOf,
  podmanDevToolsReleasesPathOf,
} from './dev-tools-image.ts';
import {
  podmanDevToolsBakeUnitOf,
  podmanImagePlainFallbackLine,
  startPodmanDevToolsImageBake,
} from './dev-tools-image-bake-start.ts';
import {
  LIST_TIMEOUT_MS,
  listPodmanDevToolsImages,
} from './dev-tools-image-listing.ts';
import {
  podmanOutputExcerpt,
  runPodman,
} from './runner.ts';

//region Constants

/**
 One line mvm prints when no `chromapm.lock.json` is found and it falls back to
 the plain Ubuntu container image.
 */
export const NO_LOCK_PODMAN_IMAGE_NOTE =
  'mvm: no chromapm.lock.json was found, so the plain ubuntu container image is used without the repository dev tools';

/**
 One line mvm prints when no `chromapm.lock.json` is found and it falls back to
 the plain CachyOS container image.
 */
export const NO_LOCK_PODMAN_CACHYOS_IMAGE_NOTE =
  'mvm: no chromapm.lock.json was found, so the plain CachyOS container image is used without the repository dev tools';

/**
 The line a lock-less run logs for one system's plain fallback image.

 @param system - system the fallback image stands on

 @returns one sentence with no newline

 @example
 ```ts
 noLockPodmanImageNoteOf('cachyos');
 ```
 */
function noLockPodmanImageNoteOf(system: DevToolsSystem,): string {
  return system === 'cachyos' ? NO_LOCK_PODMAN_CACHYOS_IMAGE_NOTE : NO_LOCK_PODMAN_IMAGE_NOTE;
}

/**
 Image key the lock file of the Podman dev-tools image build is named for.
 */
export const PODMAN_DEV_TOOLS_BAKE_LOCK_IMAGE = 'podman-dev-tools';

/**
 Milliseconds one `podman image rm` may take.
 */
const RM_TIMEOUT_MS = 120_000;

/**
 Logger scoped to this module's image checks.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Choosing

/**
 The default container image for one system on `mvm --backend podman` and
 `run-commit` there: the newest dev-tools image of that system already built,
 the current recipe's image built on first use when none exists, or the plain
 image of that system when no lock file is found.

 @param system - system whose dev-tools image to choose, Ubuntu when omitted

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @param arch - host architecture in `process.arch` spelling, or the running process's when absent

 @param l - logger the CachyOS image choice logs to, or the shared logger when absent

 @param readLoader - loader report reader, or the glibc loader when absent

 @returns the image reference to create a container from

 @throws Error when the lock cannot be read or `podman build` fails

 @example
 ```ts
 const image = await ensureDefaultPodmanImage({ system: 'cachyos' });
 ```
 */
export async function ensureDefaultPodmanImage({
  arch,
  l: choiceLogger,
  nowMs = Date.now(),
  readLoader,
  system = 'ubuntu',
}: {
  readonly nowMs?: number;
  readonly system?: DevToolsSystem;
} & PodmanCachyosImageOptions = {},): Promise<string> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({ tag: ensureDefaultPodmanImage.name, },);
  /**
   Plain image the create falls back to when no dev-tools image of the system stands.

   @returns full repository:tag reference of the plain base image
   */
  async function plainImage(): Promise<string> {
    return await podmanBaseImageOf({
      ...(arch === undefined ? {} : { arch, }),
      ...(choiceLogger === undefined ? {} : { l: choiceLogger, }),
      ...(readLoader === undefined ? {} : { readLoader, }),
      system,
    },);
  }
  /**
   Folder holding the repository's lock file, or the absent sentinel.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT) {
    rl.info(noLockPodmanImageNoteOf(system,),);
    return await plainImage();
  }
  /**
   Dev-tools images already built, newest first.
   */
  const existing = await listPodmanDevToolsImages(system,);
  /**
   Dev-tools images under a day old, newest first.
   */
  const fresh = existing.filter(function freshImage(entry,) {
    return !localDevToolsImageIsTooOld({
      madeAtMs: (entry.created * MS_PER_SECOND),
      nowMs,
    },);
  },);
  /**
   The newest fresh image, absent when none is usable.
   */
  const [newest] = fresh;
  if (newest !== undefined) {
    /**
     Digest the chosen image's reference carries.
     */
    const digest = newest.reference
      .slice(newest.reference
        .indexOf(':',)
        + 1,);
    /**
     Release rows the caller's lock and the chosen image name.
     */
    const [currentReleases, templateReleases,] = await Promise.all([
      devToolsReleaseRowsFromLock({ root, },),
      readDevToolsReleasesFile({ path: podmanDevToolsReleasesPathOf(digest,), },),
    ],);
    rl.info(devToolsReleaseDiffLineOf({
      currentReleases,
      lockRoot: root,
      templatePath: newest.reference,
      templateReleases,
      what: 'image',
    },),);
    return newest.reference;
  }
  /**
   Whether the background build unit started.
   */
  const started = await startPodmanDevToolsImageBake({
    rl,
    root,
    system,
  },);
  /**
   Plain image this create uses while the bake runs, or when no bake could start.
   */
  const fallback = await plainImage();
  /**
   Newest standing dev-tools image, present only when one stands.
   */
  const [oldest] = existing;
  rl.info(podmanImagePlainFallbackLine({
    ...((oldest === undefined) ? {} : { expiredImage: oldest.reference, }),
    plainImage: fallback,
    root,
    started,
    unitName: podmanDevToolsBakeUnitOf(system,),
  },),);
  return fallback;
}

/**
 Bakes one system's Podman dev-tools image for the lock this process reads,
 unless a dev-tools image of that system already stands. Started in a transient
 user unit by a create that found none, never by the create itself.

 @param system - system the image prepares, Ubuntu when omitted

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @throws Error when the lock cannot be read or the build fails

 @example
 ```ts
 await bakePodmanDevToolsImage({ system: 'cachyos' });
 ```
 */
export async function bakePodmanDevToolsImage({
  nowMs = Date.now(),
  system = 'ubuntu',
}: {
  readonly nowMs?: number;
  readonly system?: DevToolsSystem;
} = {},): Promise<void> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: bakePodmanDevToolsImage.name,
    l,
  },);
  /**
   Folder holding the lock this build reads, or the sentinel when none is found.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT) {
    rl.info(noLockPodmanImageNoteOf(system,),);
    return;
  }
  /**
   Dev-tools images already built, whatever digest they carry.
   */
  const existing = await listPodmanDevToolsImages(system,);
  /**
   Dev-tools images under a day old, newest first.
   */
  const fresh = existing.filter(function freshImage(entry,) {
    return !localDevToolsImageIsTooOld({
      madeAtMs: (entry.created * MS_PER_SECOND),
      nowMs,
    },);
  },);
  /**
   Newest fresh standing image, present only when one stands.
   */
  const [newestFresh] = fresh;
  if (newestFresh !== undefined) {
    rl.info(`a dev-tools Podman image already stands at ${newestFresh.reference}, so no build runs`,);
    return;
  }
  /**
   Recipe the new image is built for.
   */
  const recipe = await devToolsRecipeOf({
    root,
    system,
  },);
  /**
   Reference the build makes.
   */
  const built = await ensurePodmanDevToolsImage({
    rebuild: existing.length > 0,
    root,
    system,
  },);
  rl.info(`built the Podman dev-tools image ${built.reference} for digest ${recipe.digest}`,);
}

//endregion Choosing

//region Renewing

/**
 Whether any container references one image, or the listing could not be read.

 An unreadable listing answers true so an image is kept, as an old template is
 kept when a disk cannot be read.

 @param reference - full image reference

 @returns whether the image is in use or its use could not be read

 @example
 ```ts
 await podmanImageInUse('localhost/mvm-dev-tools:abc');
 ```
 */
async function podmanImageInUse(reference: string,): Promise<boolean> {
  /**
   Logger scoped to this check.
   */
  const rl = tagged({
    tag: podmanImageInUse.name,
    l,
  },);
  /**
   Containers Podman lists for the reference.
   */
  const answer = await runPodman({
    args: [
      'ps',
      '--all',
      '--filter',
      `ancestor=${reference}`,
      '--format',
      'json',
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  if (answer.status !== 0)
    return true;
  /**
   Trimmed listing text.
   */
  const text = answer.stdout
    .trim();
  if (text === '')
    return false;
  try {
    /**
     Parsed listing.
     */
    const parsed: unknown = JSON.parse(text,);
    if (!Array.isArray(parsed,))
      return true;
    return parsed.length > 0;
  }
  catch (error: unknown) {
    rl.debug(`could not read the container listing for ${reference}: ${String(error,)}`,);
    return true;
  }
}

/**
 Bakes one system's current dev-tools Podman image when its digest changed, then
 removes every older dev-tools image of that system no container uses, leaving
 the other system's images alone.

 @param system - system whose image to renew, Ubuntu when omitted

 @param nowMs - current clock reading, in milliseconds since the Unix epoch

 @returns the current image reference, or the plain one when no lock is found

 @throws Error when the lock cannot be read, listing fails, or a build fails

 @example
 ```ts
 const image = await updatePodmanDevToolsImage({ system: 'cachyos' });
 ```
 */
export async function updatePodmanDevToolsImage({
  nowMs = Date.now(),
  system = 'ubuntu',
}: {
  readonly nowMs?: number;
  readonly system?: DevToolsSystem;
} = {},): Promise<string> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: updatePodmanDevToolsImage.name,
    l,
  },);
  /**
   Folder holding the repository's lock file, or the absent sentinel.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT) {
    rl.info(noLockPodmanImageNoteOf(system,),);
    return await podmanBaseImageOf({ system, },);
  }
  /**
   Bake lock that makes an update on libvirt and an update on Podman take turns,
   so the two never build one Podman image at the same time.
   */
  await using _bakeLock = await waitForDevToolsTemplateBake({
    directory: IMAGES_DIR,
    image: PODMAN_DEV_TOOLS_BAKE_LOCK_IMAGE,
  },);
  /**
   Current recipe, whose digest names the image to bake.
   */
  const recipe = await devToolsRecipeOf({
    root,
    system,
  },);
  /**
   Reference the current recipe carries.
   */
  const currentReference = `${podmanDevToolsImageNameOf(system,)}:${recipe.digest}`;
  /**
   Dev-tools images already built for this system.
   */
  const before = await listPodmanDevToolsImages(system,);
  /**
   Standing entry of the current reference, when one stands.
   */
  const currentEntry = before.find(function isCurrent(entry,) {
    return entry.reference === currentReference;
  },);
  if ((currentEntry === undefined)
    || localDevToolsImageNeedsNightlyRenewal({
      madeAtMs: (currentEntry.created * MS_PER_SECOND),
      nowMs,
    },)) {
    rl.info(`building podman dev-tools image ${currentReference}`,);
    await ensurePodmanDevToolsImage({
      rebuild: currentEntry !== undefined,
      root,
      system,
    },);
  }
  else {
    rl.info(`podman dev-tools image ${currentReference} is already built`,);
    await writeDevToolsReleasesFile({
      path: podmanDevToolsReleasesPathOf(recipe.digest,),
      root,
    },);
  }
  /**
   Dev-tools images of this system after the build, one of which is current.
   */
  const after = await listPodmanDevToolsImages(system,);
  for (const entry of after) {
    if (entry.reference === currentReference)
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one old image at a time
    if (await podmanImageInUse(entry.reference,)) {
      rl.info(`kept ${entry.reference} because a container uses it or that could not be read`,);
      continue;
    }
    /**
     What `podman image rm` answered for the old image.
     */
    // oxlint-disable-next-line no-await-in-loop -- one old image at a time
    const removed = await runPodman({
      args: [
        'image',
        'rm',
        entry.reference,
      ],
      deadlineMs: RM_TIMEOUT_MS,
    },);
    if (removed.status !== 0) {
      rl.info(`kept ${entry.reference}, because podman image rm refused: ${podmanOutputExcerpt(removed,)}`,);
      continue;
    }
    // oxlint-disable-next-line no-await-in-loop -- one old image at a time
    await rm(
      podmanDevToolsReleasesPathOf(entry.reference
        .slice(entry.reference
          .indexOf(':',)
          + 1,),),
      { force: true, },
    );
    rl.info(`removed the old podman dev-tools image ${entry.reference}: no container names it`,);
  }
  return currentReference;
}

//endregion Renewing
