/**
 Host commands the Hyper-V base image uses on a Windows host: inspecting base
 candidates, removing one, and reading child disks' parent paths.

 @module
 */


import { HOURS_PER_DAY, } from '@monochromatic-dev/const-core/ts';

import { hostCommandFailureDetail, } from '../hosts/host-command-failure-detail.ts';
import { listHostFolder, } from '../hosts/host-files.ts';
import { runOnHost, } from '../hosts/ssh-command-run.ts';
import {
  BASE_ABSENT_WORD,
  BASE_LENGTH_PREFIX,
  BASE_WITHOUT_RECORD_WORD,
  CHILD_PARENT_PREFIX,
  childParentPathsScript,
  hashBaseScript,
  inspectBaseScript,
  markBaseReadOnlyScript,
  removeBaseScript,
} from './base-image-scripts.ts';
import {
  HYPERV_BASE_FILE_SUFFIX,
  HYPERV_BASE_LIFETIME_HOURS,
  HYPERV_BASE_MAX_AGE_DAYS,
  hostPath,
  inspectPartsOf,
  MILLISECONDS_PER_DAY,
  parseHyperVBaseRecord,
  recordPathOf,
  type FoundBase,
  type HyperVBaseRecord,
} from './base-image-facts.ts';

//region Host commands

/**
 Runs one PowerShell script as an encoded command on a Windows host.

 @param alias - SSH alias of the host

 @param script - PowerShell script text

 @param deadlineMs - how long the call may take, the configured bound when absent

 @returns status and standard output of the script

 @example
 ```ts
 const answer = await runPowerShell({
   alias: 'x13-win',
   script: "Write-Output 'ready'",
 });
 ```
 */
export async function runPowerShell({
  alias,
  deadlineMs,
  script,
}: {
  readonly alias: string;
  readonly script: string;
  readonly deadlineMs?: number;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
}> {
  return await runOnHost({
    alias,
    ...(deadlineMs === undefined ? {} : { deadlineMs, }),
    words: [
      'powershell',
      '-NoProfile',
      '-NonInteractive',
      '-EncodedCommand',
      Buffer.from(
        script,
        'utf16le',
      )
        .toString('base64',),
    ],
  },);
}

/**
 Reads the record and length of one base candidate from the host.

 @param alias - SSH alias of the host

 @param fileName - base disk file name

 @param folder - base folder on the host

 @returns the candidate with its whole-ness known

 @example
 ```ts
 const found = await inspectCandidate({
   alias: 'x13-win',
   fileName: 'ubuntu-24.04-amd64-20260102T030405Z.vhdx',
   folder: 'C:\\ProgramData\\mvm\\base',
 });
 ```
 */
export async function inspectCandidate({
  alias,
  fileName,
  folder,
}: {
  readonly alias: string;
  readonly fileName: string;
  readonly folder: string;
},): Promise<FoundBase> {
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
   What the inspect script answered.
   */
  const answer = await runPowerShell({
    alias,
    script: inspectBaseScript({
      file: path,
      recordPath,
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`inspecting the Hyper-V base ${fileName} on host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
  /**
   Header word and record text of the answer.
   */
  const {
    header,
    rest,
  } = inspectPartsOf(answer.stdout,);
  if ((header === BASE_ABSENT_WORD) || (header === BASE_WITHOUT_RECORD_WORD)) {
    return {
      fileName,
      path,
      recordPath,
    };
  }
  if (!header.startsWith(BASE_LENGTH_PREFIX,)) {
    throw new Error(`inspecting the Hyper-V base ${fileName} on host ${alias} printed no length line`,);
  }
  /**
   Length the host read for the base disk.
   */
  const size = Number(
    header
      .slice(BASE_LENGTH_PREFIX.length,),
  );
  /**
   Record the host's record file held, when it parsed.
   */
  const record = parseHyperVBaseRecord(rest,);
  return {
    fileName,
    path,
    recordPath,
    ...((typeof record) === 'symbol' ? {} : { record, }),
    ...(Number.isInteger(size,) ? { size, } : {}),
  };
}

/**
 Whether a found base is there and whole: its record parses, the disk file
 stands, and its length matches the length checked when it was made.

 @param found - base found on the host

 @returns whether it is whole

 @example
 ```ts
 isWholeBase({
   fileName: 'ubuntu-24.04-amd64.vhdx',
   path: 'C:\\ProgramData\\mvm\\base\\ubuntu-24.04-amd64.vhdx',
   recordPath: 'C:\\ProgramData\\mvm\\base\\ubuntu-24.04-amd64.vhdx.json',
   size: 4096,
 }); // false without a matching record
 ```
 */
export function isWholeBase(found: FoundBase,): boolean {
  if (found.record === undefined)
    return false;
  if ((found.record
    .fileName
    !== found.fileName)
    || (found.record
      .sha256
      === ''))
    return false;
  return found.size
    === found.record
      .size;
}

/**
 Whether a whole base is older than the renewal age.

 @param now - moment to judge age at

 @param record - record of the base

 @returns whether it is older than {@link HYPERV_BASE_MAX_AGE_DAYS}

 @example
 ```ts
 isStaleBase({
   now: new Date('2026-03-01T00:00:00Z'),
   record: {
     fileName: 'ubuntu-24.04-amd64.vhdx',
     madeAt: '2026-01-01T00:00:00.000Z',
     sha256: 'abc123',
     size: 4096,
   },
 }); // true after 30 days
 ```
 */
export function isStaleBase({
  now,
  record,
}: {
  readonly now: number;
  readonly record: HyperVBaseRecord;
},): boolean {
  return (now - Date.parse(record.madeAt,))
    > (HYPERV_BASE_LIFETIME_HOURS * (MILLISECONDS_PER_DAY / HOURS_PER_DAY));

}

/**
 Reads every base candidate in mvm's base folder on one host.

 @param alias - SSH alias of the host

 @param folder - base folder path on the host

 @param filePrefix - disk file name prefix to keep, every `.vhdx` when absent

 @returns candidates in the order the host listed them

 @example
 ```ts
 const bases = await listBaseCandidates({
   alias: 'x13-win',
   folder: 'C:\\ProgramData\\mvm\\base',
 });
 ```
 */
export async function listBaseCandidates({
  alias,
  filePrefix,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly filePrefix?: string;
},): Promise<readonly FoundBase[]> {
  /**
   Entry names of the base folder.
   */
  const entries = await listHostFolder({
    alias,
    os: 'windows',
    path: folder,
  },);
  /**
   Base disk file names in the folder.
   */
  const files = entries.filter(function isDisk(entry,) {
    if (!entry.endsWith(HYPERV_BASE_FILE_SUFFIX,))
      return false;
    return (filePrefix === undefined) || entry.startsWith(filePrefix,);
  },);
  /**
   Candidates inspected on the host.
   */
  const candidates: FoundBase[] = [];
  for (const fileName of files) {
    candidates.push(
      // oxlint-disable-next-line no-await-in-loop -- one candidate inspected at a time
      await inspectCandidate({
        alias,
        fileName,
        folder,
      },),
    );
  }
  return candidates;
}

/**
 Removes one base disk and its record on the host.

 @param alias - SSH alias of the host

 @param found - base to remove

 @example
 ```ts
 await removeBase({
   alias: 'x13-win',
   found: {
     fileName: 'old.vhdx',
     path: 'C:\\ProgramData\\mvm\\base\\old.vhdx',
     recordPath: 'C:\\ProgramData\\mvm\\base\\old.vhdx.json',
   },
 });
 ```
 */
export async function removeBase({
  alias,
  found,
}: {
  readonly alias: string;
  readonly found: FoundBase;
},): Promise<void> {
  /**
   What the remove script answered.
   */
  const answer = await runPowerShell({
    alias,
    script: removeBaseScript({
      file: found.path,
      recordPath: found.recordPath,
    },),
  },);
  if ((answer.status !== 0)
    || answer.stdout
      .includes('BASE_LEFT',)) {
    throw new Error(`removing the Hyper-V base ${found.fileName} on host ${alias} left it in place`,);
  }
}

/**
 Lists the `ParentPath` values of every VHDX disk under mvm's folder on the
 host.

 @param alias - SSH alias of the host

 @param root - mvm's folder on the host

 @returns every parent path a child disk names

 @example
 ```ts
 const parents = await childParentPaths({
   alias: 'x13-win',
   root: 'C:\\ProgramData\\mvm',
 });
 ```
 */
export async function childParentPaths({
  alias,
  root,
}: {
  readonly alias: string;
  readonly root: string;
},): Promise<readonly string[]> {
  /**
   What the child script answered.
   */
  const answer = await runPowerShell({
    alias,
    script: childParentPathsScript({ root, },),
  },);
  if (answer.status !== 0) {
    throw new Error(`reading the child disks under ${root} on host ${alias} failed with status ${String(answer.status,)}${hostCommandFailureDetail(answer,)}`,);
  }
  return answer.stdout
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function isParent(line,) {
      return line.startsWith(CHILD_PARENT_PREFIX,);
    },)
    .map(function parentPath(line,) {
      return line.slice(CHILD_PARENT_PREFIX.length,);
    },);
}

/**
 Hashes one base disk on the host.

 @param alias - SSH alias of the host

 @param file - base disk path

 @param deadlineMs - how long hashing may take, the configured bound when absent

 @returns lower-case SHA-256 text the host printed

 @throws Error when the host could not hash the file

 @example
 ```ts
 const sha256 = await hashBaseOnHost({
   alias: 'x13-win',
   file: 'C:\\ProgramData\\mvm\\base\\ubuntu-24.04-amd64.vhdx',
 });
 ```
 */
export async function hashBaseOnHost({
  alias,
  deadlineMs,
  file,
}: {
  readonly alias: string;
  readonly file: string;
  readonly deadlineMs?: number;
},): Promise<string> {
  /**
   What the hash script answered.
   */
  const hashed = await runPowerShell({
    alias,
    ...(deadlineMs === undefined ? {} : { deadlineMs, }),
    script: hashBaseScript({ file, },),
  },);
  if (hashed.status !== 0) {
    throw new Error(`the Hyper-V base ${file} could not be hashed on host ${alias} (status ${String(hashed.status,)})`,);
  }
  return hashed.stdout
    .trim()
    .toLowerCase();
}

/**
 Sets the read-only attribute on a finished base disk on the host.

 @param alias - SSH alias of the host

 @param file - base disk path

 @param deadlineMs - how long the host may take, the configured bound when absent

 @example
 ```ts
 await markReadOnlyOnHost({
   alias: 'x13-win',
   file: 'C:\\ProgramData\\mvm\\base\\ubuntu-24.04-amd64.vhdx',
 });
 ```
 */
export async function markReadOnlyOnHost({
  alias,
  deadlineMs,
  file,
}: {
  readonly alias: string;
  readonly file: string;
  readonly deadlineMs?: number;
},): Promise<void> {
  await runPowerShell({
    alias,
    ...(deadlineMs === undefined ? {} : { deadlineMs, }),
    script: markBaseReadOnlyScript({ file, },),
  },);
}


/**
 Whether a plain base is older than the plain renewal age of 30 days.

 @param now - moment to judge age at

 @param record - record of the plain base

 @returns whether it is older than {@link HYPERV_BASE_MAX_AGE_DAYS}

 @example
 ```ts
 isStalePlainBase({ now: Date.now(), record });
 ```
 */
export function isStalePlainBase({
  now,
  record,
}: {
  readonly now: number;
  readonly record: HyperVBaseRecord;
},): boolean {
  return (now - Date.parse(record.madeAt,))
    > (HYPERV_BASE_MAX_AGE_DAYS * MILLISECONDS_PER_DAY);
}

//endregion Host commands


export { uploadBaseFile, } from './base-image-upload.ts';
