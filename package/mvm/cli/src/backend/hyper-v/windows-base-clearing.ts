/**
 Clearing what a Windows base maker that died left, from the paths its making
 record names and nothing else.

 @module
 */

import {
  readHostText,
  removeHostFile,
} from '../hosts/host-files.ts';
import {
  hostPath,
  makingPathOf,
  parseMakingRecord,
  recordPathOf,
  type FoundBase,
} from './base-image-facts.ts';
import {
  inspectCandidate,
  isWholeBase,
  listBaseCandidates,
} from './base-image-host.ts';
import {
  HYPERV_WINDOWS_BASE_FILE_PREFIX,
  windowsToolsMakingPathOf,
} from './windows-base-facts.ts';
import { giveBackWindowsAttempt, } from './windows-base-attempt.ts';

//region Clearing a killed tools bake

/**
 Clears what a killed Windows dev-tools base bake left, using only the paths its
 own making record names, and removes that record.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param onLine - one-line progress sink

 @example
 ```ts
 await clearWindowsToolsLeftovers({ alias: 'win-host', folder: 'C:\\ProgramData\\mvm\\base', onLine: function say(line) { console.log(line); } });
 ```
 */
export async function clearWindowsToolsLeftovers({
  alias,
  folder,
  onLine,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly onLine: (line: string,) => void;
},): Promise<void> {
  /**
   Making record text of the dev-tools bake, empty when none stands.
   */
  const makingText = await readHostText({
    alias,
    os: 'windows',
    path: windowsToolsMakingPathOf(folder,),
  },);
  if (makingText === '')
    return;
  /**
   Parsed making record, or its sentinel when damaged.
   */
  const making = parseMakingRecord(makingText,);
  if ((typeof making) === 'symbol') {
    onLine(`clearing a half-baked Windows dev-tools base on host ${alias}: a bake died and left a damaged making record`,);
  }
  else {
    /**
     Path of the base the dead bake named.
     */
    const namedPath = hostPath({
      parts: [making.fileName,],
      root: folder,
    },);
    /**
     Candidate of the named base on the host, whole or not.
     */
    const named = await inspectCandidate({
      alias,
      fileName: making.fileName,
      folder,
    },);
    /**
     Whether the named base stood whole with its record.
     */
    const whole = isWholeBase(named,);
    if (whole) {
      onLine(`kept the whole Windows dev-tools base ${making.fileName} on host ${alias} while clearing a bake's record`,);
    }
    else {
      onLine(`clearing the half-baked Windows dev-tools base ${making.fileName} on host ${alias}: a bake at ${making.startedAt} died before it finished`,);
    }
    await giveBackWindowsAttempt({
      alias,
      folder,
      onLine,
      paths: {
        ...(making.answerPath === undefined ? {} : { answerPath: making.answerPath, }),
        ...(making.diskPath === undefined ? {} : { diskPath: making.diskPath, }),
        ...(making.efiFolder === undefined ? {} : { efiFolder: making.efiFolder, }),
        ...(whole
          ? {}
          : {
            finalPath: namedPath,
            recordPath: recordPathOf(namedPath,),
          }),
        ...(making.isoPath === undefined ? {} : { isoPath: making.isoPath, }),
        ...(making.machineFolder === undefined ? {} : { machineFolder: making.machineFolder, }),
        ...(making.windowsFolder === undefined ? {} : { windowsFolder: making.windowsFolder, }),
        ...(making.workFolder === undefined ? {} : { workFolder: making.workFolder, }),
      },
    },);
  }
  await removeHostFile({
    alias,
    os: 'windows',
    path: windowsToolsMakingPathOf(folder,),
  },);
}

//endregion Clearing a killed tools bake

//region Clearing a killed maker

/**
 Clears what a Windows base maker that died left, using only the paths its
 making record names: mounted disks and the ISO are given back and the named
 work folder, machine, answer file and unfinished base disk are removed. A base
 whose record is whole is left alone, and no file the record does not name is
 touched.

 @param alias - SSH alias of the host

 @param folder - base folder on the host

 @param onLine - one-line progress sink

 @returns whole Windows bases still standing afterwards

 @example
 ```ts
 const whole = await clearWindowsBaseLeftovers({ alias: 'win-host', folder: 'C:\\ProgramData\\mvm\\base', onLine: function say(line) { console.log(line); } });
 ```
 */
export async function clearWindowsBaseLeftovers({
  alias,
  folder,
  onLine,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly onLine: (line: string,) => void;
},): Promise<readonly FoundBase[]> {
  await clearWindowsToolsLeftovers({
    alias,
    folder,
    onLine,
  },);
  /**
   Making record text, empty when none stands.
   */
  const makingText = await readHostText({
    alias,
    os: 'windows',
    path: makingPathOf(folder,),
  },);
  if (makingText !== '') {
    /**
     Parsed making record, or its sentinel when damaged.
     */
    const making = parseMakingRecord(makingText,);
    if ((typeof making) === 'symbol') {
      onLine(`clearing a half-made Windows base on host ${alias}: a maker died and left a damaged making record`,);
    }
    else {
      /**
       Path of the base the dead maker named.
       */
      const namedPath = hostPath({
        parts: [making.fileName,],
        root: folder,
      },);
      /**
       Candidate of the named base on the host, whole or not.
       */
      const named = await inspectCandidate({
        alias,
        fileName: making.fileName,
        folder,
      },);
      /**
       Whether the named base stood whole with its record.
       */
      const whole = isWholeBase(named,);
      if (whole) {
        onLine(`kept the whole Windows base ${making.fileName} on host ${alias} while clearing a maker's record`,);
      }
      else {
        onLine(`clearing the half-made Windows base ${making.fileName} on host ${alias}: a maker at ${making.startedAt} died before it finished`,);
      }
      await giveBackWindowsAttempt({
        alias,
        folder,
        onLine,
        paths: {
          ...(making.answerPath === undefined ? {} : { answerPath: making.answerPath, }),
          ...(making.diskPath === undefined ? {} : { diskPath: making.diskPath, }),
          ...(making.efiFolder === undefined ? {} : { efiFolder: making.efiFolder, }),
          ...(whole
            ? {}
            : {
              finalPath: namedPath,
              recordPath: recordPathOf(namedPath,),
            }),
          ...(making.isoPath === undefined ? {} : { isoPath: making.isoPath, }),
          ...(making.machineFolder === undefined ? {} : { machineFolder: making.machineFolder, }),
          ...(making.windowsFolder === undefined ? {} : { windowsFolder: making.windowsFolder, }),
          ...(making.workFolder === undefined ? {} : { workFolder: making.workFolder, }),
        },
      },);
    }
    await removeHostFile({
      alias,
      os: 'windows',
      path: makingPathOf(folder,),
    },);
  }
  /**
   Windows base candidates standing after the named cleanup.
   */
  const remaining = await listBaseCandidates({
    alias,
    filePrefix: HYPERV_WINDOWS_BASE_FILE_PREFIX,
    folder,
  },);
  return remaining.filter(function wholeOnly(candidate,) {
    return isWholeBase(candidate,);
  },);
}

//endregion Clearing a killed maker
