/**
 Reading, hashing and describing the Flatpak repository files the release step
 compares and uploads.

 @module
 */

import { createHash, } from 'node:crypto';
import { readFile, readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import { REPOSITORY_PREFIX, } from './music-player-flatpak-repository-order.ts';

/**
 Directory, relative to the repository root, that holds the two description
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
 Text in both templates that the release step replaces with the base64 encoded
 public signing keys.
 */
export const GPG_KEY_PLACEHOLDER = '@MUSIC_PLAYER_FLATPAK_GPG_KEY@';

/**
 Local lock file OSTree writes beside the repository's `config`.
 */
const OSTREE_LOCK_FILE_NAME = '.lock';

/**
 Local directory OSTree writes outside the repository when importing.
 */
const UNCOMPRESSED_CACHE_DIRECTORY_NAME = 'uncompressed-objects-cache';

/**
 Base of the strings every repository object hash uses.
 */
const HASH_ENCODING = 'hex';

/**
 One file as listed in the repository index.
 */
export interface RepositoryFileEntry {
  readonly path: string;
  readonly sha256: string;
  readonly size: number;
}

/**
 The list of published files the release step reads and writes.
 */
export interface RepositoryIndex {
  readonly version: string;
  readonly commit: string;
  readonly files: readonly RepositoryFileEntry[];
}

/**
 One local repository file with its hash and size.
 */
export interface LocalRepositoryFile {
  readonly path: string;
  readonly absolutePath: string;
  readonly sha256: string;
  readonly size: number;
}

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
  return createHash('sha256',).update(bytes,).digest(HASH_ENCODING,);
}

/**
 Whether a relative path is local OSTree working state that is never
 published.

 @param relativePath - path from the repository directory, with `/` separators

 @returns `true` for `.lock` and anything under `uncompressed-objects-cache`

 @example
 ```ts
 isLocalRepositoryState('.lock'); // true
 isLocalRepositoryState('objects/ab/cdef.filez'); // false
 ```
 */
function isLocalRepositoryState(relativePath: string,): boolean {
  if (relativePath === OSTREE_LOCK_FILE_NAME) return true;
  return relativePath.split('/',).includes(UNCOMPRESSED_CACHE_DIRECTORY_NAME,);
}

/**
 Hash every published file in a local OSTree repository directory.

 @param repositoryDirectory - local `repo` directory

 @returns files keyed under `repo/`, sorted by path

 @throws {@link Error} When a file cannot be read

 @example
 ```ts
 const files = await localRepositoryFiles('/tmp/work/repo');
 ```
 */
export async function localRepositoryFiles({
  repositoryDirectory,
}: {
  readonly repositoryDirectory: string;
}): Promise<readonly LocalRepositoryFile[]> {
  /**
   Paths still to visit, as paths relative to the repository directory.
   */
  const pending = [''];
  /**
   Hashed files found so far.
   */
  const found: LocalRepositoryFile[] = [];
  while (pending.length > 0) {
    /**
     Relative directory to list next.
     */
    const relativeDirectory = pending.pop() ?? '';
    /**
     Entries of that directory.
     */
    const entries = await readdir(
      join(repositoryDirectory, relativeDirectory,),
      { withFileTypes: true, },
    );
    for (const entry of entries) {
      /**
       Path relative to the repository directory, with `/` separators.
       */
      const relativePath = relativeDirectory === ''
        ? entry.name
        : `${relativeDirectory}/${entry.name}`;
      if (entry.isDirectory()) {
        if (relativePath.split('/',).includes(UNCOMPRESSED_CACHE_DIRECTORY_NAME,)) continue;
        pending.push(relativePath,);
        continue;
      }
      if (isLocalRepositoryState(relativePath,)) continue;
      /**
       Absolute path of this file.
       */
      const absolutePath = join(repositoryDirectory, relativePath,);
      /**
       This file's bytes.
       */
      const bytes = await readFile(absolutePath,);
      found.push({
        path: `${REPOSITORY_PREFIX}${relativePath}`,
        absolutePath,
        sha256: sha256OfBytes(bytes,),
        size: bytes.byteLength,
      },);
    }
  }
  return found.toSorted(function byPath(left: LocalRepositoryFile, right: LocalRepositoryFile,): number {
    return left.path < right.path ? -1 : (left.path > right.path ? 1 : 0);
  },);
}

/**
 Read one template and put the public key into it.

 @param templatePath - path of the template file

 @param publicKeyBase64 - base64 of the concatenated binary public keys

 @returns template text with {@link GPG_KEY_PLACEHOLDER} replaced

 @throws {@link Error} When the template does not contain the placeholder

 @example
 ```ts
 const text = await renderedTemplate({ templatePath: 'music-player.flatpakrepo', publicKeyBase64 });
 ```
 */
export async function renderedTemplate({
  templatePath,
  publicKeyBase64,
}: {
  readonly templatePath: string;
  readonly publicKeyBase64: string;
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
  );
}

/**
 Serialize the repository index the way the release step stores it.

 @param index - index to serialize

 @returns pretty JSON ending in a newline

 @example
 ```ts
 const text = repositoryIndexText({ version: '1.0.0', commit: 'abc', files: [] });
 ```
 */
export function repositoryIndexText(index: RepositoryIndex,): string {
  return `${JSON.stringify(index, null, 2,)}\n`;
}

/**
 Parse an index read from the bucket.

 @param text - JSON text read from `repository-index.json`

 @returns the parsed index

 @throws {@link Error} When the JSON or one of its fields is missing or has the wrong type

 @example
 ```ts
 const index = parseRepositoryIndex('{"version":"1.0.0","commit":"abc","files":[]}');
 ```
 */
export function parseRepositoryIndex(text: string,): RepositoryIndex {
  /**
   Parsed JSON value.
   */
  let parsed: unknown;
  try {
    parsed = JSON.parse(text,) as unknown;
  }
  catch (error) {
    throw new Error(`repository-index.json is not valid JSON (${String(error,)}). Restore it from a backup or delete it to let the release step publish a fresh repository index on the next run. The bucket keeps its files either way.`,);
  }
  if (((typeof parsed) !== 'object') || (parsed === null)) {
    throw new Error('repository-index.json is not a JSON object. Restore it from a backup or delete it to let the release step publish a fresh repository index on the next run.',);
  }
  /**
   Value read as a record.
   */
  const record = parsed as Record<string, unknown>;
  /**
   Version field.
   */
  const version = record.version;
  /**
   Commit field.
   */
  const commit = record.commit;
  /**
   Files field.
   */
  const files = record.files;
  if (((typeof version) !== 'string') || ((typeof commit) !== 'string') || (!Array.isArray(files,))) {
    throw new Error('repository-index.json must have string fields version and commit and an array field files. Restore it from a backup or delete it to let the release step publish a fresh repository index on the next run.',);
  }
  return {
    version,
    commit,
    files: files.map(function readEntry(entry: unknown,): RepositoryFileEntry {
      if (((typeof entry) !== 'object') || (entry === null)) {
        throw new Error('An entry in repository-index.json files is not an object. Restore the file from a backup or delete it to let the release step publish a fresh repository index on the next run.',);
      }
      /**
       Entry read as a record.
       */
      const entryRecord = entry as Record<string, unknown>;
      if (
        ((typeof entryRecord.path) !== 'string')
        || ((typeof entryRecord.sha256) !== 'string')
        || ((typeof entryRecord.size) !== 'number')
      ) {
        throw new Error('An entry in repository-index.json files needs string path and sha256 fields and a number size field. Restore the file from a backup or delete it to let the release step publish a fresh repository index on the next run.',);
      }
      return {
        path: entryRecord.path,
        sha256: entryRecord.sha256,
        size: entryRecord.size,
      };
    },),
  };
}

/**
 Bucket keys whose bytes or presence differ between the previous index and the
 new file list.

 @param previous - index read from the bucket, or `undefined` on first publish

 @param next - files that will be published after this run

 @returns changed paths, sorted

 @example
 ```ts
 changedRepositoryPaths(previous, next);
 ```
 */
export function changedRepositoryPaths({
  previous,
  next,
}: {
  readonly previous: RepositoryIndex | undefined;
  readonly next: readonly RepositoryFileEntry[];
}): readonly string[] {
  /**
   Known previous entries by path.
   */
  const previousByPath = new Map(
    (previous?.files ?? []).map(function byPath(entry: RepositoryFileEntry,): [string, RepositoryFileEntry] {
      return [entry.path, entry,];
    },),
  );
  return next
    .filter(function differs(entry: RepositoryFileEntry,): boolean {
      /**
       Entry from the previous index, when it exists.
       */
      const old = previousByPath.get(entry.path,);
      if (old === undefined) return true;
      return (old.sha256 !== entry.sha256) || (old.size !== entry.size);
    },)
    .map(function takePath(entry: RepositoryFileEntry,): string {
      return entry.path;
    },)
    .toSorted();
}
