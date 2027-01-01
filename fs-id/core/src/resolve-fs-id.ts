/**
 Filesystem identity of a path, as the Rust library resolves it.
 
 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  FsIdResolutionError,
  UnsupportedFsIdPlatformError,
} from './errors.ts';
import { assertFsId, } from './identity-text.ts';
import { rustAnswer, } from './rust-library.ts';
import {
  FS_ID_SOURCES,
  type FsIdResolution,
  type FsIdSource,
} from './types.ts';

/**
 Package logger root.
 
 @example
 ```ts
 l.debug('resolving');
 ```
 */
const l = tagged({ tag: 'fs-id', },);

/**
 Names of the mechanisms, for checking a word the library gave.
 */
const SOURCES: ReadonlySet<string> = new Set(FS_ID_SOURCES,);

/**
 Checks that a word names a mechanism.
 
 @param word - second line of a resolved answer
 
 @returns whether it is one this package knows
 */
function isSource(word: string,): word is FsIdSource {
  return SOURCES.has(word,);
}

/**
 Reads the lines of one answer.
 
 @param answer - lines from `rustAnswer`
 
 @returns the resolution
 
 @throws FsIdResolutionError when no filesystem could be named
 
 @throws UnsupportedFsIdPlatformError when the library knows no mechanism for this system
 
 @example
 ```ts
 resolutionFrom('stable\nfs-uuid\nfs-uuid_abcd\n',);
 ```
 */
export function resolutionFrom(answer: string,): FsIdResolution {
  /**
   How long the identity lasts or what went wrong, the mechanism and the identity;
   the rest is free text that may hold line breaks.
   */
  const [kind = '', source = '', value = '', ...rest] = answer.split('\n',);
  if (kind === 'unsupported')
    throw new UnsupportedFsIdPlatformError(source,);
  if (kind === 'failed')
    throw new FsIdResolutionError(answer.slice('failed\n'.length,),);
  if (((kind !== 'stable') && (kind !== 'runtime')) || (!isSource(source,)))
    throw new FsIdResolutionError(`the Rust library gave an answer this package cannot read: ${JSON.stringify(answer,)}`,);
  assertFsId(value,);
  /**
   Why there is no stable identity, empty for a stable one.
   */
  const reason = rest.join('\n',);
  if (reason === '') {
    return {
      value,
      stable: kind === 'stable',
      source,
    };
  }
  return {
    value,
    stable: kind === 'stable',
    source,
    reason,
  };
}

/**
 Resolves filesystem identity for existing path on current host.
 
 Nothing is remembered between calls, because another volume may be mounted at
 the same path by then.
 
 @param path - Existing path whose containing filesystem is identified
 
 @param emitDiagnostics - whether this package logs degraded and failed resolution
 
 @param preserveTargetPath - whether to skip canonicalizing the path; relative paths are made absolute without resolving links, and the operating system may still follow a link when asked
 
 @returns Stable preferred or explicitly caller-reported degraded identity
 
 @throws when host has no strategy or no identity mechanism succeeds
 
 @example
 ```ts
 const result = await resolveFsId({ path: process.cwd() });
 ```
 */
export async function resolveFsId({
  path,
  emitDiagnostics = true,
  preserveTargetPath = false,
}: {
  readonly path: string;
  readonly emitDiagnostics?: boolean;
  readonly preserveTargetPath?: boolean;
},): Promise<FsIdResolution> {
  if (path.includes('\0',))
    throw new FsIdResolutionError(`no path holds a zero character: ${JSON.stringify(path,)}`,);
  try {
    /**
     Resolution before any warning about it.
     */
    const resolution = resolutionFrom(await rustAnswer({
      path,
      preserveTargetPath,
    },),);
    if (emitDiagnostics && (resolution.reason !== undefined))
      l.warn(`filesystem identity for ${path} is runtime-only and may change after reboot: ${resolution.reason}`,);
    return resolution;
  }
  catch (error: unknown) {
    if (emitDiagnostics)
      l.error(`filesystem identity resolution failed for ${path}: ${caughtValueText(error,)}`,);
    throw error;
  }
}
