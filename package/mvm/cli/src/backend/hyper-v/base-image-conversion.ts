/**
 Downloads the Ubuntu 24.04 amd64 cloud image, checks it against Canonical's
 checksum, and converts it here to a dynamic VHDX.

 @module
 */

import {
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { IMAGES_DIR, } from '../../config.ts';
import { downloadIfMissing, } from '../../image.ts';
import { qemuImg, } from '../../qemu-img.ts';
import { IMAGES, } from '../../registry.ts';
import { fileDigest, } from '../../verify-image-download.ts';
import { writeCacheFileIntoPlace, } from '../../write-cache-file-into-place.ts';
import { HYPERV_BASE_IMAGE_URL_ENV, } from './base-image-facts.ts';

//region Constants

/**
 Cloud image file name of the Ubuntu 24.04 amd64 cloud image.
 */
const UBUNTU_CLOUD_IMAGE_FILE_NAME = 'noble-server-cloudimg-amd64.img';

/**
 Local file name of the converted dynamic VHDX kept in mvm's image cache.
 */
const LOCAL_VHDX_FILE_NAME = 'hyper-v-ubuntu-24.04-amd64.vhdx';

/**
 Block size of the dynamic VHDX conversion, the one the trial converted with
 in `doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md`.
 */
const VHDX_BLOCK_SIZE = '2M';

/**
 Sparse step of the qcow2 to raw conversion, the one the trial converted with.
 */
const RAW_CONVERT_SPARSE_STEP = '4k';

//endregion Constants

//region Conversion

/**
 Address of the Ubuntu 24.04 amd64 cloud image, the environment's own when it
 names one.

 @returns image address

 @example
 ```ts
 const imageUrl = cloudImageUrl(); // Ubuntu 24.04 amd64 cloud image address
 ```
 */
export function cloudImageUrl(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[HYPERV_BASE_IMAGE_URL_ENV] ?? '').trim();
  if (override !== '')
    return override;
  /**
   Registry entry of the Ubuntu cloud image.
   */
  const spec = IMAGES.ubuntu;
  if ((spec === undefined) || (spec.osFamily !== 'linux'))
    throw new Error('the image registry has no Ubuntu Linux image entry',);
  return spec.url;
}

/**
 Downloads and checks Canonical's cloud image, and converts it here to a dynamic
 VHDX, reusing a conversion already cached locally.

 @param cloudImage - address of the cloud image

 @returns local path of the converted VHDX and its SHA-256

 @example
 ```ts
 const { localPath, sha256 } = await convertedBaseHere({
   cloudImage: 'https://cloud-images.ubuntu.com/noble/current/noble-server-cloudimg-amd64.img',
 });
 ```
 */
export async function convertedBaseHere({ cloudImage, }: { readonly cloudImage: string; },): Promise<{
  readonly localPath: string;
  readonly sha256: string;
}> {
  /**
   Checked cloud image in mvm's image cache.
   */
  const source = await downloadIfMissing({
    destPath: join(
      IMAGES_DIR,
      UBUNTU_CLOUD_IMAGE_FILE_NAME,
    ),
    integrity: 'ubuntu-sha256sums',
    refresh: false,
    tag: 'hyperVBaseOf',
    url: cloudImage,
  },);
  /**
   Converted dynamic VHDX in mvm's image cache.
   */
  const localPath = join(
    IMAGES_DIR,
    LOCAL_VHDX_FILE_NAME,
  );
  await writeCacheFileIntoPlace({
    destPath: localPath,
    write: async function convert(temporaryPath,) {
      /**
       Raw intermediate of the conversion, beside the temporary VHDX.
       */
      const rawPath = `${temporaryPath}.raw`;
      try {
        await qemuImg({
          args: [
            'convert',
            '-f',
            'qcow2',
            '-O',
            'raw',
            '-S',
            RAW_CONVERT_SPARSE_STEP,
            source,
            rawPath,
          ],
        },);
      }
      catch (error: unknown) {
        await rm(
          rawPath,
          { force: true, },
        );
        throw error;
      }
      try {
        await qemuImg({
          args: [
            'convert',
            '-f',
            'raw',
            '-O',
            'vhdx',
            '-o',
            `subformat=dynamic,block_size=${VHDX_BLOCK_SIZE}`,
            rawPath,
            temporaryPath,
          ],
        },);
      }
      catch (error: unknown) {
        await rm(
          rawPath,
          { force: true, },
        );
        throw error;
      }
      await rm(
        rawPath,
        { force: true, },
      );
    },
  },);
  return {
    localPath,
    sha256: await fileDigest({
      algorithm: 'sha256',
      path: localPath,
    },),
  };
}

//endregion Conversion
