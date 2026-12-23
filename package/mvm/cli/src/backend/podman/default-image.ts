/**
 Choosing, building and renewing the Podman image that carries the repository's
 dev tools, and removing an older one once no container uses it.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import { devToolsRecipeOf, } from '../../dev-tools-recipe.ts';
import { isRecord, } from '../gcloud/record-fields.ts';
import { NO_LOCK_ROOT } from '../run-commit/run-commit-work-needs.ts';
import { PODMAN_BASE_IMAGE, } from './config.ts';
import {
  ensurePodmanDevToolsImage,
  PODMAN_DEV_TOOLS_IMAGE_NAME,
} from './dev-tools-image.ts';
import { runPodman, } from './runner.ts';

//region Constants

/**
 One line mvm prints when no `chromapm.lock.json` is found and it falls back to
 the plain Ubuntu container image.
 */
export const NO_LOCK_PODMAN_IMAGE_NOTE =
  'mvm: no chromapm.lock.json was found, so the plain ubuntu container image is used without the repository dev tools';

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
 Reads the dev-tools image references out of a `podman images --format json`
 answer, newest first.

 @param stdout - JSON text Podman printed

 @returns dev-tools image rows, newest first

 @example
 ```ts
 podmanDevToolsImagesOf('[{"RepoTags":["localhost/mvm-dev-tools:abc"],"Created":10}]');
 ```
 */
export function podmanDevToolsImagesOf(stdout: string,): readonly PodmanDevToolsImageEntry[] {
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
        && tag.startsWith(`${PODMAN_DEV_TOOLS_IMAGE_NAME}:`,)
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
    return b.reference.localeCompare(a.reference,);
  },);
}

/**
 Lists the local dev-tools images Podman holds.

 @returns dev-tools image rows, newest first

 @throws Error when `podman images` fails or prints unreadable JSON

 @example
 ```ts
 const images = await listPodmanDevToolsImages();
 ```
 */
export async function listPodmanDevToolsImages(): Promise<readonly PodmanDevToolsImageEntry[]> {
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
  return podmanDevToolsImagesOf(answer.stdout,);
}

//endregion Listing

//region Choosing

/**
 The default container image for `mvm --backend podman` and `run-commit` there:
 the newest dev-tools image already built, the current recipe's image built on
 first use when none exists, or the plain Ubuntu image when no lock file is
 found.

 @returns the image reference to create a container from

 @throws Error when the lock cannot be read or `podman build` fails

 @example
 ```ts
 const image = await ensureDefaultPodmanImage();
 ```
 */
export async function ensureDefaultPodmanImage(): Promise<string> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({ tag: ensureDefaultPodmanImage.name, },);
  /**
   Folder holding the repository's lock file, or the absent sentinel.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT) {
    rl.info(NO_LOCK_PODMAN_IMAGE_NOTE,);
    return PODMAN_BASE_IMAGE;
  }
  /**
   Dev-tools images already built, newest first.
   */
  const existing = await listPodmanDevToolsImages();
  /**
   The newest existing image, absent when none is built.
   */
  const [newest] = existing;
  if (newest !== undefined) {
    rl.info(`using podman dev-tools image ${newest.reference}`,);
    return newest.reference;
  }
  /**
   First-use build of the current recipe's image.
   */
  const built = await ensurePodmanDevToolsImage({ root, },);
  return built.reference;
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
  const rl = tagged({ tag: podmanImageInUse.name, l, },);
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
  const text = answer.stdout.trim();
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
 Bakes the current dev-tools Podman image when its digest changed, then removes
 every older dev-tools image no container uses.

 @returns the current image reference, or the plain one when no lock is found

 @throws Error when the lock cannot be read, listing fails, or a build fails

 @example
 ```ts
 const image = await updatePodmanDevToolsImage();
 ```
 */
export async function updatePodmanDevToolsImage(): Promise<string> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({ tag: updatePodmanDevToolsImage.name, l, },);
  /**
   Folder holding the repository's lock file, or the absent sentinel.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT) {
    rl.info(NO_LOCK_PODMAN_IMAGE_NOTE,);
    return PODMAN_BASE_IMAGE;
  }
  /**
   Current recipe, whose digest names the image to bake.
   */
  const recipe = await devToolsRecipeOf({ root, },);
  /**
   Reference the current recipe carries.
   */
  const currentReference = `${PODMAN_DEV_TOOLS_IMAGE_NAME}:${recipe.digest}`;
  /**
   Dev-tools images already built.
   */
  const before = await listPodmanDevToolsImages();
  if (!before.some(function isCurrent(entry,) {
    return entry.reference === currentReference;
  },)) {
    rl.info(`building podman dev-tools image ${currentReference}`,);
    await ensurePodmanDevToolsImage({ root, },);
  }
  else {
    rl.info(`podman dev-tools image ${currentReference} is already built`,);
  }
  /**
   Dev-tools images after the build, one of which is current.
   */
  const after = await listPodmanDevToolsImages();
  for (const entry of after) {
    if (entry.reference === currentReference)
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one old image at a time
    if (await podmanImageInUse(entry.reference,)) {
      rl.info(`kept ${entry.reference} because a container uses it or that could not be read`,);
      continue;
    }
    // oxlint-disable-next-line no-await-in-loop -- one old image at a time
    /**
     What `podman image rm` answered for the old image.
     */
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
    rl.info(`removed the old podman dev-tools image ${entry.reference}: no container names it`,);
  }
  return currentReference;
}

//endregion Renewing
