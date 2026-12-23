/**
 Downloads for cloud images, guest installers and ReactOS nightlies.
 Only a successful check of the received bytes may replace a cache entry.

 @module
 */

import { createHash, } from 'node:crypto';
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { IMAGES_DIR, } from './config.ts';
import { writeWithProgress, } from './download-progress.ts';
import { pathExists, } from './path-exists.ts';
import {
  currentCachyosServerImage,
  currentUbuntuImage,
  currentWinFspInstaller,
  downloadResponse,
  ImageVerificationError,
  WINFSP_RELEASE,
} from './published-image-digests.ts';
import {
  type FixedImageSpec,
  type ImageDigest,
  VIRTIO_WIN_DIGEST,
  VIRTIO_WIN_FILENAME,
  VIRTIO_WIN_URL,
  WINFSP_FILENAME,
} from './registry.ts';
import {
  fileDigest,
  type MovingSource,
  NIGHTLY,
  previousDigest,
  rememberDigest,
  requireDigest,
} from './verify-image-download.ts';
import { writeCacheFileIntoPlace, } from './write-cache-file-into-place.ts';

//region Checking downloads and existing cache entries

/**
 Image download diagnostics.
 */
const l = tagged({ tag: 'mvm', },);

/**
 The expected digest is absent only on a nightly's first observation.
 */
type SelectedDownload = {
  /**
   Actual asset URL for this release.
   */
  readonly url: string;
  /**
   Fingerprint independent of the untrusted response body.
   */
  readonly digest?: ImageDigest;
};

/**
 Only consult moving publishers on a cache miss or explicit refresh.

 @param integrity - evidence available for this source

 @param previous - retained digest, which a nightly must keep across retries

 @param url - location of the file or latest release metadata

 @returns source and digest that must agree before publication
 */
async function selectDownload({
  integrity,
  previous,
  url,
}: {
  readonly integrity: ImageDigest | MovingSource;
  readonly previous: { readonly digest?: ImageDigest };
  readonly url: string;
},): Promise<SelectedDownload> {
  if ((typeof integrity) !== 'string')
    return {
      url,
      digest: integrity,
    };
  if (integrity === 'cachyos-sha256sums')
    return await currentCachyosServerImage(url,);
  if (integrity === 'ubuntu-sha256sums')
    return await currentUbuntuImage(url,);
  if (integrity === 'winfsp-release')
    return await currentWinFspInstaller();
  if (integrity === NIGHTLY)
    return {
      url,
      ...previous,
    };
  throw new ImageVerificationError(`Unknown verification method for ${url}.`,);
}

/**
 Check a cached download, refreshing when the existing bytes cannot be verified.
 Keep replacements at a temporary path until their complete digest agrees.
 A first ReactOS nightly is explicitly unverified and establishes only a local comparison.

 @param destPath - final cache or bake path

 @param integrity - fixed digest or publisher lookup

 @param refresh - whether to request new bytes even for an intact cache entry

 @param tag - operation that requested the file

 @param url - registry source or stable URL of the release metadata

 @returns path of checked file, or a first-observed nightly

 @throws ImageVerificationError on missing evidence or a mismatched replacement

 @example
 ```ts
 const path = await downloadIfMissing({ destPath, integrity, refresh: false, tag, url });
 ```
 */
export async function downloadIfMissing({
  destPath,
  integrity,
  refresh,
  tag,
  url,
}: {
  readonly destPath: string;
  readonly integrity: ImageDigest | MovingSource;
  readonly refresh: boolean;
  readonly tag: string;
  readonly url: string;
},): Promise<string> {
  /**
   Identify each source check in the calling operation's diagnostics.
   */
  const rl = tagged({
    tag,
    l,
  },);
  if (integrity === undefined)
    throw new ImageVerificationError(`No verification method for ${url}. Supply the publisher digest before downloading.`,);
  /**
   Every moving source publishes or records a SHA-256.
   */
  const algorithm = (typeof integrity) === 'string' ? 'sha256' : integrity.algorithm;
  /**
   Checking the bytes also catches a modified file whose name and size stayed the same.
   */
  const cached = ((!refresh) && (await pathExists(destPath,)))
    ? await fileDigest({
      path: destPath,
      algorithm,
    },)
    : undefined;
  /**
   Look for publisher evidence for exactly these bytes, or a build-specific nightly record.
   */
  const previous = (typeof integrity) === 'string'
    ? await previousDigest({
      url,
      integrity,
      ...(cached === undefined ? {} : { cached, }),
    },)
    : { digest: integrity, };
  if ((cached !== undefined) && (cached
    === previous.digest
      ?.hex)) {
    rl.info(`using ${destPath} after matching its ${algorithm} digest`,);
    return destPath;
  }
  /**
   Resolve a replacement only after giving a checked offline cache entry a chance.
   */
  const selected = await selectDownload({
    integrity,
    previous,
    url,
  },);
  if (
    (cached !== undefined) && (cached
      === selected.digest
        ?.hex)
      && ((typeof integrity) === 'string')
  ) {
    await rememberDigest({
      source: {
        url,
        integrity,
      },
      hex: cached,
    },);
    rl.info(`the existing file ${destPath} matches the published digest`,);
    return destPath;
  }
  if (cached !== undefined)
    rl.warn(`The cached file ${destPath} could not be verified. Fetching a replacement before use.`,);
  if ((integrity === NIGHTLY) && (selected.digest === undefined))
    rl.warn(`Unverified first download of ReactOS nightly ${url}. No publisher checksum is available. Recording a local digest for subsequent checks.`,);
  rl.info(`downloading ${selected.url} for ${destPath}`,);
  /**
   Accumulate the same chunks the progress writer sends to disk.
   */
  const hash = createHash(algorithm,);
  await writeCacheFileIntoPlace({
    destPath,
    write: async function download(temporaryPath,) {
      await writeWithProgress({
        destPath: temporaryPath,
        response: await downloadResponse(selected.url,),
        rl,
        onChunk: function feedDigest(bytes,) {
          hash.update(bytes,);
        },
      },);
      /**
       Compare before renaming, including on an explicit update.
       */
      const actual = hash.digest('hex',);
      if (selected.digest !== undefined)
        requireDigest({
          actual,
          expected: selected.digest,
          source: selected.url,
        },);
      else if (integrity !== NIGHTLY)
        throw new ImageVerificationError(`Missing publisher digest for ${selected.url}.`,);
      if ((typeof integrity) === 'string')
        await rememberDigest({
          source: {
            url,
            integrity,
          },
          hex: actual,
        },);
    },
  },);
  rl.info(`saved to ${destPath}`,);
  return destPath;
}

//endregion Checking downloads and existing cache entries

/**
 Ensures a cloud image or evaluation ISO is cached locally, downloading it if missing.
 Shows download progress on stderr when fetching.
 
 @param spec - Image specification from the registry
 
 @returns Absolute path to the cached image file
 
 @throws Error when the download fails
 
 @example
 ```ts
 const imagePath = await ensureImage(IMAGES['ubuntu']);
 // => ~/.cache/mvm/images/noble-server-cloudimg-amd64.img
 
 const isoPath = await ensureImage(IMAGES['windows']);
 // => ~/.cache/mvm/images/windows-server-2025-eval.iso
 ```
 */
export function ensureImage(spec: FixedImageSpec,): Promise<string> {
  return downloadIfMissing({
    destPath: join(
      IMAGES_DIR,
      spec.fileName,
    ),
    refresh: false,
    tag: ensureImage.name,
    integrity: spec.integrity,
    url: spec.url,
  },);
}

/**
 Downloads a replacement cloud image or evaluation ISO beside the cached file
 and renames it over the cached name once it is whole, so a failed or
 interrupted download leaves the image that was there whole.
 
 @param spec - Image specification from the registry
 
 @returns Absolute path to the refreshed image file
 
 @throws Error when the download fails, leaving any cached file whole
 
 @example
 ```ts
 const imagePath = await refreshImage(IMAGES['ubuntu']);
 ```
 */
export function refreshImage(spec: FixedImageSpec,): Promise<string> {
  return downloadIfMissing({
    destPath: join(
      IMAGES_DIR,
      spec.fileName,
    ),
    refresh: true,
    tag: refreshImage.name,
    integrity: spec.integrity,
    url: spec.url,
  },);
}

/**
 What checking one base image against its publisher answered.

 @example
 ```ts
 const renewal: ImageRenewal = { digest, downloaded: false, path: '/cache/image.img' };
 ```
 */
export type ImageRenewal = {
  /**
   Digest the publisher offers for the image's bytes.
   */
  readonly digest: ImageDigest;
  /**
   Whether this call downloaded a replacement for the cached file.
   */
  readonly downloaded: boolean;
  /**
   Absolute path of the cached base image.
   */
  readonly path: string;
};

/**
 Checks a cached base image against the digest its publisher offers, downloading a
 replacement only when the publisher offers other bytes or no file is cached.

 For a moving publisher the current published digest is read first, so an
 unchanged image is kept without downloading it; a fixed digest is compared with
 the cached file's own bytes. The caller decides what an unreachable publisher
 means, so this function throws rather than guessing.

 @param spec - fixed image specification from the registry

 @returns cached path, publisher digest and whether a download happened

 @throws Error when the publisher cannot be reached or the downloaded bytes disagree

 @example
 ```ts
 const renewal = await renewImageIfChanged(IMAGES['ubuntu']);
 ```
 */
export async function renewImageIfChanged(spec: FixedImageSpec,): Promise<ImageRenewal> {
  /**
   Identify this check in the caller's diagnostics.
   */
  const rl = tagged({
    tag: renewImageIfChanged.name,
    l,
  },);
  /**
   Destination path of the cached base image.
   */
  const destPath = join(
    IMAGES_DIR,
    spec.fileName,
  );
  /**
   Evidence the publisher offers for the image's current bytes.
   */
  const selected = await selectDownload({
    integrity: spec.integrity,
    previous: {},
    url: spec.url,
  },);
  if (selected.digest === undefined)
    throw new ImageVerificationError(`Missing publisher digest for ${spec.url}.`,);
  /**
   Publisher digest the cached or downloaded bytes must match.
   */
  const publishedDigest = selected.digest;
  /**
   Digest of the cached file, absent when no file is cached.
   */
  const cached = (await pathExists(destPath,))
    ? await fileDigest({
      algorithm: publishedDigest.algorithm,
      path: destPath,
    },)
    : undefined;
  if (cached === publishedDigest.hex) {
    rl.info(`publisher offers no other bytes for ${destPath}, keeping it after matching its ${publishedDigest.algorithm} digest`,);
    return {
      digest: publishedDigest,
      downloaded: false,
      path: destPath,
    };
  }
  rl.debug(
    (cached === undefined)
      ? `no cached image at ${destPath}, downloading it from ${selected.url}`
      : `publisher offers other bytes for ${destPath}, downloading a replacement from ${selected.url}`,
  );
  /**
   Accumulate the same chunks the progress writer sends to disk.
   */
  const hash = createHash(
    publishedDigest.algorithm,
  );
  await writeCacheFileIntoPlace({
    destPath,
    write: async function downloadReplacement(temporaryPath,) {
      await writeWithProgress({
        destPath: temporaryPath,
        onChunk: function feedDigest(bytes,) {
          hash.update(bytes,);
        },
        response: await downloadResponse(selected.url,),
        rl,
      },);
      /**
       Digest of the downloaded bytes, checked before publication.
       */
      const actual = hash.digest('hex',);
      requireDigest({
        actual,
        expected: publishedDigest,
        source: selected.url,
      },);
      if ((typeof spec.integrity) === 'string') {
        await rememberDigest({
          hex: actual,
          source: {
            integrity: spec.integrity,
            url: spec.url,
          },
        },);
      }
    },
  },);
  rl.info(`saved the replacement for ${destPath} from ${selected.url}`,);
  return {
    digest: publishedDigest,
    downloaded: true,
    path: destPath,
  };
}

/**
 Ensures the virtio-win ISO is cached locally, downloading it if missing.
 The virtio-win ISO contains VirtIO storage/network drivers and the QEMU
 guest agent installer, required for Windows template creation.
 
 @returns Absolute path to the cached virtio-win ISO
 
 @throws Error when the download fails
 
 @example
 ```ts
 const virtioPath = await ensureVirtioWin();
 // => ~/.cache/mvm/images/virtio-win.iso
 ```
 */
export function ensureVirtioWin(): Promise<string> {
  return downloadIfMissing({
    destPath: join(
      IMAGES_DIR,
      VIRTIO_WIN_FILENAME,
    ),
    refresh: false,
    tag: ensureVirtioWin.name,
    integrity: VIRTIO_WIN_DIGEST,
    url: VIRTIO_WIN_URL,
  },);
}

/**
 Downloads a replacement virtio-win ISO beside the cached ISO and renames it
 over the cached name once whole, so a failed or interrupted download leaves
 the cached ISO whole.
 
 @returns Absolute path to the refreshed virtio-win ISO
 
 @throws Error when the download fails, leaving any cached ISO whole
 
 @example
 ```ts
 const virtioPath = await refreshVirtioWin();
 ```
 */
export function refreshVirtioWin(): Promise<string> {
  return downloadIfMissing({
    destPath: join(
      IMAGES_DIR,
      VIRTIO_WIN_FILENAME,
    ),
    refresh: true,
    tag: refreshVirtioWin.name,
    integrity: VIRTIO_WIN_DIGEST,
    url: VIRTIO_WIN_URL,
  },);
}

/**
 Check the cached WinFsp installer or resolve a release asset and its digest together.

 @returns installer ready for the Windows provisioning step

 @throws ImageVerificationError if the release does not provide verifiable installer bytes

 @example
 ```ts
 const path = await ensureWinFsp();
 ```
 */
export function ensureWinFsp(): Promise<string> {
  return downloadIfMissing({
    destPath: join(
      IMAGES_DIR,
      WINFSP_FILENAME,
    ),
    integrity: 'winfsp-release',
    refresh: false,
    tag: ensureWinFsp.name,
    url: WINFSP_RELEASE,
  },);
}
