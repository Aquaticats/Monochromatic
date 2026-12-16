/**
 Hashing utilities for the build cache.
 
 Provides SHA-256 content hashing and a content fingerprint for cache
 invalidation.
 */
import { createHash, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';

import readdir from 'tiny-readdir-glob';

/**
 Computes a SHA-256 hex digest of a string.
 
 @param input - string to hash
 
 @returns hex-encoded SHA-256 digest
 
 @example
 ```ts
 const hash = sha256('hello world');
 ```
 */
export function sha256(input: string,): string {
  return createHash('sha256',)
    .update(input,)
    .digest('hex',);
}

/**
 Computes a content fingerprint for all files matching a glob pattern.
 
 When any matched file's contents change, or a file is added, removed, or
 renamed, all cached content entries are invalidated. Each path and its file
 contents are hashed, so a change that preserves the mtime still moves the
 fingerprint and a future-dated file cannot hide later edits.
 
 @param glob - glob pattern matching pipeline source files
 
 @returns SHA-256 hex digest over every matched path and its contents
 
 @example
 ```ts
 const fingerprint = await computePipelineFingerprint('src/{lib,component,client}/**\/*.ts');
 ```
 */
export async function computePipelineFingerprint(
  glob: string,
): Promise<string> {
  /**
   Glob expansion result; `.files` holds the matched paths used downstream.
   */
  const result = await readdir(glob,);
  /**
   Matched paths in a stable order, so directory listing order cannot move the digest.
   */
  const paths = result.files
    .toSorted();
  /**
   Matched paths paired with their bytes, read in parallel and kept in path order.
   */
  const entries = await Promise.all(paths.map(async function readMatched(path,) {
    return {
      path,
      contents: await readFile(path,),
    };
  },),);
  /**
   SHA-256 accumulator over every path and its bytes.
   */
  const digest = createHash('sha256',);
  for (const {
    path,
    contents,
  } of entries) {
    digest.update(path,);
    digest.update('\0',);
    digest.update(contents,);
    digest.update('\0',);
  }
  return digest.digest('hex',);
}
