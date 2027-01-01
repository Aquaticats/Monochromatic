/**
 Making, clearing and renewing the read-only Hyper-V base disk on a host:
 download the Ubuntu cloud image here against Canonical's checksum, convert it
 here to a dynamic VHDX, upload it, compare the host's file checksum, set it
 read-only, and remove old bases only once no child disk names them.

 @module
 */

import { stat, } from 'node:fs/promises';

import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';
import {
  readHostText,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import {
  baseFileNameAt,
  makingPathOf,
  hostPath,
  parseMakingRecord,
  recordPathOf,
  type FoundBase,
  type HyperVBaseMaking,
  MILLISECONDS_PER_SECOND,
  type HyperVBaseRecord,
} from './base-image-facts.ts';
import { convertedBaseHere, } from './base-image-conversion.ts';
import {
  childParentPaths,
  hashBaseOnHost,
  isWholeBase,
  listBaseCandidates,
  markReadOnlyOnHost,
  removeBase,
  uploadBaseFile,
} from './base-image-host.ts';

//region Constants

//endregion Constants

//region Making the base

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

 @example
 ```ts
 const basePath = await makeBase({
   alias: 'x13-win',
   cloudImage: 'https://cloud-images.ubuntu.com/resolute/current/resolute-server-cloudimg-amd64.img',
   folder: 'C:\\ProgramData\\mvm\\base',
   now: new Date('2026-01-02T03:04:05.000Z'),
   onLine: function say(line) { console.log(line); },
 });
 ```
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
  const fileName = baseFileNameAt({ madeAt: new Date(now,) },);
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
  /**
   Checksum of the host's file.
   */
  const hostSha = await (async function hashed(): Promise<string> {
    try {
      return await hashBaseOnHost({
        alias,
        file: path,
      },);
    }
    catch (error: unknown) {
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
    }
  })();
  if (hostSha
    !== converted.sha256
      .toLowerCase()) {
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
  const {size} = (await stat(converted.localPath,));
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
    sourceDigest: converted.sourceDigest,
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

 @param filePrefix - disk file name prefix to keep, every `.vhdx` when absent

 @returns the bases still standing and whole afterwards

 @example
 ```ts
 const whole = await clearHalfMade({
   alias: 'x13-win',
   folder: 'C:\\ProgramData\\mvm\\base',
   onLine: function say(line) { console.log(line); },
 });
 ```
 */
export async function clearHalfMade({
  alias,
  filePrefix,
  folder,
  onLine,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly onLine: (line: string,) => void;
  readonly filePrefix?: string;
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
    ...(filePrefix === undefined ? {} : { filePrefix, }),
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
    const named = ((typeof making) === 'symbol')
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
      const deadAt = ((typeof making) === 'symbol')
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
    ...(filePrefix === undefined ? {} : { filePrefix, }),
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
    // oxlint-disable-next-line no-await-in-loop -- serial loop waits for each step before the next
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

 @param freshIsPlain - whether that base holds no dev tools, so no older plain base is needed for the next bake

 @param keepingDigest - recipe digest of this checkout; a young base of another recipe stays

 @param older - whole bases that stood before it

 @param root - mvm's folder on the host

 @param onLine - one-line progress sink

 @example
 ```ts
 await removeOldBases({
   alias: 'x13-win',
   fresh: 'ubuntu-26.04-amd64-20260102T030405Z.vhdx',
   freshIsPlain: true,
   older: [],
   onLine: function say(line) { console.log(line); },
   root: 'C:\\ProgramData\\mvm',
 });
 ```
 */
export async function removeOldBases({
  alias,
  fresh,
  freshIsPlain,
  older,
  keepingDigest,
  onLine,
  root,
}: {
  readonly alias: string;
  readonly fresh: string;
  readonly freshIsPlain: boolean;
  readonly keepingDigest?: string;
  readonly older: readonly FoundBase[];
  readonly onLine: (line: string,) => void;
  readonly root: string;
},): Promise<void> {
  if (older.length === 0)
    return;
  /**
   Newest plain base among the older bases, spared for the next bake; none when the fresh base is the plain one.
   */
  const newestPlain = older
    .filter(function plainOnly(old,) {
      return (!freshIsPlain) && (old.record
        ?.digest
        === undefined);
    },)
    .toSorted(function newestFirst(
      left,
      right,
    ) {
      /**
       Record of the right base, when one stands.
       */
      const rightRecord = right.record;
      /**
       Moment the right base was made, as text.
       */
      const rightSaved = (rightRecord === undefined) ? '' : rightRecord.madeAt;
      /**
       Record of the left base, when one stands.
       */
      const leftRecord = left.record;
      /**
       Moment the left base was made, as text.
       */
      const leftSaved = (leftRecord === undefined) ? '' : leftRecord.madeAt;
      return Date.parse(rightSaved,) - Date.parse(leftSaved,);
    },)
    .at(0,);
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
    if (old.fileName === newestPlain?.fileName) {
      onLine(`kept the newest plain Hyper-V base ${old.fileName} on host ${alias}`,);
      continue;
    }
    /**
     Record of the old base, when it has one.
     */
    const oldRecord = old.record;
    /**
     Whether the old base is a tool base of another recipe younger than a day.
     */
    const otherRecipeYoung = (oldRecord?.digest !== undefined)
      && (keepingDigest !== undefined)
      && (oldRecord.digest !== keepingDigest)
      && ((Date.now() - Date.parse(oldRecord.madeAt,)) < MS_PER_DAY);
    if (otherRecipeYoung) {
      onLine(`kept the young Hyper-V base ${old.fileName} of another recipe on host ${alias}`,);
      continue;
    }
    if (parents.includes(old.path,)) {
      onLine(`kept the old Hyper-V base ${old.fileName} on host ${alias}: a child disk still stands on it`,);
      continue;
    }
    // oxlint-disable-next-line no-await-in-loop -- serial loop waits for each step before the next
    await removeBase({
      alias,
      found: old,
    },);
    onLine(`removed the old Hyper-V base ${old.fileName} on host ${alias}`,);
  }
}

//endregion Making the base
