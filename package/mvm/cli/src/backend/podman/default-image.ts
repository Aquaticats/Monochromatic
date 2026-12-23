/**
 Choosing, building and renewing the Podman image that carries the repository's
 dev tools, and removing an older one once no container uses it.

 @module
 */

import { rm, } from 'node:fs/promises';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { IMAGES_DIR, } from '../../config.ts';
import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import { devToolsRecipeOf, } from '../../dev-tools-recipe.ts';
import type { DevToolsSystem, } from '../../dev-tools-recipe-systems.ts';
import { waitForDevToolsTemplateBake, } from '../../dev-tools-template-bake-lock.ts';
import {
  devToolsReleaseDiffLineOf,
  devToolsReleaseRowsFromLock,
  readDevToolsReleasesFile,
  writeDevToolsReleasesFile,
} from '../../dev-tools-template-releases.ts';
import { isRecord, } from '../gcloud/record-fields.ts';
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
import { runPodman, } from './runner.ts';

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
 Milliseconds one `podman images` or `podman ps` listing may take.
 */
const LIST_TIMEOUT_MS = 60_000;

/**
 Milliseconds one `podman image rm` may take.
 */
const RM_TIMEOUT_MS = 120_000;

/**
 Logger scoped to this module's image checks.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Listing

/**
 One local dev-tools image Podman lists.
 */
export type PodmanDevToolsImageEntry = {
  /**
   Seconds since the epoch the image was created, or zero when the row has none.
   */
  readonly created: number;
  /**
   Full repository:tag reference.
   */
  readonly reference: string;
};

/**
 Reads one system's dev-tools image references out of a `podman images --format
 json` answer, newest first.

 @param stdout - JSON text Podman printed

 @param system - system whose image name the rows must carry, Ubuntu when omitted

 @returns dev-tools image rows, newest first

 @example
 ```ts
 podmanDevToolsImagesOf('[{"RepoTags":["localhost/mvm-dev-tools:abc"],"Created":10}]');
 ```
 */
export function podmanDevToolsImagesOf(
  stdout: string,
  system: DevToolsSystem = 'ubuntu',
): readonly PodmanDevToolsImageEntry[] {
  /**
   Image name prefix selected rows carry before their digest tag.
   */
  const imageName = podmanDevToolsImageNameOf(system,);
  /**
   Trimmed answer text.
   */
  const text = stdout.trim();
  if (text === '')
    return [];
  /**
   Parsed JSON value.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!Array.isArray(parsed,))
    return [];
  /**
   Rows collected from the listing.
   */
  const rows = new Map<string, PodmanDevToolsImageEntry>();
  for (const row of parsed) {
    if (!isRecord(row,))
      continue;
    /**
     Tags a row carries under either field Podman versions use.
     */
    const collected = row.RepoTags ?? row.Names;
    if (!Array.isArray(collected,))
      continue;
    /**
     Creation time of the row as a number of seconds.
     */
    const rawCreated = row.Created;
    /**
     Creation time converted to a number, zero when the row has none.
     */
    const created = ((typeof rawCreated) === 'number')
      ? rawCreated
      : (((typeof rawCreated) === 'string') ? (Number(rawCreated) || 0) : 0);
    for (const tag of collected) {
      if (((typeof tag) === 'string')
        && tag.startsWith(`${imageName}:`,)
        && (!rows.has(tag,)))
        rows.set(
          tag,
          {
            created,
            reference: tag,
          },
        );
    }
  }
  return [...rows.values()].toSorted(function newestFirst(
    a,
    b,
  ) {
    if (a.created !== b.created)
      return b.created - a.created;
    return b.reference
      .localeCompare(a.reference,);
  },);
}

/**
 Lists one system's local dev-tools images Podman holds.

 @param system - system whose images to list, Ubuntu when omitted

 @returns dev-tools image rows, newest first

 @throws Error when `podman images` fails or prints unreadable JSON

 @example
 ```ts
 const images = await listPodmanDevToolsImages('cachyos');
 ```
 */
export async function listPodmanDevToolsImages(
  system: DevToolsSystem = 'ubuntu',
): Promise<readonly PodmanDevToolsImageEntry[]> {
  /**
   What `podman images` answered.
   */
  const answer = await runPodman({
    args: [
      'images',
      '--format',
      'json',
    ],
    deadlineMs: LIST_TIMEOUT_MS,
  },);
  if (answer.status !== 0) {
    throw new Error(
      `podman images failed with status ${String(answer.status ?? 'none',)}: ${
        `${answer.stderr}${answer.stdout}`.trim()
      }`,
    );
  }
  return podmanDevToolsImagesOf(
    answer.stdout,
    system,
  );
}

//endregion Listing

//region Choosing

/**
 The default container image for one system on `mvm --backend podman` and
 `run-commit` there: the newest dev-tools image of that system already built,
 the current recipe's image built on first use when none exists, or the plain
 image of that system when no lock file is found.

 @param system - system whose dev-tools image to choose, Ubuntu when omitted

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
  l,
  readLoader,
  system = 'ubuntu',
}: {
  readonly system?: DevToolsSystem;
} & PodmanCachyosImageOptions = {},): Promise<string> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({ tag: ensureDefaultPodmanImage.name, },);
  /**
   Plain image the create falls back to when no dev-tools image of the system stands.
   */
  const plainImage = async (): Promise<string> => await podmanBaseImageOf({
    ...(arch === undefined ? {} : { arch, }),
    ...(l === undefined ? {} : { l, }),
    ...(readLoader === undefined ? {} : { readLoader, }),
    system,
  },);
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
   The newest existing image, absent when none is built.
   */
  const [newest] = existing;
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
  rl.info(podmanImagePlainFallbackLine({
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

 @throws Error when the lock cannot be read or the build fails

 @example
 ```ts
 await bakePodmanDevToolsImage({ system: 'cachyos' });
 ```
 */
export async function bakePodmanDevToolsImage({
  system = 'ubuntu',
}: {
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
  if (existing.length > 0) {
    rl.info(`a dev-tools Podman image already stands at ${existing[0]
      ?.reference
      ?? ''}, so no build runs`,);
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

 @returns the current image reference, or the plain one when no lock is found

 @throws Error when the lock cannot be read, listing fails, or a build fails

 @example
 ```ts
 const image = await updatePodmanDevToolsImage({ system: 'cachyos' });
 ```
 */
export async function updatePodmanDevToolsImage({
  system = 'ubuntu',
}: {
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
  if (!before.some(function isCurrent(entry,) {
    return entry.reference === currentReference;
  },)) {
    rl.info(`building podman dev-tools image ${currentReference}`,);
    await ensurePodmanDevToolsImage({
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
      rl.info(`kept ${entry.reference}, because podman image rm refused: ${`${removed.stderr}${removed.stdout}`.trim()}`,);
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
