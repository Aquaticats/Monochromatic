/**
 Host commands the Hyper-V base image uses on a Windows host: inspecting base
 candidates, removing one, reading child disks' parent paths, and copying the
 converted VHDX there over `scp`.

 @module
 */

import nanoSpawn, { SubprocessError, } from 'nano-spawn';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { parseToolCommand, } from '../../libvirt-tools.ts';
import { listHostFolder, } from '../hosts/host-files.ts';
import {
  hostKeptOptions,
} from '../hosts/ssh-command.ts';
import { runOnHost, } from '../hosts/ssh-command-run.ts';
import {
  hostSocketFolder,
  hostSocketPath,
  NO_HOST_SOCKET_FOLDER,
} from '../hosts/socket.ts';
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
  HOST_SCP_COMMAND_ENV,
  HYPERV_BASE_FILE_SUFFIX,
  HYPERV_BASE_MAX_AGE_DAYS,
  hostPath,
  inspectPartsOf,
  MILLISECONDS_PER_DAY,
  parseHyperVBaseRecord,
  recordPathOf,
  type FoundBase,
  type HyperVBaseRecord,
} from './base-image-facts.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Longest an upload of the base to a host may take before it is ended.
 */
const UPLOAD_TIMEOUT_MS = 1_800_000;

//endregion Constants

//region Host commands

/**
 Runs one PowerShell script as an encoded command on a Windows host.

 @param alias - SSH alias of the host

 @param script - PowerShell script text

 @returns status and standard output of the script

 @example
 ```ts
 runPowerShell();
 ```
 */
export async function runPowerShell({
  alias,
  script,
}: {
  readonly alias: string;
  readonly script: string;
},): Promise<{
  readonly status: number;
  readonly stdout: string;
}> {
  return await runOnHost({
    alias,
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
 inspectCandidate();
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
    throw new Error(`inspecting the Hyper-V base ${fileName} on host ${alias} failed with status ${String(answer.status,)}`,);
  }
  /**
   Header word and record text of the answer.
   */
  const { header, rest, } = inspectPartsOf(answer.stdout,);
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
    ...(typeof record === 'symbol' ? {} : { record, }),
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
 isWholeBase();
 ```
 */
export function isWholeBase(found: FoundBase,): boolean {
  if (found.record === undefined)
    return false;
  if ((found.record.fileName !== found.fileName)
    || (found.record.sha256 === ''))
    return false;
  return found.size === found.record.size;
}

/**
 Whether a whole base is older than the renewal age.

 @param now - moment to judge age at

 @param record - record of the base

 @returns whether it is older than {@link HYPERV_BASE_MAX_AGE_DAYS}

 @example
 ```ts
 isStaleBase();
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
    > (HYPERV_BASE_MAX_AGE_DAYS * MILLISECONDS_PER_DAY);
}

/**
 Reads every base candidate in mvm's base folder on one host.

 @param alias - SSH alias of the host

 @param folder - base folder path on the host

 @returns candidates in the order the host listed them

 @example
 ```ts
 listBaseCandidates();
 ```
 */
export async function listBaseCandidates({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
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
    return entry.endsWith(HYPERV_BASE_FILE_SUFFIX,);
  },);
  return await Promise.all(files.map(async function inspectOne(fileName,) {
    return await inspectCandidate({
      alias,
      fileName,
      folder,
    },);
  },),);
}

/**
 Removes one base disk and its record on the host.

 @param alias - SSH alias of the host

 @param found - base to remove

 @example
 ```ts
 removeBase();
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
  if ((answer.status !== 0) || answer.stdout.includes('BASE_LEFT',)) {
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
 childParentPaths();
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
    throw new Error(`reading the child disks under ${root} on host ${alias} failed with status ${String(answer.status,)}`,);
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

 @returns lower-case SHA-256 text the host printed

 @throws Error when the host could not hash the file

 @example
 ```ts
 hashBaseOnHost();
 ```
 */
export async function hashBaseOnHost({
  alias,
  file,
}: {
  readonly alias: string;
  readonly file: string;
},): Promise<string> {
  /**
   What the hash script answered.
   */
  const hashed = await runPowerShell({
    alias,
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

 @example
 ```ts
 markReadOnlyOnHost();
 ```
 */
export async function markReadOnlyOnHost({
  alias,
  file,
}: {
  readonly alias: string;
  readonly file: string;
},): Promise<void> {
  await runPowerShell({
    alias,
    script: markBaseReadOnlyScript({ file, },),
  },);
}

//endregion Host commands

//region Copying the converted image to the host

/**
 The command that runs `scp`, as configured or `scp` itself.

 @returns executable and its leading arguments

 @throws Error when the environment names no usable command
 */
function hostScpCommand(): readonly [
  string,
  ...string[]
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[HOST_SCP_COMMAND_ENV] ?? '';
  if (value === '')
    return ['scp',];
  return parseToolCommand({
    example: JSON.stringify(['scp',],),
    value,
    variable: HOST_SCP_COMMAND_ENV,
  },);
}

/**
 Copies one local file to a path on a host over `scp`.

 @param alias - SSH alias of the host

 @param localPath - local file path

 @param remotePath - destination path on the host

 @throws Error when the copy fails

 @example
 ```ts
 uploadBaseFile();
 ```
 */
export async function uploadBaseFile({
  alias,
  localPath,
  remotePath,
}: {
  readonly alias: string;
  readonly localPath: string;
  readonly remotePath: string;
},): Promise<void> {
  /**
   Folder sockets stand in.
   */
  const folder = await hostSocketFolder();
  if (folder === NO_HOST_SOCKET_FOLDER) {
    throw new Error('no runtime folder can hold SSH message files: set XDG_RUNTIME_DIR to an absolute path',);
  }
  /**
   Socket of the host's kept connection.
   */
  const socket = await hostSocketPath({
    alias,
    folder,
  },);
  /**
   Program and leading arguments that run `scp`.
   */
  const [program, ...leading] = hostScpCommand();
  try {
    await nanoSpawn(
      program,
      [
        ...leading,
        ...hostKeptOptions(socket,),
        '-C',
        localPath,
        `${alias}:${remotePath.replaceAll('\\', '/',)}`,
      ],
      {
        killSignal: 'SIGKILL',
        timeout: UPLOAD_TIMEOUT_MS,
      },
    );
  }
  catch (error: unknown) {
    tagged({
      tag: uploadBaseFile.name,
      l,
    },)
      .debug(`scp failed: ${caughtValueText(error,)}`,);
    if (!(error instanceof SubprocessError))
      throw error;
    /**
     Scp's own standard error without surrounding spaces.
     */
    const detail = error.stderr.trim();
    throw new Error(
      `copying the Hyper-V base to host ${alias} failed with status ${String(error.exitCode ?? 'none',)}${detail === '' ? '' : `: ${detail}`}`,
      { cause: error, },
    );
  }
}

//endregion Copying the converted image to the host
