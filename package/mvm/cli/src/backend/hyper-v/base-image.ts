/**
 The one read-only base disk Linux machines under Hyper-V on a host stand on:
 an Ubuntu 24.04 amd64 cloud image, checked against Canonical's checksum,
 converted here to a dynamic VHDX, uploaded once, and never started itself.

 One caller makes it while others wait and are told in one line; a maker that
 dies leaves a making record and an incomplete base the next caller names and
 clears; a base older than {{@link HYPERV_BASE_MAX_AGE_DAYS}} is renewed, and the
 old one goes only once no child disk in mvm's folder names it through
 `Get-VHD`'s `ParentPath`.

 @module
 */

import {
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import nanoSpawn, { SubprocessError, } from 'nano-spawn';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { IMAGES_DIR, } from '../../config.ts';
import { downloadIfMissing, } from '../../image.ts';
import { parseToolCommand, } from '../../libvirt-tools.ts';
import { qemuImg, } from '../../qemu-img.ts';
import { IMAGES, type FixedImageSpec, } from '../../registry.ts';
import { fileDigest, } from '../../verify-image-download.ts';
import { writeCacheFileIntoPlace, } from '../../write-cache-file-into-place.ts';
import type { HostEntry, } from '../hosts/config.ts';
import { hostOsFor, } from '../hosts/config.ts';
import {
  hostRootFolder,
  listHostFolder,
  readHostText,
  removeHostFile,
  writeHostText,
} from '../hosts/host-files.ts';
import {
  acquireHostHold,
  releaseHostHold,
} from '../hosts/host-hold.ts';
import { hostKeptOptions, } from '../hosts/ssh-command.ts';
import { runOnHost, } from '../hosts/ssh-command-run.ts';
import {
  hostSocketFolder,
  hostSocketPath,
  NO_HOST_SOCKET_FOLDER,
} from '../hosts/socket.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Folder under mvm's own folder on the host that holds the Hyper-V base disks
 and their records.
 */
export const HYPERV_BASE_FOLDER_NAME = 'base';

/**
 File name prefix of the Ubuntu 24.04 amd64 base disk.
 */
export const HYPERV_BASE_FILE_PREFIX = 'ubuntu-24.04-amd64';

/**
 Suffix of a base disk file.
 */
export const HYPERV_BASE_FILE_SUFFIX = '.vhdx';

/**
 Name of the record file a maker writes before it uploads anything and removes
 once its base stands, so a later caller can name and clear a maker that died.
 */
export const HYPERV_BASE_MAKING_FILE = 'making.json';

/**
 Days a base may stand before a call renews it, the owner's decision recorded
 in `doc/planning/mvm-on-the-windows-computer-and-the-mac.md` ("create renews
 one older than 30 days").
 */
export const HYPERV_BASE_MAX_AGE_DAYS = 30;

/**
 Milliseconds in one day.
 */
export const MILLISECONDS_PER_DAY = 86_400_000;

/**
 Environment variable naming the cloud image address instead of Canonical's
 published one, for tests and throwaway mirrors.
 */
export const HYPERV_BASE_IMAGE_URL_ENV = 'MVM_HYPERV_BASE_IMAGE_URL';

/**
 Environment variable naming the command that runs `scp`, as a JSON array of
 non-empty strings, for tests.
 */
export const HOST_SCP_COMMAND_ENV = 'MVM_HOST_SCP_COMMAND';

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
 (`doc/planning/mvm-on-the-windows-computer-and-the-mac-evidence.md`, "Create a
 Linux machine under Hyper-V").
 */
const VHDX_BLOCK_SIZE = '2M';

/**
 Sparse step of the qcow2 to raw conversion, the one the trial converted with.
 */
const RAW_CONVERT_SPARSE_STEP = '4k';

/**
 Longest an upload of the base to a host may take before it is ended.
 */
const UPLOAD_TIMEOUT_MS = 1_800_000;

/**
 Longest wait of one immediate look at the host's hold before the caller tells
 that it waits.
 */
const HOLD_LOOK_WAIT_MS = 1;

/**
 Output word a base script prints when the disk file stands without its record.
 */
const BASE_WITHOUT_RECORD_WORD = 'BASE_WITHOUT_META';

/**
 Output word a base script prints when the disk file stands not there.
 */
const BASE_ABSENT_WORD = 'ABSENT';

/**
 Prefix of the length line the inspect script prints before the record text.
 */
const BASE_LENGTH_PREFIX = 'LENGTH ';

/**
 Prefix of each `ParentPath` line the child disk script prints.
 */
const CHILD_PARENT_PREFIX = 'PARENT ';

//endregion Constants

//region Types

/**
 Record written beside a finished base disk, naming its checksum and size as
 the host's file was checked.
 */
export type HyperVBaseRecord = {
  readonly fileName: string;
  readonly madeAt: string;
  readonly sha256: string;
  readonly size: number;
};

/**
 Record a maker writes before uploading, so a later caller names the half-made
 base and clears it.
 */
export type HyperVBaseMaking = {
  readonly fileName: string;
  readonly startedAt: string;
};

/**
 One base disk found in mvm's base folder and what its record says.
 */
type FoundBase = {
  readonly fileName: string;
  readonly path: string;
  readonly recordPath: string;
  readonly record?: HyperVBaseRecord;
  readonly size?: number;
};

/**
 Unique sentinel a parse answers when the record text is not a record.
 */
export const NOT_HYPERV_BASE_RECORD: unique symbol = Symbol('the base record text held no filename, parseable madeAt, sha256 and positive whole size',);

/**
 Unique sentinel a parse answers when the making record text is not one.
 */
export const NOT_BASE_MAKING_RECORD: unique symbol = Symbol('the making record text held no filename and startedAt',);

//endregion Types

//region Paths

/**
 Joins parts onto the host's root folder. A root written with forward slashes
 (the stand-in of the tests on a POSIX filesystem) keeps forward slashes.
 */
function hostPath({
  parts,
  root,
}: {
  readonly parts: readonly string[];
  readonly root: string;
},): string {
  /**
   Separator the root's own spelling asks for.
   */
  const separator = root.includes('/',) ? '/' : '\\';
  /**
   Root without trailing separators.
   */
  const trimmed = root.replace(
    /[/\\]+$/,
    '',
  );
  return [trimmed, ...parts,].join(separator,);
}

/**
 Folder holding the Hyper-V bases and their records on a host.

 @param root - host root folder

 @returns base folder path
 */
function baseFolderOf(root: string,): string {
  return hostPath({
    parts: [HYPERV_BASE_FOLDER_NAME,],
    root,
  },);
}

/**
 Record path of one base disk file.

 @param file - base disk path

 @returns record path
 */
function recordPathOf(file: string,): string {
  return `${file}.json`;
}

/**
 Path of the making record inside the base folder.

 @param folder - base folder path

 @returns making record path
 */
function makingPathOf(folder: string,): string {
  return hostPath({
    parts: [HYPERV_BASE_MAKING_FILE,],
    root: folder,
  },);
}

/**
 File name of a base made at one moment, from the UTC time to the second.

 @param madeAt - moment the base is made

 @returns file name
 */
function baseFileNameAt(madeAt: Date,): string {
  /**
   UTC time compacted to digits and letters Windows file names allow.
   */
  const stamp = madeAt.toISOString()
    .replace(
      /[-:]/g,
      '',
    )
    .replace(
      /\.\d+Z$/,
      'Z',
    );
  return `${HYPERV_BASE_FILE_PREFIX}-${stamp}${HYPERV_BASE_FILE_SUFFIX}`;
}

//endregion Paths

//region Parsing

/**
 Parses a base's record text.

 @param text - record file text

 @returns the record, or {@link NOT_HYPERV_BASE_RECORD} when the text is not one
 */
export function parseHyperVBaseRecord(text: string,): HyperVBaseRecord | typeof NOT_HYPERV_BASE_RECORD {
  /**
   Parsed value, or undefined when the text is not JSON.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      tagged({
        tag: parseHyperVBaseRecord.name,
        l,
      },)
        .warn(`the Hyper-V base record is damaged: ${caughtValueText(error,)}`,);
      return NOT_HYPERV_BASE_RECORD;
    }
  })();
  if (((typeof parsed) !== 'object') || (parsed === null))
    return NOT_HYPERV_BASE_RECORD;
  if ((!('fileName' in parsed)) || ((typeof parsed.fileName) !== 'string'))
    return NOT_HYPERV_BASE_RECORD;
  if ((!('madeAt' in parsed)) || ((typeof parsed.madeAt) !== 'string'))
    return NOT_HYPERV_BASE_RECORD;
  if (Number.isNaN(Date.parse(parsed.madeAt,)))
    return NOT_HYPERV_BASE_RECORD;
  if ((!('sha256' in parsed)) || ((typeof parsed.sha256) !== 'string'))
    return NOT_HYPERV_BASE_RECORD;
  if ((!('size' in parsed)) || ((typeof parsed.size) !== 'number')
    || (!Number.isInteger(parsed.size,))
    || (parsed.size <= 0))
    return NOT_HYPERV_BASE_RECORD;
  return {
    fileName: parsed.fileName,
    madeAt: parsed.madeAt,
    sha256: parsed.sha256,
    size: parsed.size,
  };
}

/**
 Parses the making record text a maker writes before uploading.

 @param text - record file text

 @returns the record, or {@link NOT_BASE_MAKING_RECORD} when the text is not one
 */
function parseMakingRecord(text: string,): HyperVBaseMaking | typeof NOT_BASE_MAKING_RECORD {
  /**
   Parsed value, or undefined when the text is not JSON.
   */
  const parsed: unknown = (function parse(): unknown {
    try {
      return JSON.parse(text,);
    }
    catch (error: unknown) {
      tagged({
        tag: parseMakingRecord.name,
        l,
      },)
        .warn(`the Hyper-V base making record is damaged: ${caughtValueText(error,)}`,);
      return NOT_BASE_MAKING_RECORD;
    }
  })();
  if (((typeof parsed) !== 'object') || (parsed === null))
    return NOT_BASE_MAKING_RECORD;
  if ((!('fileName' in parsed)) || ((typeof parsed.fileName) !== 'string'))
    return NOT_BASE_MAKING_RECORD;
  if ((!('startedAt' in parsed)) || ((typeof parsed.startedAt) !== 'string'))
    return NOT_BASE_MAKING_RECORD;
  return {
    fileName: parsed.fileName,
    startedAt: parsed.startedAt,
  };
}

/**
 Splits the inspect script's output into its header word and any JSON text
 after the length line.

 @param stdout - script output

 @returns header word and remaining text
 */
function inspectPartsOf(stdout: string,): {
  readonly header: string;
  readonly rest: string;
} {
  /**
   First newline separating the header line from the record text.
   */
  const newline = stdout.indexOf('\n',);
  if (newline === (-1))
    return {
      header: stdout.trim(),
      rest: '',
    };
  return {
    header: stdout.slice(
      0,
      newline,
    )
      .trim(),
    rest: stdout.slice(newline + 1,),
  };
}

//endregion Parsing

//region PowerShell scripts

/**
 PowerShell that inspects one base disk and its record, printing the disk's
 length line and the record text, or one word when either stands not there.

 @param file - base disk path

 @param recordPath - record path

 @returns PowerShell statements
 */
export function inspectBaseScript({
  file,
  recordPath,
}: {
  readonly file: string;
  readonly recordPath: string;
},): string {
  return [
    '# mvm-base-inspect',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    `$mvmBaseMeta = ${powerShellSingleQuoted(recordPath,)}`,
    'if ((Test-Path -LiteralPath $mvmBaseFile) -and (Test-Path -LiteralPath $mvmBaseMeta)) {',
    `  Write-Output ("${BASE_LENGTH_PREFIX}" + (Get-Item -LiteralPath $mvmBaseFile).Length)`,
    '  [Console]::Out.Write([IO.File]::ReadAllText($mvmBaseMeta))',
    '} elseif (Test-Path -LiteralPath $mvmBaseFile) {',
    `  Write-Output '${BASE_WITHOUT_RECORD_WORD}'`,
    '} else {',
    `  Write-Output '${BASE_ABSENT_WORD}'`,
    '}',
  ]
    .join('\n',);
}

/**
 PowerShell that prints the SHA-256 of one uploaded base disk.

 @param file - base disk path

 @returns PowerShell statements
 */
export function hashBaseScript({ file, }: { readonly file: string; },): string {
  return [
    '# mvm-base-hash',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    'Write-Output ((Get-FileHash -LiteralPath $mvmBaseFile -Algorithm SHA256).Hash)',
  ]
    .join('\n',);
}

/**
 PowerShell that sets the read-only attribute on a finished base disk.

 @param file - base disk path

 @returns PowerShell statements
 */
export function markBaseReadOnlyScript({ file, }: { readonly file: string; },): string {
  return [
    '# mvm-base-readonly',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    '$mvmBaseItem = Get-Item -LiteralPath $mvmBaseFile',
    '$mvmBaseItem.IsReadOnly = $true',
  ]
    .join('\n',);
}

/**
 PowerShell that removes one base disk and its record, force included so a
 read-only disk goes too, and prints whether the disk is gone.

 @param file - base disk path

 @param recordPath - record path

 @returns PowerShell statements
 */
export function removeBaseScript({
  file,
  recordPath,
}: {
  readonly file: string;
  readonly recordPath: string;
},): string {
  return [
    '# mvm-base-remove',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    `$mvmBaseMeta = ${powerShellSingleQuoted(recordPath,)}`,
    '$mvmItem = Get-Item -LiteralPath $mvmBaseFile -ErrorAction SilentlyContinue',
    'if ($null -ne $mvmItem) { $mvmItem.IsReadOnly = $false }',
    'Remove-Item -LiteralPath $mvmBaseFile -Force -ErrorAction SilentlyContinue',
    'Remove-Item -LiteralPath $mvmBaseMeta -Force -ErrorAction SilentlyContinue',
    'if (Test-Path -LiteralPath $mvmBaseFile) { Write-Output \'BASE_LEFT\' } else { Write-Output \'BASE_GONE\' }',
  ]
    .join('\n',);
}

/**
 PowerShell that prints the `ParentPath` of every VHDX disk under mvm's folder
 that has one, so a renewal can tell which old bases children still stand on.

 @param root - mvm's folder on the host

 @returns PowerShell statements
 */
export function childParentPathsScript({ root, }: { readonly root: string; },): string {
  return [
    '# mvm-base-child-parents',
    `$mvmBaseRoot = ${powerShellSingleQuoted(root,)}`,
    'Get-ChildItem -LiteralPath $mvmBaseRoot -Recurse -Filter *.vhdx -ErrorAction SilentlyContinue | ForEach-Object {',
    '  $mvmDisk = Get-VHD -Path $_.FullName -ErrorAction SilentlyContinue',
    `  if (($null -ne $mvmDisk) -and $mvmDisk.ParentPath) { Write-Output ("${CHILD_PARENT_PREFIX}" + $mvmDisk.ParentPath) }`,
    '}',
  ]
    .join('\n',);
}

//endregion PowerShell scripts

//region Host commands

/**
 Runs one PowerShell script as an encoded command on a Windows host.

 @param alias - SSH alias of the host

 @param script - PowerShell script text

 @returns both streams of the script
 */
async function runPowerShell({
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

 @param candidate - base file name and paths

 @returns the candidate with its whole-ness known
 */
async function inspectCandidate({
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
  const size = Number(header.slice(BASE_LENGTH_PREFIX.length,),);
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
 */
function isWholeBase(found: FoundBase,): boolean {
  if (found.record === undefined)
    return false;
  if ((found.record.fileName !== found.fileName)
    || (found.record.sha256 === ''))
    return false;
  return found.size === found.record.size;
}

/**
 Whether a whole base is older than the renewal age.

 @param record - record of the base

 @param now - moment to judge age at

 @returns whether it is older than {{@link HYPERV_BASE_MAX_AGE_DAYS}}
 */
function isStaleBase({
  now,
  record,
}: {
  readonly now: number;
  readonly record: HyperVBaseRecord;
},): boolean {
  return (now - Date.parse(record.madeAt,)) > (HYPERV_BASE_MAX_AGE_DAYS * MILLISECONDS_PER_DAY);
}

/**
 Reads every base candidate in mvm's base folder on one host.

 @param alias - SSH alias of the host

 @param folder - base folder path on the host

 @returns candidates in the order the host listed them
 */
async function listBaseCandidates({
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
  /**
   Candidates inspected on the host.
   */
  const candidates: FoundBase[] = [];
  for (const fileName of files) {
    candidates.push(await inspectCandidate({
      alias,
      fileName,
      folder,
    },),);
  }
  return candidates;
}

/**
 Removes one base disk and its record on the host.

 @param alias - SSH alias of the host

 @param found - base to remove
 */
async function removeBase({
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
 Lists the `ParentPath` values of every VHDX disk under mvm's folder on the host.

 @param alias - SSH alias of the host

 @param root - mvm's folder on the host

 @returns every parent path a child disk names
 */
async function childParentPaths({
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
 */
async function uploadBaseFile({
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
    if (!(error instanceof SubprocessError))
      throw error;
    /**
     Scp's own stderr without surrounding spaces.
     */
    const detail = error.stderr.trim();
    throw new Error(`copying the Hyper-V base to host ${alias} failed with status ${String(error.exitCode ?? 'none',)}${detail === '' ? '' : `: ${detail}`}`,);
  }
}

//endregion Copying the converted image to the host

//region Making the base

/**
 Address of the Ubuntu 24.04 amd64 cloud image, the environment's own when it
 names one.

 @returns image address
 */
function cloudImageUrl(): string {
  /**
   Override the environment names, empty text when unset.
   */
  const override = (process.env[HYPERV_BASE_IMAGE_URL_ENV] ?? '').trim();
  if (override !== '')
    return override;
  return (IMAGES['ubuntu'] as FixedImageSpec).url;
}

/**
 Downloads and checks Canonical's cloud image, and converts it here to a dynamic
 VHDX, reusing a conversion already cached locally.

 @param cloudImageUrlText - address of the cloud image

 @returns local path of the converted VHDX and its SHA-256
 */
async function convertedBaseHere({ cloudImage }: { readonly cloudImage: string; },): Promise<{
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
      finally {
        await rm(
          rawPath,
          { force: true, },
        );
      }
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
async function makeBase({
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
   What the hash script on the host answered.
   */
  const hashed = await runPowerShell({
    alias,
    script: hashBaseScript({ file: path, },),
  },);
  if (hashed.status !== 0) {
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
    throw new Error(`the Hyper-V base ${fileName} uploaded to host ${alias} could not be hashed there (status ${String(hashed.status,)}), so it was removed`,);
  }
  /**
   Checksum of the file the host holds, lower case.
   */
  const hostSha = hashed.stdout.trim()
    .toLowerCase();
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
  await runPowerShell({
    alias,
    script: markBaseReadOnlyScript({ file: path, },),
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
  const seconds = ((Date.now() - startedAt) / 1_000).toFixed(1,);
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
async function clearHalfMade({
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
  let candidates = await listBaseCandidates({
    alias,
    folder,
  },);
  if (makingText !== '') {
    /**
     Parsed making record, absent when damaged.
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
      onLine(`clearing the half-made Hyper-V base ${named.fileName} on host ${alias}: a maker at ${(typeof making === 'symbol') ? 'an unknown time' : making.startedAt} died before it finished`,);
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
  candidates = await listBaseCandidates({
    alias,
    folder,
  },);
  /**
   Candidates still standing and whole after the named clearing.
   */
  const whole: FoundBase[] = [];
  for (const candidate of candidates) {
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
async function removeOldBases({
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

//region One caller makes a base

/**
 Holds the host for one maker's whole work, releasing it when the work ends.

 @param alias - SSH alias of the host

 @param onLine - one-line progress sink

 @param work - work that runs under the hold

 @returns what the work answered
 */
async function whileHoldingHost<T>({
  alias,
  onLine,
  work,
}: {
  readonly alias: string;
  readonly onLine: (line: string,) => void;
  readonly work: () => Promise<T>;
},): Promise<T> {
  /**
   Whether this call took the hold at once.
   */
  let heldAtOnce = true;
  try {
    await acquireHostHold({
      alias,
      os: 'windows',
      waitMs: HOLD_LOOK_WAIT_MS,
    },);
  }
  catch (error: unknown) {
    heldAtOnce = false;
    tagged({
      tag: whileHoldingHost.name,
      l,
    },)
      .debug(`the host hold was not free at once: ${caughtValueText(error,)}`,);
  }
  if (!heldAtOnce) {
    onLine(`waiting for the Hyper-V base on host ${alias}: another maker holds the host`,);
    await acquireHostHold({
      alias,
      os: 'windows',
    },);
  }
  try {
    return await work();
  }
  finally {
    await releaseHostHold({
      alias,
      os: 'windows',
    },);
  }
}

/**
 Answers the path of the read-only Hyper-V base disk on a host that is there and
 whole, making it when none stands, clearing what a maker that died left,
 waiting in one line while another maker holds the host, and renewing it once
 it is older than {{@link HYPERV_BASE_MAX_AGE_DAYS}}.

 @param host - host entry whose alias reaches the Windows computer

 @param onLine - sink for one-line progress and waiting messages

 @returns path of the base disk on the host

 @throws Error when the host refuses the copy, the checksum differs, or the host cannot be held or read

 @example
 ```ts
 const path = await hyperVBaseOf({ host: entry, onLine: function say(line) { console.log(line); } });
 ```
 */
export async function hyperVBaseOf({
  host,
  onLine,
}: {
  readonly host: HostEntry;
  readonly onLine: (line: string,) => void;
},): Promise<string> {
  /**
   SSH alias of the host.
   */
  const alias = host.alias;
  /**
   Host operating system, Windows for the hyper-v backend.
   */
  const os = hostOsFor('hyper-v',);
  /**
   Root folder mvm keeps its own files in on the host.
   */
  const root = hostRootFolder(os,);
  /**
   Folder holding the bases and their records.
   */
  const folder = baseFolderOf(root,);
  /**
   Moment this call judges age at.
   */
  const now = Date.now();
  /**
   Whole bases standing before this call.
   */
  const standing = await listBaseCandidates({
    alias,
    folder,
  },);
  /**
   Whole bases standing before this call, sorted newest record first.
   */
  const whole = standing
    .filter(function wholeOnly(candidate,) {
      return isWholeBase(candidate,);
    },)
    .toSorted(function newestFirst(left, right,) {
      return Date.parse(
        right.record?.madeAt ?? '',
      ) - Date.parse(
        left.record?.madeAt ?? '',
      );
    },);
  /**
   Newest whole base, when one stands.
   */
  const newest = whole[0];
  if ((newest?.record !== undefined)
    && (!isStaleBase({
      now,
      record: newest.record,
    },))) {
    return newest.path;
  }
  return await whileHoldingHost({
    alias,
    onLine,
    work: async function underHold(): Promise<string> {
      /**
       Whole bases still standing once the hold is held, after any half-made
       state is cleared.
       */
      const remaining = await clearHalfMade({
        alias,
        folder,
        onLine,
      },);
      /**
       Newest whole base after clearing.
       */
      const fresh = remaining.toSorted(function newestFirst(left, right,) {
        return Date.parse(
          right.record?.madeAt ?? '',
        ) - Date.parse(
          left.record?.madeAt ?? '',
        );
      },)[0];
      if ((fresh?.record !== undefined)
        && (!isStaleBase({
          now,
          record: fresh.record,
        },))) {
        return fresh.path;
      }
      /**
       Address of the cloud image to make from.
       */
      const cloudImage = cloudImageUrl();
      /**
       Path of the base this call made.
       */
      const madePath = await makeBase({
        alias,
        cloudImage,
        folder,
        now,
        onLine,
      },);
      /**
       File name of the base this call made.
       */
      const madeName = madePath.slice(madePath.lastIndexOf('/',) + 1,)
        .split('\\',)
        .at(-1,)
        ?? '';
      await removeOldBases({
        alias,
        fresh: madeName,
        older: remaining,
        onLine,
        root,
      },);
      return madePath;
    },
  },);
}

//endregion One caller makes a base
