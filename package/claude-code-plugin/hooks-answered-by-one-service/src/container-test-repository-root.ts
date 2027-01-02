/**
 Where the repository root is from a folder inside it, and the pinned Node artifact the container proof installs.

 @module
 */

import {
  access,
} from 'node:fs/promises';
import {
  join,
  resolve,
  sep,
} from 'node:path';
import {
  StepFailedError,
} from './container-test-host-commands.ts';

/**
 The shape of the Node artifact rows of `chromapm.lock.json` this proof reads.
 */
export type NodeArtifact = {
  readonly url: string;
  readonly sha256: string;
};

/**
 Says whether a path is there, without throwing for a missing one.

 @param path - the path to look for

 @returns whether the path can be reached

 @example
 ```ts
 const there = await pathExists('/repo/pants.toml');
 ```
 */
async function pathExists(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (error) {
    if (Error.isError(error,)) {
      return false;
    }
    return false;
  }
}

/**
 Reads one field of a parsed JSON value.

 @param value - the parsed value

 @param key - the field's name

 @returns the field's value, as anything

 @example
 ```ts
 const tools = fieldAt({ value: lock, key: 'tools', });
 ```
 */
function fieldAt({
  value,
  key,
}: {
  readonly value: unknown;
  readonly key: string;
},): unknown {
  if (((typeof value) !== 'object') || (value === null)) {
    return undefined;
  }
  return Reflect.get(
    value,
    key,
  );
}

/**
 Reads one artifact row of `chromapm.lock.json` for the linux-x64 Node release.

 @param lock - the parsed tool lock

 @returns the artifact's URL and sha256

 @throws Error when the lock names no such artifact

 @example
 ```ts
 const artifact = artifactOf({ lock, });
 ```
 */
export function artifactOf({ lock, }: { readonly lock: unknown },): NodeArtifact {
  /**
   The artifact record, read field by field from the parsed JSON.
   */
  const artifact = fieldAt({
    value: fieldAt({
      value: fieldAt({
        value: fieldAt({
          value: lock,
          key: 'tools',
        },),
        key: 'node',
      },),
      key: 'artifacts',
    },),
    key: 'linux-x64',
  },);
  /**
   The artifact's download address.
   */
  const url = fieldAt({
    value: artifact,
    key: 'url',
  },);
  /**
   The artifact's sha256 digest.
   */
  const sha256 = fieldAt({
    value: artifact,
    key: 'sha256',
  },);
  if (((typeof url) !== 'string') || ((typeof sha256) !== 'string')) {
    throw new Error('chromapm.lock.json names no linux-x64 Node artifact',);
  }
  return {
    url,
    sha256,
  };
}

/**
 Finds the repository root by walking up from a folder to the one holding `pants.toml`.

 @param start - the folder to walk up from

 @returns the repository root

 @throws StepFailedError when no folder up to the filesystem root holds `pants.toml`

 @example
 ```ts
 await findRepositoryRoot({ start: process.cwd(), });
 ```
 */
export async function findRepositoryRoot({ start, }: { readonly start: string },): Promise<string> {
  /**
   The folder's path split at the separator.
   */
  const segments = resolve(start,)
    .split(sep,);
  /**
   Every folder from the start up to the filesystem root.
   */
  const folders = segments.map(function folderAt(
    _segment,
    index,
  ) {
    return segments.slice(
      0,
      index + 1,
    )
      .join(sep,)
      || sep;
  },)
    .toReversed();
  for (const folder of folders) {
    // One folder is looked at, then the next nearer the root, which is the walk itself.
    // oxlint-disable-next-line eslint/no-await-in-loop
    if (await pathExists(join(
      folder,
      'pants.toml',
    ),)) {
      return folder;
    }
  }
  throw new StepFailedError(`no folder from ${start} up to the filesystem root holds pants.toml`,);
}
