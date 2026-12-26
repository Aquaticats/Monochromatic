/**
 Making, clearing and renewing the read-only Hyper-V base disk on a host:
 download the Ubuntu cloud image here against Canonical's checksum, convert it
 here to a dynamic VHDX, upload it, compare the host's file checksum, set it
 read-only, and remove old bases only once no child disk names them.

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
import {
  IMAGES,
  type LinuxImageSpec,
} from '../../registry.ts';
import { fileDigest, } from '../../verify-image-download.ts';
import { writeCacheFileIntoPlace, } from '../../write-cache-file-into-place.ts';
import {
  readHostText,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import {
  baseFileNameAt,
  HYPERV_BASE_IMAGE_URL_ENV,
  makingPathOf,
  hostPath,
  parseMakingRecord,
  recordPathOf,
  type FoundBase,
  type HyperVBaseMaking,
  type HyperVBaseRecord,
} from './base-image-facts.ts';
import {
  childParentPaths,
  hashBaseOnHost,
  isWholeBase,
  listBaseCandidates,
  markReadOnlyOnHost,
  removeBase,
  uploadBaseFile,
} from './base-image-host.ts';
import { MILLISECONDS_PER_SECOND, } from './base-image-facts.ts';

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

//region Making the base

/**
 Address of the Ubuntu 24.04 amd64 cloud image, the environment's own when it
 names one.

 @returns image address
 */
export function cloudImageUrl(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[HYPERV_BASE_IMAGE_URL_ENV] ?? '').trim();
  if (override !== '')
    return override;
  return (IMAGES['ubuntu'] as LinuxImageSpec).url;
}

/**
 Downloads and checks Canonical's cloud image, and converts it here to a dynamic
 VHDX, reusing a conversion already cached locally.

 @param cloudImage - address of the cloud image

 @returns local path of the converted VHDX and its SHA-256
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
      /**
       Removes the raw intermediate after either step.
       */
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
      },)
        .catch(async function removeAndRethrow(error: unknown,) {
          await rm(
            rawPath,
            { force: true, },
          );
          throw error;
        },);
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
      },)
        .catch(async function removeAndRethrow(error: unknown,) {
          await rm(
            rawPath,
            { force: true, },
          );
          throw error;
        },);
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

/**
 Makes one base on the host under the hold: writes the making record, uploads
 the converted VHDX, compares the host's file checksum with the conversion's,
 sets it read-only, writes its record, and removes the making record.

 @param alias - SSH alias of the host

 @param cloudImage - address of the cloud image

 @param folder - base folder on the host

 @param now - moment the base is made

 @param onLine - one-line progress sink

 @returns the base path on the host
 */
export async function makeBase({
  alias,
  cloudImage,
  folder,
  now,
  onLine,
}: {
  readonly alias: string;
  readonly cloudImage: string;
  readonly folder: string;
  readonly now: number;
  readonly onLine: (line: string,) => void;
},): Promise<string> {
  /**
   Moment the making began.
   */
  const startedAt = Date.now();
  /**
   File name of this base.
   */
  const fileName = baseFileNameAt(new Date(now,),);
  /**
   Base disk path on the host.
   */
  const path = hostPath({
    parts: [fileName,],
    root: folder,
  },);
  /**
   Record path on the host.
   */
  const recordPath = recordPathOf(path,);
  /**
   Making record path on the host.
   */
  const makingPath = makingPathOf(folder,);
  onLine(`making the Hyper-V base ${fileName} on host ${alias}`,);
  /**
   Making record as written before any upload.
   */
  const making: HyperVBaseMaking = {
    fileName,
    startedAt: new Date(startedAt,)
      .toISOString(),
  };
  await writeHostText({
    alias,
    os: 'windows',
    path: makingPath,
    text: JSON.stringify(making,),
  },);
  /**
   Converted VHDX here and its checksum.
   */
  const converted = await convertedBaseHere({ cloudImage, },);
  await uploadBaseFile({
    alias,
    localPath: converted.localPath,
    remotePath: path,
  },);
  /**
   Checksum of the host's file, when it could be hashed.
   */
  const hostSha = await hashBaseOnHost({
    alias,
    file: path,
  },)
    .catch(async function hashFailed(error: unknown,) {
      await removeBase({
        alias,
        found: {
          fileName,
          path,
          recordPath,
        },
      },);
      await removeHostFile({
        alias,
        os: 'windows',
        path: makingPath,
      },);
      throw new Error(
        `the Hyper-V base ${fileName} uploaded to host ${alias} could not be hashed there, so it was removed: ${String(error,)}`,
        { cause: error, },
      );
    },);
  if (hostSha !== converted.sha256.toLowerCase()) {
    await removeBase({
      alias,
      found: {
        fileName,
        path,
        recordPath,
      },
    },);
    await removeHostFile({
      alias,
      os: 'windows',
      path: makingPath,
    },);
    throw new Error(`checksum mismatch for the Hyper-V base ${fileName} on host ${alias}: converted ${converted.sha256}, there ${hostSha}; the base was removed`,);
  }
  /**
   Finished base file's length here, the length the record keeps.
   */
  const size = (await stat(converted.localPath,)).size;
  await markReadOnlyOnHost({
    alias,
    file: path,
  },);
  /**
   Record of the finished base.
   */
  const record: HyperVBaseRecord = {
    fileName,
    madeAt: new Date(now,)
      .toISOString(),
    sha256: converted.sha256,
    size,
  };
  await writeHostText({
    alias,
    os: 'windows',
    path: recordPath,
    text: JSON.stringify(record,),
  },);
  await removeHostFile({
    alias,
    os: 'windows',
    path: makingPath,
  },);
  /**
   How long the making took, to one decimal place.
   */
  const seconds = ((Date.now() - startedAt) / MILLISECONDS_PER_SECOND)
    .toFixed(
      1,
    );
  onLine(`made the Hyper-V base ${fileName} on host ${alias} in ${seconds} s`,);
  return path;
}

/**
 Clears what a maker that died left: the making record, the base disk it names
 when its record is absent or damaged, and any base disk standing without a
 whole record. Every state cleared is named in one line.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param onLine - one-line progress sink

 @returns the bases still standing and whole afterwards
 */
export async function clearHalfMade({
  alias,
  folder,
  onLine,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly onLine: (line: string,) => void;
},): Promise<readonly FoundBase[]> {
  /**
   Making record text, empty when none stands.
   */
  const makingText = await readHostText({
    alias,
    os: 'windows',
    path: makingPathOf(folder,),
  },);
  /**
   Candidate bases before clearing.
   */
  const candidates = await listBaseCandidates({
    alias,
    folder,
  },);
  if (makingText !== '') {
    /**
     Parsed making record, or its sentinel when damaged.
     */
    const making = parseMakingRecord(makingText,);
    /**
     Base the dead maker named, when its record is readable.
     */
    const named = (typeof making === 'symbol')
      ? undefined
      : candidates.find(function sameName(candidate,) {
        return candidate.fileName === making.fileName;
      },);
    if (named === undefined) {
      onLine(`clearing a half-made Hyper-V base on host ${alias}: a maker died and left its making record`,);
    }
    else if (!isWholeBase(named,)) {
      /**
       Time the dead maker started, when its record was readable.
       */
      const deadAt = (typeof making === 'symbol')
        ? 'an unknown time'
        : making.startedAt;
      onLine(`clearing the half-made Hyper-V base ${named.fileName} on host ${alias}: a maker at ${deadAt} died before it finished`,);
      await removeBase({
        alias,
        found: named,
      },);
    }
    await removeHostFile({
      alias,
      os: 'windows',
      path: makingPathOf(folder,),
    },);
  }
  /**
   Candidate bases standing after the named clearing.
   */
  const after = await listBaseCandidates({
    alias,
    folder,
  },);
  /**
   Candidates still standing and whole after the named clearing.
   */
  const whole: FoundBase[] = [];
  for (const candidate of after) {
    if (isWholeBase(candidate,)) {
      whole.push(candidate,);
      continue;
    }
    onLine(`clearing the incomplete Hyper-V base ${candidate.fileName} on host ${alias}: its record is absent or does not match the file`,);
    await removeBase({
      alias,
      found: candidate,
    },);
  }
  return whole;
}

/**
 Removes every whole base older than the fresh one once no child disk under
 mvm's folder names it as its parent, naming what is removed and what stays.

 @param alias - SSH alias of the host

 @param fresh - file name of the base that just stood

 @param older - whole bases that stood before it

 @param root - mvm's folder on the host

 @param onLine - one-line progress sink
 */
export async function removeOldBases({
  alias,
  fresh,
  older,
  onLine,
  root,
}: {
  readonly alias: string;
  readonly fresh: string;
  readonly older: readonly FoundBase[];
  readonly onLine: (line: string,) => void;
  readonly root: string;
},): Promise<void> {
  if (older.length === 0)
    return;
  /**
   Parent paths every child disk under mvm's folder names.
   */
  const parents = await childParentPaths({
    alias,
    root,
  },);
  for (const old of older) {
    if (old.fileName === fresh)
      continue;
    if (parents.includes(old.path,)) {
      onLine(`kept the old Hyper-V base ${old.fileName} on host ${alias}: a child disk still stands on it`,);
      continue;
    }
    await removeBase({
      alias,
      found: old,
    },);
    onLine(`removed the old Hyper-V base ${old.fileName} on host ${alias}`,);
  }
}

//endregion Making the base
