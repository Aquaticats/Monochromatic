/**
 Making, clearing and renewing the read-only Hyper-V base disk on a host:
 download the Ubuntu cloud image here against Canonical's checksum, convert it
 here to a dynamic VHDX, upload it, compare the host's file checksum, set it
 read-only, and remove old bases only once no child disk names them.

 @module
 */

import { stat, } from 'node:fs/promises';
import {
  readHostText,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import {
  baseFileNameAt,
  makingPathOf,
  hostPath,
  MILLISECONDS_PER_SECOND,
  parseMakingRecord,
  recordPathOf,
  type FoundBase,
  type HyperVBaseMaking,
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
} from './base-image-host.ts';
import { uploadBaseFile, } from './base-image-upload.ts';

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
 makeBase();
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
  const { size, } = await stat(converted.localPath,);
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

 @example
 ```ts
 clearHalfMade();
 ```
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
    folder,
  },);
  /**
   Candidates still standing and whole after the named clearing, or undefined
   when cleared.
   */
  const kept = await Promise.all(after.map(async function clearOne(candidate,) {
    if (isWholeBase(candidate,)) {
      return candidate;
    }
    onLine(`clearing the incomplete Hyper-V base ${candidate.fileName} on host ${alias}: its record is absent or does not match the file`,);
    await removeBase({
      alias,
      found: candidate,
    },);
    return undefined;
  },),);
  /**
   Candidates still standing and whole after the named clearing.
   */
  const whole: FoundBase[] = [];
  for (const candidate of kept) {
    if (candidate !== undefined)
      whole.push(candidate,);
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

 @example
 ```ts
 removeOldBases();
 ```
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
  await older.reduce(
    async function removeNext(
      previous,
      old,
    ) {
      await previous;
      if (old.fileName === fresh)
        return;
      if (parents.includes(old.path,)) {
        onLine(`kept the old Hyper-V base ${old.fileName} on host ${alias}: a child disk still stands on it`,);
        return;
      }
      await removeBase({
        alias,
        found: old,
      },);
      onLine(`removed the old Hyper-V base ${old.fileName} on host ${alias}`,);
    },
    Promise.resolve(),
  );
}

//endregion Making the base
