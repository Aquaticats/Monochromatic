/**
 Reading the published repository from the Worker, downloading its files and
 uploading new ones.

 @module
 */

import { mkdir, writeFile, } from 'node:fs/promises';
import { dirname, join, } from 'node:path';

import {
  isImmutableRepositoryPath,
  REPOSITORY_INDEX_PATH,
  REPOSITORY_PREFIX,
} from './music-player-flatpak-repository-order.ts';
import {
  parseRepositoryIndex,
  type RepositoryIndex,
  sha256OfBytes,
} from './music-player-flatpak-repository-files.ts';

/**
 HTTP status for a missing file.
 */
const NOT_FOUND_STATUS = 404;

/**
 HTTP status for a successful request.
 */
const OK_STATUS = 200;

/**
 Repository index read from the Worker plus its raw text.
 */
export interface FetchedRepositoryIndex {
  readonly index: RepositoryIndex;
  readonly rawText: string;
}

/**
 Build the URL of one bucket key under the Worker's base URL.

 @param baseUrl - Worker origin with no trailing slash

 @param path - bucket key with `/` separators

 @returns URL for that key

 @example
 ```ts
 repositoryUrl({ baseUrl: 'https://example.workers.dev', path: 'repo/summary.idx' });
 ```
 */
export function repositoryUrl({
  baseUrl,
  path,
}: {
  readonly baseUrl: string;
  readonly path: string;
}): string {
  return `${baseUrl}/${path.split('/',)
    .map(function encodeSegment(segment: string,): string {
      return encodeURIComponent(segment,);
    },)
    .join('/',)}`;
}

/**
 Fetch the published repository index.

 @param baseUrl - Worker origin with no trailing slash

 @returns the parsed index and its raw text, or `null` when the bucket has none
   yet (HTTP 404)

 @throws {@link Error} When the Worker answers with any other non-success
   status or the index does not parse

 @example
 ```ts
 const fetched = await fetchRepositoryIndex('https://example.workers.dev');
 ```
 */
export async function fetchRepositoryIndex(baseUrl: string,): Promise<FetchedRepositoryIndex | null> {
  /**
   Answer for the index key.
   */
  const response = await fetch(
    repositoryUrl({ baseUrl, path: REPOSITORY_INDEX_PATH, },),
    { method: 'GET', },
  );
  if (response.status === NOT_FOUND_STATUS) return null;
  if (response.status !== OK_STATUS) {
    throw new Error(`GET ${REPOSITORY_INDEX_PATH} answered ${String(response.status,)} ${response.statusText}. The Worker must serve the bucket anonymously for reads and the repository URL must point at it.`,);
  }
  /**
   Index text read from the body.
   */
  const rawText = await response.text();
  return { index: parseRepositoryIndex(rawText,), rawText, };
}

/**
 Check that an index path cannot leave the local repository directory.

 @param relativePath - path after the `repo/` prefix

 @returns nothing

 @throws {@link Error} When the path has an empty, `.` or `..` segment or a
   backslash

 @example
 ```ts
 assertSafeRepositoryRelativePath('objects/ab/cdef.filez');
 ```
 */
function assertSafeRepositoryRelativePath(relativePath: string,): void {
  if (relativePath.includes('\\',)) {
    throw new Error(`repository-index.json lists ${relativePath}, which has a backslash in it. Restore the index from a backup or delete it so the next release run publishes a fresh one.`,);
  }
  for (const segment of relativePath.split('/',)) {
    if ((segment === '') || (segment === '.') || (segment === '..')) {
      throw new Error(`repository-index.json lists ${relativePath}, which has an empty, . or .. path segment. Restore the index from a backup or delete it so the next release run publishes a fresh one.`,);
    }
  }
}

/**
 Download the repository files an index lists into a local repository
 directory.

 Content-addressed files must match the index's size and SHA-256, since a
 mismatch means a truncated or corrupt upload. Mutable files (the summary
 files, `config` and refs) are taken as the bucket holds them, because an
 interrupted earlier run can have replaced one before writing the new index.

 @param baseUrl - Worker origin with no trailing slash

 @param index - published index

 @param repositoryDirectory - local directory for `repo/` files

 @returns number of files written

 @throws {@link Error} When a download fails or an immutable file does not
   match the index

 @example
 ```ts
 const count = await downloadRepositoryFiles({ baseUrl, index, repositoryDirectory });
 ```
 */
export async function downloadRepositoryFiles({
  baseUrl,
  index,
  repositoryDirectory,
}: {
  readonly baseUrl: string;
  readonly index: RepositoryIndex;
  readonly repositoryDirectory: string;
}): Promise<number> {
  /**
   Files written so far.
   */
  let written = 0;
  for (const entry of index.files) {
    if (!entry.path.startsWith(REPOSITORY_PREFIX,)) continue;
    /**
     Path inside the local repository directory.
     */
    const relativePath = entry.path.slice(REPOSITORY_PREFIX.length,);
    assertSafeRepositoryRelativePath(relativePath,);
    /**
     Answer for one repository file.
     */
    const response = await fetch(
      repositoryUrl({ baseUrl, path: entry.path, },),
      { method: 'GET', },
    );
    if (response.status !== OK_STATUS) {
      throw new Error(`GET ${entry.path} answered ${String(response.status,)} ${response.statusText}. The bucket is missing a file repository-index.json lists; restore it from a backup or delete repository-index.json to rebuild the index from the files that exist.`,);
    }
    /**
     Downloaded bytes.
     */
    const bytes = Buffer.from(await response.arrayBuffer(),);
    if (isImmutableRepositoryPath(entry.path,)) {
      if ((bytes.byteLength !== entry.size) || (sha256OfBytes(bytes,) !== entry.sha256)) {
        throw new Error(`GET ${entry.path} returned ${String(bytes.byteLength,)} bytes with SHA-256 ${sha256OfBytes(bytes,)}, but repository-index.json lists ${String(entry.size,)} bytes with SHA-256 ${entry.sha256}. The stored file is truncated or corrupt; upload a complete copy or remove the affected version before publishing again.`,);
      }
    }
    /**
     Local destination of this file.
     */
    const destination = join(repositoryDirectory, relativePath,);
    await mkdir(
      dirname(destination,),
      { recursive: true, },
    );
    await writeFile(destination, bytes,);
    written += 1;
  }
  return written;
}

/**
 Upload one file to the Worker.

 @param baseUrl - Worker origin with no trailing slash

 @param path - bucket key

 @param body - file bytes

 @param writeToken - upload secret from the workflow secret

 @returns nothing

 @throws {@link Error} When the Worker refuses or fails the upload

 @example
 ```ts
 await uploadRepositoryFile({ baseUrl, path, body, writeToken });
 ```
 */
export async function uploadRepositoryFile({
  baseUrl,
  path,
  body,
  writeToken,
}: {
  readonly baseUrl: string;
  readonly path: string;
  readonly body: Buffer;
  readonly writeToken: string;
}): Promise<void> {
  /**
   HTTP Basic credential the Worker compares against its write secret.
   */
  const authorization = Buffer.from(`release:${writeToken}`,).toString('base64',);
  /**
   Answer to the upload.
   */
  const response = await fetch(
    repositoryUrl({ baseUrl, path, },),
    {
      method: 'PUT',
      headers: {
        Authorization: `Basic ${authorization}`,
        'Content-Type': 'application/octet-stream',
      },
      body,
    },
  );
  if (!response.ok) {
    /**
     Response text, bounded so an HTML error page cannot flood the log.
     */
    const responseText = (await response.text()).slice(0, 500,);
    throw new Error(`PUT ${path} answered ${String(response.status,)} ${response.statusText}${responseText === '' ? '' : `: ${responseText}`}. The repository now has only files uploaded before this one; the old summary still points at the old version. Fix the cause and rerun the release step, which uploads the remaining changed files.`,);
  }
}
