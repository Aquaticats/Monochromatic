/**
 Copying a converted VHDX to a Hyper-V host over scp.
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import nanoSpawn, { SubprocessError, } from 'nano-spawn';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { CACHE_DIR, } from '../../config.ts';
import { parseToolCommand, } from '../../libvirt-tools.ts';
import { HOST_SCP_COMMAND_ENV, } from './base-image-facts.ts';
import { hostCommandFailureDetail, } from '../hosts/host-command-failure-detail.ts';
import {
  openHostConnection,
  hostConnectionStands,
} from '../hosts/open-host-connection.ts';
import {
  hostCommandTimeoutMs,
  hostKeptOnlyOptions,
} from '../hosts/ssh-command.ts';
import {
  folderOf,
} from '../hosts/host-files.ts';
import { runOnHost, } from '../hosts/ssh-command-run.ts';
import {
  hostSocketFolder,
  hostSocketPath,
  NO_HOST_SOCKET_FOLDER,
} from '../hosts/socket.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Longest an upload of the base to a host may take before it is ended.
 */
const UPLOAD_TIMEOUT_MS = 1_800_000;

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
 await uploadBaseFile({
   alias: 'x13-win',
   localPath: '/home/me/.cache/mvm/ubuntu-26.04-amd64.vhdx',
   remotePath: 'C:\\ProgramData\\mvm\\base\\ubuntu-26.04-amd64.vhdx',
 });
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
  if (!await hostConnectionStands(socket,)) {
    /**
     What opening the kept connection answered.
     */
    const opened = await openHostConnection({
      alias,
      deadlineMs: hostCommandTimeoutMs(),
      folder,
      socket,
    },);
    if (opened.timedOut || (opened.status !== 0)) {
      /**
       What the opener said without surrounding spaces.
       */
      const detail = opened.stderr
        .trim();
      throw new Error(
        `copying the Hyper-V base to host ${alias} failed with status ${String(opened.status ?? 'none',)}${detail === '' ? '' : `: ${detail}`}`,
      );
    }
  }
  /**
   Program and leading arguments that run `scp`.
   */
  const [program, ...leading] = hostScpCommand();
  try {
    await nanoSpawn(
      program,
      [
        ...leading,
        ...hostKeptOnlyOptions(socket,),
        '-C',
        localPath,
        `${alias}:${remotePath.replaceAll(
          '\\',
          '/',
        )}`,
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
    const detail = error.stderr
      .trim();
    throw new Error(
      `copying the Hyper-V base to host ${alias} failed with status ${String(error.exitCode ?? 'none',)}${detail === '' ? '' : `: ${detail}`}`,
      { cause: error, },
    );
  }
}

/**
 Writes bytes to one file on a host, through a temporary local file and scp.

 @param alias - SSH alias of the host

 @param path - file path on the host

 @param bytes - file content

 @example
 ```ts
 await writeHostBytes({ alias: 'x13-win', bytes: new Uint8Array([1]), path: 'C:\\a' });
 ```
 */
export async function writeHostBytes({
  alias,
  bytes,
  path,
}: {
  readonly alias: string;
  readonly path: string;
  readonly bytes: Uint8Array;
},): Promise<void> {
  await mkdir(
    join(
      CACHE_DIR,
      'hyper-v-uploads',
    ),
    { recursive: true, },
  );
  /**
   Scratch folder of this upload.
   */
  const folder = await mkdtemp(join(
    CACHE_DIR,
    'hyper-v-uploads',
    'upload-',
  ),);
  /**
   Cleanup removing the scratch folder when this function ends.
   */
  await using cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        folder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Local file holding the bytes.
   */
  const localPath = join(
    folder,
    'file.bin',
  );
  await writeFile(
    localPath,
    bytes,
  );
  /**
   Folder on the host holding the file, made before the copy.
   */
  const remoteFolder = folderOf(path,);
  /**
   What making the folder answered.
   */
  const made = await runOnHost({
    alias,
    words: [
      'powershell',
      '-NoProfile',
      '-NonInteractive',
      '-EncodedCommand',
      Buffer.from(
        `New-Item -ItemType Directory -Force -Path ${powerShellQuote(remoteFolder,)} | Out-Null`,
        'utf16le',
      )
        .toString('base64',),
    ],
  },);
  if (made.status !== 0)
    throw new Error(`making ${remoteFolder} on host ${alias} failed with status ${String(made.status,)}${hostCommandFailureDetail(made,)}`,);
  await uploadBaseFile({
    alias,
    localPath,
    remotePath: path.replaceAll(
      '\\',
      '/',
    ),
  },);
}

//endregion Copying the converted image to the host
