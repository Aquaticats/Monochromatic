// Values the gate image build reads: lock rows, parsed records and paths that may be absent.

import {
  access,
} from 'node:fs/promises';

//region Sentinels and constants

/**
 Sentinel saying a command printed no value where one was asked for.
 */
export const NO_VALUE: unique symbol = Symbol('the command printed no requested value',);

/**
 Sentinel saying a file or folder with the looked-for path does not exist.
 */
export const NO_PATH: unique symbol = Symbol('the looked-for path does not exist',);

/**
 The platform whose archive every host of this gate runs.
 */
export const LOCKED_PLATFORM = 'linux-x64';

//endregion Sentinels and constants

//region Values

/**
 One lock row's artifact: where to fetch it and the sha256 it must match.
 */
export type Artifact = {
  /**
   The URL the locked archive is fetched from.
   */
  readonly url: string;
  /**
   The sha256 digest the fetched archive must match.
   */
  readonly sha256: string;
};

/**
 Whether one parsed value is a plain record whose named fields can be read.

 @param value - parsed value to inspect

 @returns whether the value holds named fields

 @example
 ```ts
 isRecord(JSON.parse('{}')); // true
 ```
 */
export function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 The binary name one lock row installs.

 @param row - the lock row name

 @returns the binary name the Containerfile copies

 @throws Error when the row is no locked tool of this build

 @example
 ```ts
 binaryNameOf({ row: 'cargo:monochromatic-lint' }); // 'monochromatic-lint'
 ```
 */
export function binaryNameOf({ row, }: { readonly row: string },): string {
  if (row === 'cargo:monochromatic-file-enforcer-cli')
    return 'file-enforcer';
  if (row === 'cargo:monochromatic-lint')
    return 'monochromatic-lint';
  throw new Error(`no binary name is known for ${row}`,);
}

/**
 Whether one parsed value is a lock artifact with a URL and digest.

 @param value - parsed artifact to inspect

 @returns whether the value carries both artifact fields

 @example
 ```ts
 isArtifact({ url: 'https://example.test/a', sha256: 'x' }); // true
 ```
 */
export function isArtifact(value: unknown,): value is Artifact {
  return isRecord(value,)
    && ((typeof value.url) === 'string')
    && ((typeof value.sha256) === 'string');
}

/**
 The first whitespace-separated word of one text.

 @param text - text whose first word is wanted

 @returns the first word, or {@link NO_VALUE} when the text holds none

 @example
 ```ts
 firstWordOf({ text: 'ubuntu:24.04 rest' }); // 'ubuntu:24.04'
 ```
 */
export function firstWordOf({ text, }: { readonly text: string },): string | typeof NO_VALUE {
  /**
   The text without its leading whitespace.
   */
  const trimmed = text.trimStart();
  if (trimmed.length === 0)
    return NO_VALUE;
  for (let at = 0; at < trimmed.length; at += 1) {
    /**
     The character at this position.
     */
    const character = trimmed[at] ?? '';
    if ((character === ' ') || (character === '\t')
      || (character === '\n')
      || (character === '\r'))
      return trimmed.slice(
        0,
        at,
      );
  }
  return trimmed;
}

/**
 Whether a path exists on this machine.

 @param path - the path to look at

 @returns whether an entry holds that path

 @throws Error for a filesystem failure other than absence

 @example
 ```ts
 await pathExists({ path: '/tmp' }); // true
 ```
 */
export async function pathExists({ path, }: { readonly path: string },): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (caught: unknown) {
    if (((typeof caught) === 'object') && (caught !== null)
      && ('code' in caught)
      && (caught.code === 'ENOENT'))
      return false;
    throw caught;
  }
}

//endregion Values
