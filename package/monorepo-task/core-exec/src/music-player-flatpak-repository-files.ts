/**
 Reading, hashing and describing the Flatpak repository files the release step
 compares and uploads.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  readFile,
  readdir,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';

import { REPOSITORY_PREFIX, } from './music-player-flatpak-repository-order.ts';

/**
 Directory, relative to the repository root, holding the two description
 templates.
 */
export const DESCRIPTION_TEMPLATE_DIRECTORY = 'package/music-player/desktop-app/flatpak';

/**
 Name of the repository description template and published file.
 */
export const FLATPAKREPO_FILE_NAME = 'music-player.flatpakrepo';

/**
 Name of the application description template and published file.
 */
export const FLATPAKREF_FILE_NAME = 'music-player.flatpakref';

/**
 Text in the application template replaced with the Flathub runtime repository address.
 */
export const RUNTIME_REPOSITORY_PLACEHOLDER = '@MUSIC_PLAYER_FLATPAK_RUNTIME_REPOSITORY@';

/**
 Text in both templates replaced with the base64 encoded public signing keys.
 */
export const GPG_KEY_PLACEHOLDER = '@MUSIC_PLAYER_FLATPAK_GPG_KEY@';

/**
 Text in both templates replaced with the Worker origin.
 */
export const REPOSITORY_URL_PLACEHOLDER = '@MUSIC_PLAYER_FLATPAK_REPOSITORY_URL@';

/**
 Worker origin of the deployed Flatpak repository, which the single file carries as its update source.
 */
export const DEFAULT_FLATPAK_REPOSITORY_URL = 'https://music-player-flatpak.aquaticat.workers.dev';

/**
 Address of the runtime repository description the single file carries for Flathub.
 */
export const FLATPAK_RUNTIME_REPOSITORY_URL = 'https://dl.flathub.org/repo/flathub.flatpakrepo';

/**
 Local lock file OSTree writes beside the repository's `config`.
 */
const OSTREE_LOCK_FILE_NAME = '.lock';

/**
 Local directory OSTree writes outside the repository when importing.
 */
const UNCOMPRESSED_CACHE_DIRECTORY_NAME = 'uncompressed-objects-cache';

/**
 One published file with its hash and size.
 */
export type RepositoryFileEntry = {
  readonly path: string;
  readonly sha256: string;
  readonly size: number;
};

/**
 One local repository file with its hash, size and absolute path.
 */
export type LocalRepositoryFile = {
  readonly absolutePath: string;
} & RepositoryFileEntry;

/**
 SHA-256 of some bytes as hexadecimal text.

 @param bytes - content to hash

 @returns lowercase hexadecimal SHA-256

 @example
 ```ts
 sha256OfBytes(Buffer.from('abc')); // 'ba7816bf...'
 ```
 */
export function sha256OfBytes(bytes: Buffer,): string {
  return createHash('sha256',)
    .update(bytes,)
    .digest('hex',);
}

/**
 Whether a relative path is local OSTree working state that is never
 published.

 @param relativePath - path from the repository directory, with `/` separators

 @returns `true` for `.lock` and anything under `uncompressed-objects-cache`

 @example
 ```ts
 isLocalRepositoryState('.lock'); // true
 ```
 */
function isLocalRepositoryState(relativePath: string,): boolean {
  if (relativePath === OSTREE_LOCK_FILE_NAME) return true;
  return relativePath.split('/',)
    .includes(UNCOMPRESSED_CACHE_DIRECTORY_NAME,);
}

/**
 Hash every published file in a local OSTree repository directory.

 @param repositoryDirectory - local `repo` directory

 @returns files keyed under `repo/`, sorted by path

 @throws {@link Error} When a file cannot be read

 @example
 ```ts
 const files = await localRepositoryFiles({ repositoryDirectory: '/tmp/work/repo' });
 ```
 */
export async function localRepositoryFiles({
  repositoryDirectory,
}: {
  readonly repositoryDirectory: string;
}): Promise<readonly LocalRepositoryFile[]> {
  /**
   Every entry under the repository directory, recursively.
   */
  const entries = await readdir(
    repositoryDirectory,
    {
      recursive: true,
      withFileTypes: true,
    },
  );
  /**
   Relative paths of the files that are published.
   */
  const relativePaths = entries
    .filter(function isFile(entry,) {
      return entry.isFile();
    },)
    .map(function relativePath(entry,) {
      /**
       Directory relative to the repository directory.
       */
      const directory = relative(
        repositoryDirectory,
        entry.parentPath,
      );
      return directory === '' ? entry.name : `${directory}/${entry.name}`;
    },)
    .filter(function isPublished(relativePath: string,): boolean {
      return (!relativePath.split('/',)
        .includes(UNCOMPRESSED_CACHE_DIRECTORY_NAME,))
        && (!isLocalRepositoryState(relativePath,));
    },);
  /**
   Hashed published files.
   */
  const found = await Promise.all(relativePaths.map(async function hashOne(relativePath: string,): Promise<LocalRepositoryFile> {
    /**
     Absolute path of this file.
     */
    const absolutePath = join(
      repositoryDirectory,
      relativePath,
    );
    /**
     This file's bytes.
     */
    const bytes = await readFile(absolutePath,);
    return {
      path: `${REPOSITORY_PREFIX}${relativePath}`,
      absolutePath,
      sha256: sha256OfBytes(bytes,),
      size: bytes.byteLength,
    };
  },));
  return found.toSorted(function byPath(
    left: LocalRepositoryFile,
    right: LocalRepositoryFile,
  ): number {
    return left.path < right.path ? -1 : (left.path > right.path ? 1 : 0);
  },);
}

/**
 Read one template and put the public key into it.

 @param templatePath - path of the template file

 @param publicKeyBase64 - base64 of the concatenated binary public keys

 @param repositoryUrl - Worker origin with no trailing slash

 @returns template text with {@link GPG_KEY_PLACEHOLDER}, {@link REPOSITORY_URL_PLACEHOLDER} and
   {@link RUNTIME_REPOSITORY_PLACEHOLDER} replaced

 @throws {@link Error} When the template does not contain the placeholder

 @example
 ```ts
 const text = await renderedTemplate({ templatePath: 'music-player.flatpakrepo', publicKeyBase64 });
 ```
 */
export async function renderedTemplate({
  templatePath,
  publicKeyBase64,
  repositoryUrl,
}: {
  readonly templatePath: string;
  readonly publicKeyBase64: string;
  readonly repositoryUrl: string;
}): Promise<string> {
  /**
   Template text as committed.
   */
  const template = await readFile(
    templatePath,
    'utf8',
  );
  if (!template.includes(GPG_KEY_PLACEHOLDER,)) {
    throw new Error(`The template ${templatePath} does not contain ${GPG_KEY_PLACEHOLDER}, so the release step cannot put the signing key into it. Restore the placeholder in the template file.`,);
  }
  return template.replaceAll(
    GPG_KEY_PLACEHOLDER,
    publicKeyBase64,
  )
    .replaceAll(
    REPOSITORY_URL_PLACEHOLDER,
    repositoryUrl,
    )
    .replaceAll(
    RUNTIME_REPOSITORY_PLACEHOLDER,
    FLATPAK_RUNTIME_REPOSITORY_URL,
    );
}

/**
 Index files by bucket key for comparison.

 @param files - files to index

 @returns entries by path

 @example
 ```ts
 const byPath = filesByPath(files);
 ```
 */
export function filesByPath(files: readonly RepositoryFileEntry[],): ReadonlyMap<string, RepositoryFileEntry> {
  return new Map(
    files.map(function byPath(entry: RepositoryFileEntry,): [
      string,
      RepositoryFileEntry
    ] {
      return [
        entry.path,
        entry,
      ];
    },),
  );
}

/**
 Bucket keys that are new or whose bytes changed against the pulled tree.

 @param pulled - files present in the pulled repository, by path

 @param after - files in the local repository after the update

 @returns paths present after and absent or different in `pulled`, sorted

 @example
 ```ts
 changedRepositoryPaths({ pulled, after });
 ```
 */
export function changedRepositoryPaths({
  pulled,
  after,
}: {
  readonly pulled: ReadonlyMap<string, RepositoryFileEntry>;
  readonly after: readonly RepositoryFileEntry[];
}): readonly string[] {
  return after
    .filter(function differs(entry: RepositoryFileEntry,): boolean {
      /**
       Entry from the pulled tree, when it existed.
       */
      const old = pulled.get(entry.path,);
      if (old === undefined) return true;
      return (old.sha256 !== entry.sha256) || (old.size !== entry.size);
    },)
    .map(function takePath(entry: RepositoryFileEntry,): string {
      return entry.path;
    },)
    .toSorted();
}
