/**
 Controls for the provider-neutral stored-image rules: the 24-hour lifetime at
 fresh, exactly 24 hours and older times, no images and two at once, the
 one-bake lock, and what a completed, failed or interrupted bake removes.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  claimStoredImageBake,
  isStoredCloudImageExpired,
  isStoredCloudImageFresh,
  STORED_IMAGE_LIFETIME_MS,
  storedImageAgeWords,
  storedImageBakeLockPath,
  storedImageBakeRemovals,
  storedImagesAt,
  type StoredCloudImage,
} from '../../../dist/final/node/index.mjs';
import { createSandbox, } from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';

//region Fixtures

/**
 A fixed time the lifetime cases measure from.
 */
const NOW_MS = 1_767_000_000_000;

/**
 One fresh stored image made by mvm at an offset from {@link NOW_MS}.

 @param ageMs - milliseconds before {@link NOW_MS} the image was made

 @param name - image name

 @param madeByMvm - whether the image carries mvm's label

 @returns the stored image record

 @example
 ```ts
 const image = imageOfAge(3_600_000, 'mvm-devtools-fresh');
 ```
 */
function imageOfAge(
  ageMs: number,
  name: string,
  madeByMvm = true,
): StoredCloudImage {
  return {
    digest: '0123456789abcdef0123456789abcdef',
    diskSizeGb: 50,
    madeAtMs: NOW_MS - ageMs,
    madeByMvm,
    name,
  };
}

//endregion Fixtures

await describe({
  name: 'stored image lifetime rules',
  children: [
    it({
      name: 'names the 24-hour lifetime and treats exactly 24 hours as expired',
      fn: async () => {
        /**
         Image made exactly one lifetime before the current time.
         */
        const atLimit = imageOfAge(STORED_IMAGE_LIFETIME_MS, 'mvm-devtools-at-limit',);
        expect(isStoredCloudImageExpired({
          image: atLimit,
          nowMs: NOW_MS,
        },),).toBe(true,);
        expect(isStoredCloudImageFresh({
          image: atLimit,
          nowMs: NOW_MS,
        },),).toBe(false,);
      },
    },),
    it({
      name: 'keeps a fresh image usable and ignores one without mvm\'s label',
      fn: async () => {
        /**
         Image one millisecond under the lifetime.
         */
        const fresh = imageOfAge(
          STORED_IMAGE_LIFETIME_MS - 1,
          'mvm-devtools-fresh',
        );
        /**
         Image carrying no mvm label, made now.
         */
        const foreign = imageOfAge(
          0,
          'someone-elses-image',
          false,
        );
        /**
         Images split at the fixed time.
         */
        const at = storedImagesAt({
          images: [
            fresh,
            foreign,
          ],
          nowMs: NOW_MS,
        },);
        expect(at.usable?.name,).toBe(fresh.name,);
        expect(at.fresh.map(function nameOf(image,) {
          return image.name;
        },),).toEqual([fresh.name,],);
        expect(at.expired,).toEqual([],);
      },
    },),
    it({
      name: 'marks an older image expired and chooses the newest of two fresh images',
      fn: async () => {
        /**
         Older image of the pair.
         */
        const older = imageOfAge(
          3_600_000,
          'mvm-devtools-older',
        );
        /**
         Newest image of the pair.
         */
        const newest = imageOfAge(
          60_000,
          'mvm-devtools-newest',
        );
        /**
         Expired image.
         */
        const expired = imageOfAge(
          STORED_IMAGE_LIFETIME_MS + 60_000,
          'mvm-devtools-expired',
        );
        /**
         Images split at the fixed time.
         */
        const at = storedImagesAt({
          images: [
            older,
            newest,
            expired,
          ],
          nowMs: NOW_MS,
        },);
        expect(at.usable?.name,).toBe(newest.name,);
        expect(at.fresh.map(function nameOf(image,) {
          return image.name;
        },),).toEqual([newest.name, older.name,],);
        expect(at.expired.map(function nameOf(image,) {
          return image.name;
        },),).toEqual([expired.name,],);
      },
    },),
    it({
      name: 'answers no usable image when none is stored',
      fn: async () => {
        /**
         Empty listing split at the fixed time.
         */
        const at = storedImagesAt({
          images: [],
          nowMs: NOW_MS,
        },);
        expect(at.usable,).toBeUndefined();
        expect(at.fresh,).toEqual([],);
        expect(at.expired,).toEqual([],);
      },
    },),
    it({
      name: 'words an image\'s age in minutes, hours and days',
      fn: async () => {
        expect(storedImageAgeWords({
          image: imageOfAge(30_000, 'mvm-a',),
          nowMs: NOW_MS,
        },),).toBe('less than a minute old',);
        expect(storedImageAgeWords({
          image: imageOfAge(60_000, 'mvm-a',),
          nowMs: NOW_MS,
        },),).toBe('1 minute old',);
        expect(storedImageAgeWords({
          image: imageOfAge(3_600_000, 'mvm-a',),
          nowMs: NOW_MS,
        },),).toBe('1 hour old',);
        expect(storedImageAgeWords({
          image: imageOfAge(90_000_000, 'mvm-a',),
          nowMs: NOW_MS,
        },),).toBe('1 day old',);
      },
    },),
  ],
},);

await describe({
  name: 'stored image bake lock',
  children: [
    it({
      name: 'holds one bake per backend at a time and frees the lock when released',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Directory holding this backend's lock.
         */
        const directory = join(sandbox.home, 'bake-lock',);
        /**
         First claim on the backend's lock.
         */
        const first = await claimStoredImageBake({
          backend: 'gcloud',
          directory,
          nowMs: NOW_MS,
        },);
        expect(first.claimed,).toBe(true,);
        /**
         Second claim while the first holds it.
         */
        const second = await claimStoredImageBake({
          backend: 'gcloud',
          directory,
          nowMs: NOW_MS + 1,
        },);
        expect(second.claimed,).toBe(false,);
        expect(first.claimed ? first.lockPath : '',).toBe(storedImageBakeLockPath({
          backend: 'gcloud',
          directory,
        },),);
        if (first.claimed)
          await first.release();
        /**
         Claim after the first released it.
         */
        const third = await claimStoredImageBake({
          backend: 'gcloud',
          directory,
          nowMs: NOW_MS + 2,
        },);
        expect(third.claimed,).toBe(true,);
        if (third.claimed)
          await third.release();
      },
    },),
    it({
      name: 'reclaims a lock whose recorded process is gone',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Directory holding this backend's lock.
         */
        const directory = join(sandbox.home, 'bake-lock-stale',);
        await mkdir(
          directory,
          { recursive: true, },
        );
        await writeFile(
          storedImageBakeLockPath({
            backend: 'gcloud',
            directory,
          },),
          JSON.stringify({
            backend: 'gcloud',
            ownerPid: 0,
            startedAtMs: NOW_MS,
          },),
        );
        /**
         Claim over the stale lock.
         */
        const claim = await claimStoredImageBake({
          backend: 'gcloud',
          directory,
          nowMs: NOW_MS + 5,
        },);
        expect(claim.claimed,).toBe(true,);
        if (claim.claimed)
          await claim.release();
      },
    },),
  ],
},);

await describe({
  name: 'stored image bake removal rule',
  children: [
    it({
      name: 'removes nothing when no machine was made',
      fn: async () => {
        expect(storedImageBakeRemovals({
          completed: false,
          imageCreated: false,
          machineCreated: false,
        },),).toEqual([],);
      },
    },),
    it({
      name: 'removes the machine and its disk when a failed bake made no image',
      fn: async () => {
        expect(storedImageBakeRemovals({
          completed: false,
          imageCreated: false,
          machineCreated: true,
        },),).toEqual(['machine', 'disk',],);
      },
    },),
    it({
      name: 'removes the image too when a failed or interrupted bake made one',
      fn: async () => {
        expect(storedImageBakeRemovals({
          completed: false,
          imageCreated: true,
          machineCreated: true,
        },),).toEqual(['image', 'machine', 'disk',],);
      },
    },),
    it({
      name: 'keeps the image of a completed bake and removes only the machine and disk',
      fn: async () => {
        expect(storedImageBakeRemovals({
          completed: true,
          imageCreated: true,
          machineCreated: true,
        },),).toEqual(['machine', 'disk',],);
      },
    },),
  ],
},);
