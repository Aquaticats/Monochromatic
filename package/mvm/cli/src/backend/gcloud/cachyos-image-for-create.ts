/**
 Getting the image a `create --image cachyos-plain` boots at Google Cloud: the
 stored one when it is fresh, and otherwise made while the create waits. There
 is no CachyOS to fall back to, so a create that cannot get the image fails; it
 never starts another system.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  storedImageAgeWords,
  type StoredCloudImage,
} from '../stored-cloud-images/index.ts';
import { bakeGcloudCachyosImage, } from './cachyos-image-bake.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';
import { throwIfAborted, } from './stored-image-bake-failure.ts';
import { readGcloudStoredImagesAt, } from './stored-image-store.ts';

//region Constants

/**
 Environment variable overriding how often a create looks again while another
 command makes the image, in milliseconds, for tests.
 */
export const GCLOUD_IMAGE_WAIT_POLL_ENV: string = 'MVM_GCLOUD_IMAGE_WAIT_POLL_MS';

/**
 How often a create looks again while another command makes the image: a look is
 one image listing, and fifteen seconds add little to a wait of minutes.
 */
const IMAGE_WAIT_POLL_MS = 15_000;

/**
 What a create says before a wait for the image. mvm has not timed this bake on
 a real machine; the figure it names is the dev-tools bake's, measured on
 2026-12-23 (`doc/what-a-baked-dev-tools-image-in-google-cloud-is.md`, "The
 live run"), which does more work.
 */
const HOW_LONG =
  'expect up to about 10 minutes (mvm has not timed this yet; the longer dev-tools image bake took 9 minutes 51 seconds)';

//endregion Constants

//region Image

/**
 Reads the delay between two looks while another command makes the image.

 @returns milliseconds from {@link GCLOUD_IMAGE_WAIT_POLL_ENV}, or the default
 */
function imageWaitPollMs(): number {
  /**
   Whole number of milliseconds the variable holds, or NaN.
   */
  const configured = Math.trunc(Number(process.env[GCLOUD_IMAGE_WAIT_POLL_ENV] ?? '',),);
  return ((Number.isFinite(configured,)) && (configured > 0)) ? configured : IMAGE_WAIT_POLL_MS;
}

/**
 The fresh plain CachyOS image among the stored ones, newest first.

 @param images - fresh stored images

 @returns the newest CachyOS one, or nothing
 */
function cachyosImageAmong(images: readonly StoredCloudImage[],): StoredCloudImage | undefined {
  return images.find(function isCachyos(image,) {
    return image.guestSystem === 'cachyos-plain';
  },);
}

/**
 The name of the plain CachyOS image a create boots, making the image first when
 none is fresh. While another command on this computer makes it, this one waits
 for that one, and takes over when it ends without an image.

 A SIGINT or SIGTERM during the bake removes what it made before this call
 throws.

 @param project - project the commands run in

 @param rl - logger

 @param zones - zones a bake's small machine may stand in, the preferred one first

 @returns the image name

 @throws Error when the listing fails, the bake fails or the wait is interrupted

 @example
 ```ts
 const image = await gcloudCachyosImageForCreate({ project, rl, zones });
 ```
 */
export async function gcloudCachyosImageForCreate({
  project,
  rl,
  zones,
}: {
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<string> {
  /**
   Aborted by a termination signal, so a bake removes what it made.
   */
  const abort = new AbortController();
  /**
   Handles one termination signal.
   */
  function onSignal(): void {
    abort.abort();
  }
  process.on(
    'SIGINT',
    onSignal,
  );
  process.on(
    'SIGTERM',
    onSignal,
  );
  /**
   Guard that removes both signal listeners when this scope ends.
   */
  using _listeners = {
    [Symbol.dispose](): void {
      process.removeListener(
        'SIGINT',
        onSignal,
      );
      process.removeListener(
        'SIGTERM',
        onSignal,
      );
    },
  };
  /**
   When this create started looking for the image.
   */
  const startedMs = Date.now();
  /**
   Whether the wait was already announced.
   */
  const said = { waiting: false, };
  for (;;) {
    throwIfAborted({
      signal: abort.signal,
      step: 'looking for the CachyOS image',
    },);
    /**
     Time this look ages the stored images at.
     */
    const nowMs = Date.now();
    /**
     Stored images, the expired ones removed.
     */
    // oxlint-disable-next-line no-await-in-loop -- one look at a time, each after the one before
    const stored = await readGcloudStoredImagesAt({
      nowMs,
      project,
      rl,
    },);
    /**
     Fresh CachyOS image, when one stands.
     */
    const found = cachyosImageAmong(stored.fresh,);
    if (found !== undefined) {
      rl.info(`booting the stored plain CachyOS image ${found.name} (${
        storedImageAgeWords({
          image: found,
          nowMs,
        },)
      })`,);
      return found.name;
    }
    if (!said.waiting) {
      rl.info(
        `no fresh plain CachyOS image is stored, and Google Cloud has none of its own, so this create makes one before it starts your machine: ${HOW_LONG}`,
      );
      said.waiting = true;
    }
    /**
     What this command's own bake came to.
     */
    // oxlint-disable-next-line no-await-in-loop -- one bake attempt per look
    const outcome = await bakeGcloudCachyosImage({
      nowMs,
      project,
      rl,
      signal: abort.signal,
      zones,
    },);
    if (outcome.state === 'baked') {
      rl.info(`made the plain CachyOS image ${outcome.imageName} in ${String(Math.round((Date.now() - startedMs) / 1000,),)} seconds; it is kept for 24 hours`,);
      return outcome.imageName;
    }
    rl.info(`another mvm command on this computer is making the CachyOS image; waiting for it (${String(Math.round((Date.now() - startedMs) / 1000,),)} seconds so far)`,);
    // oxlint-disable-next-line no-await-in-loop -- one pause between two looks
    await wait(imageWaitPollMs(),);
  }
}

//endregion Image
