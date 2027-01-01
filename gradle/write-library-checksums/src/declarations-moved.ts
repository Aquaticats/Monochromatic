/**
 Whether a build's library declarations changed since its checksum file was written: the file names a digest of the
 declarations it was written from, and they are digested again.

 The file has to say so itself. A change to a declaring file that moves no library leaves every checksum as it was, so
 nothing but that line would tell a written file from a stale one, and the build would be run again every night.

 @module
 */

import { createHash, } from 'node:crypto';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CHECKSUM_FILE,
  declarationsDigestIn,
} from './checksum-file.ts';

/**
 One digest of everything that declares a build's libraries.

 @param build - the build's folder

 @param declarations - the declaring files, from that folder

 @returns the SHA-256 over each file's name and content, in the order of their names

 @example
 ```ts
 await declarationsDigest({ build: 'package/linter/kotlin', declarations: ['settings.gradle.kts'], });
 ```
 */
export async function declarationsDigest({
  build,
  declarations,
}: {
  readonly build: string;
  readonly declarations: readonly string[];
},): Promise<string> {
  /**
   The files in an order that does not depend on how they were listed.
   */
  const ordered = declarations.toSorted();
  /**
   Their contents, in that order.
   */
  const contents = await Promise.all(ordered.map(async function contentOf(declaration: string,): Promise<string> {
    return await readFile(
      join(
        build,
        declaration,
      ),
      'utf8',
    );
  },),);
  /**
   The digest being fed, each part ended by a NUL, which no such file holds, so that no two sets of files read alike.
   */
  const hash = createHash('sha256',);
  for (const [index, declaration,] of ordered.entries()) hash.update(`${declaration}\0${contents[index] ?? ''}\0`,);
  return hash.digest('hex',);
}

/**
 Whether a build's checksum file is due to be written again: it is not there, or its declarations are not those it was
 written from.

 @param build - the build's folder

 @param declarations - the declaring files, from that folder

 @returns whether it is due

 @example
 ```ts
 await declarationsMoved({ build: 'package/linter/kotlin', declarations: ['settings.gradle.kts'], });
 ```
 */
export async function declarationsMoved({
  build,
  declarations,
}: {
  readonly build: string;
  readonly declarations: readonly string[];
},): Promise<boolean> {
  try {
    /**
     The committed or last written file.
     */
    const written = await readFile(
      join(
        build,
        CHECKSUM_FILE,
      ),
      'utf8',
    );
    return declarationsDigestIn(written,) !== (await declarationsDigest({
      build,
      declarations,
    },));
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && (error.code === 'ENOENT'))
      return true;
    throw error;
  }
}

/**
 The builds, out of those asked about, whose checksum file is due to be written again. Only files are read and hashed, so a
 caller that must compile nothing can ask.

 @param repository - the repository's folder

 @param builds - each build's folder from the repository and its declaring files

 @returns the builds that are due, in the order given

 @example
 ```ts
 await movedBuildsOf({ repository: '.', builds: [], },);
 ```
 */
export async function movedBuildsOf<const Build extends {
  readonly folder: string;
  readonly declarations: readonly string[];
},>({
  repository,
  builds,
}: {
  readonly repository: string;
  readonly builds: readonly Build[];
},): Promise<readonly Build[]> {
  /**
   Whether each build is due, in the order given.
   */
  const due = await Promise.all(builds.map(async function isDue(build: Build,): Promise<boolean> {
    return await declarationsMoved({
      build: join(
        repository,
        build.folder,
      ),
      declarations: build.declarations,
    },);
  },),);
  return builds.filter(function isMoved(
    _build: Build,
    at: number,
  ): boolean {
    return due[at] === true;
  },);
}
