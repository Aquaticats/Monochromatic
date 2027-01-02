/**
 Keeping the thumbnail picture a stalled Hyper-V Windows machine saved on the
 host in mvm's local data folder.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { runHostPowerShell, } from './operations.ts';
import { hyperVDataDir, } from './local-paths.ts';

//region Keeping a stall picture

/**
 Pulls a file from the host as bytes through standard output, for a picture
 small enough not to go through an argument.

 @param alias - SSH alias of the host

 @param path - file path on the host

 @returns file bytes

 @example
 ```ts
 const png = await readHostFileBytes({ alias: 'win-host', path: 'C:\\a\\stall.png' });
 ```
 */
export async function readHostFileBytes({
  alias,
  path,
}: {
  readonly alias: string;
  readonly path: string;
},): Promise<Buffer> {
  /**
   What reading the file answered.
   */
  const answer = await runHostPowerShell({
    alias,
    script: `# mvm-host-read-binary\n[Console]::Out.Write([Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${powerShellQuote(path,)})))`,
  },);
  if (answer.status !== 0)
    throw new Error(`reading ${path} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  /**
   Base64 text without surrounding whitespace.
   */
  const base64 = answer.stdout
    .replaceAll(
    '\r',
    '',
    )
    .replaceAll(
    '\n',
    '',
    )
    .trim();
  return Buffer.from(
    base64,
    'base64',
  );
}

/**
 Keeps the stall picture the host saved in mvm's local data folder and answers
 its path.

 @param alias - SSH alias of the host

 @param hostPath - picture path on the host

 @param moment - moment the stall was seen, for the file name

 @param label - file name prefix before the moment

 @returns local path of the kept picture

 @example
 ```ts
 const local = await keepStallPicture({ alias: 'win-host', hostPath: 'C:\\a.png', moment: Date.now() });
 ```
 */
export async function keepStallPicture({
  alias,
  hostPath,
  label = 'windows-base-stall',
  moment,
}: {
  readonly alias: string;
  readonly hostPath: string;
  readonly label?: string;
  readonly moment: number;
},): Promise<string> {
  /**
   Picture bytes.
   */
  const bytes = await readHostFileBytes({
    alias,
    path: hostPath,
  },);
  /**
   Local folder for kept stall pictures.
   */
  const folder = join(
    hyperVDataDir(),
    'stall-pictures',
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Local path the picture is kept at.
   */
  const localPath = join(
    folder,
    `${label}-${new Date(moment,)
      .toISOString()
      .replaceAll(
        ':',
        '',
      )}.png`,
  );
  await writeFile(
    localPath,
    bytes,
  );
  return localPath;
}

//endregion Keeping a stall picture
