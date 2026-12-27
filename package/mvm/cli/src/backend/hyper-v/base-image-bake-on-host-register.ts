/**
 Finishing one Hyper-V dev-tools base bake: hashing the finished disk, marking
 it read-only, writing its record and clearing a failed attempt's disk.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { writeHostText, } from '../hosts/host-files.ts';
import {
  hashBaseOnHost,
  markReadOnlyOnHost,
  removeBase,
  runPowerShell,
} from './base-image-host.ts';
import { baseLengthScript, } from './base-image-dev-tools-scripts.ts';
import { powerShellSingleQuoted, } from './maker-identity.ts';
import { removeHostText, } from './base-image-bake-on-host-helpers.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Finish

/**
 Hash, marks read-only and records one finished base disk on the host.

 @param alias - SSH alias of the host

 @param basePath - final base disk path

 @param digest - recipe digest the base carries

 @param fileName - base disk file name

 @param madeAt - moment the base was made

 @param recordPath - record path of the base

 @returns the base's SHA-256 text

 @throws Error when the length cannot be read

 @example
 ```ts
 await finishBakedBase({ alias: 'x13-win', basePath, digest: 'aa', fileName: 'b.vhdx', madeAt: 0, recordPath });
 ```
 */
export async function finishBakedBase({
  alias,
  basePath,
  digest,
  fileName,
  madeAt,
  recordPath,
}: {
  readonly alias: string;
  readonly basePath: string;
  readonly digest: string;
  readonly fileName: string;
  readonly madeAt: number;
  readonly recordPath: string;
},): Promise<string> {
  /**
   SHA-256 of the finished base disk on the host.
   */
  const sha256 = await hashBaseOnHost({
    alias,
    file: basePath,
  },);
  /**
   What the length script answered.
   */
  const lengthAnswer = await runPowerShell({
    alias,
    script: baseLengthScript({ file: basePath, },),
  },);
  /**
   Whole length of the finished base.
   */
  const size = Number(lengthAnswer.stdout.trim(),);
  if ((lengthAnswer.status !== 0) || (!Number.isInteger(size,)) || (size <= 0))
    throw new Error(`reading the length of the Hyper-V base ${fileName} on host ${alias} failed: ${lengthAnswer.stdout.trim()}`,);
  await markReadOnlyOnHost({
    alias,
    file: basePath,
  },);
  await writeHostText({
    alias,
    os: 'windows',
    path: recordPath,
    text: JSON.stringify({
      digest,
      fileName,
      madeAt: new Date(madeAt,)
        .toISOString(),
      sha256,
      size,
    },),
  },);
  return sha256;
}

/**
 Removes the disk, record and making file a failed bake left, logging a
 cleanup that failed itself.

 @param alias - SSH alias of the host

 @param basePath - base disk path the bake wrote

 @param fileName - base disk file name

 @param makingPath - making record path

 @param recordPath - record path

 @example
 ```ts
 await clearFailedBake({ alias: 'x13-win', basePath, fileName: 'b.vhdx', makingPath: 'C:\\m.json', recordPath });
 ```
 */
export async function clearFailedBake({
  alias,
  basePath,
  fileName,
  makingPath,
  recordPath,
}: {
  readonly alias: string;
  readonly basePath: string;
  readonly fileName: string;
  readonly makingPath: string;
  readonly recordPath: string;
},): Promise<void> {
  try {
    await removeBase({
      alias,
      found: {
        fileName,
        path: basePath,
        recordPath,
      },
    },);
    await removeHostText({
      alias,
      path: makingPath,
    },);
  }
  catch (cleanupError: unknown) {
    l.warn(`clearing the failed Hyper-V base bake on host ${alias} left something: ${caughtValueText(cleanupError,)}`,);
  }
}

/**
 Whether text on the host equals one expected word, used before removing a
 making record.

 @param alias - SSH alias of the host

 @param path - host file path

 @returns whether the file exists

 @example
 ```ts
 await hostTextStands({ alias: 'x13-win', path: 'C:\\m.json' });
 ```
 */
export async function hostTextStands({
  alias,
  path,
}: {
  readonly alias: string;
  readonly path: string;
},): Promise<boolean> {
  /**
   What the existence check answered.
   */
  const answer = await runPowerShell({
    alias,
    script: `if (Test-Path -LiteralPath ${powerShellSingleQuoted(path,)}) { Write-Output 'PRESENT' } else { Write-Output 'ABSENT' }`,
  },);
  return answer.stdout
    .trim() === 'PRESENT';
}

//endregion Finish
