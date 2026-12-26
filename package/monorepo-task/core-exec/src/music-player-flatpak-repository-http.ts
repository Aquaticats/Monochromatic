/**
 Reading the published OSTree repository over HTTP, pulling its history into
 the local copy, and uploading new or changed files.

 @module
 */

import { runProgramOrEnd, } from './github-actions-step-support.ts';

/**
 HTTP status for a missing file.
 */
const NOT_FOUND_STATUS = 404;

/**
 HTTP status for a successful request.
 */
const OK_STATUS = 200;

/**
 OSTree remote name used only inside this run.
 */
const PULL_REMOTE_NAME = 'music-player-published';

/**
 Ref of the published Flatpak branch.
 */
const PUBLISHED_REF = 'app/dev.monochromatic.musicplayer/x86_64/stable';

/**
 Largest slice of an upload error response kept in a thrown error.
 */
const MAXIMUM_RESPONSE_TEXT_LENGTH = 500;

/**
 Build the URL of one bucket key under the Worker's base URL.

 @param baseUrl - Worker origin with no trailing slash

 @param path - bucket key with `/` separators

 @returns URL for that key

 @example
 ```ts
 repositoryUrl({ baseUrl: 'https://example.workers.dev', path: 'repo/summary' });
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
 Whether the Worker already serves a published repository summary (`repo/summary`).

 @param baseUrl - Worker origin with no trailing slash

 @returns `true` when `/repo/summary` answers 200, `false` on 404

 @throws {@link Error} On any other status

 @example
 ```ts
 const exists = await repositoryHasSummary('https://example.workers.dev');
 ```
 */
export async function repositoryHasSummary(baseUrl: string,): Promise<boolean> {
  /**
   Answer to the summary probe.
   */
  const response = await fetch(
    repositoryUrl({
      baseUrl,
      path: 'repo/summary',
    },),
    { method: 'HEAD', },
  );
  if (response.status === NOT_FOUND_STATUS) return false;
  if (response.status !== OK_STATUS) {
    throw new Error(`HEAD repo/summary answered ${String(response.status,)} ${response.statusText}. The Worker must serve the bucket anonymously for reads and the repository URL must point at it.`,);
  }
  return true;
}

/**
 Pull the published repository's ref and history into an empty local archive
 repository over HTTP.

 @param baseUrl - Worker origin with no trailing slash

 @param repositoryDirectory - initialized local archive repository

 @throws {@link Error} When OSTree fails

 @example
 ```ts
 await pullRepository({ baseUrl, repositoryDirectory });
 ```
 */
export async function pullRepository({
  baseUrl,
  repositoryDirectory,
}: {
  readonly baseUrl: string;
  readonly repositoryDirectory: string;
}): Promise<void> {
  await runProgramOrEnd({
    file: 'ostree',
    args: [
      `--repo=${repositoryDirectory}`,
      'remote',
      'add',
      '--no-gpg-verify',
      PULL_REMOTE_NAME,
      `${baseUrl}/repo`,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'ostree',
    args: [
      `--repo=${repositoryDirectory}`,
      'pull',
      '--mirror',
      '--depth=-1',
      PULL_REMOTE_NAME,
      PUBLISHED_REF,
    ],
    cwd: process.cwd(),
  },);
}

/**
 Marker returned when the Worker has no stored object at a requested path.
 */
export const PUBLISHED_FILE_ABSENT: unique symbol = Symbol('requested repository path is absent from the R2 bucket',);

/**
 Read one published file from the Worker.

 @param baseUrl - Worker origin with no trailing slash

 @param path - bucket key

 @returns file bytes, or {@link PUBLISHED_FILE_ABSENT} when the Worker answers 404

 @throws {@link Error} On a status other than 200 or 404

 @example
 ```ts
 const existing = await readPublishedFile({ baseUrl, path: 'music-player.flatpakrepo' });
 ```
 */
export async function readPublishedFile({
  baseUrl,
  path,
}: {
  readonly baseUrl: string;
  readonly path: string;
}): Promise<Buffer | typeof PUBLISHED_FILE_ABSENT> {
  /**
   Answer for the file.
   */
  const response = await fetch(
    repositoryUrl({
      baseUrl,
      path,
    },),
    { method: 'GET', },
  );
  if (response.status === NOT_FOUND_STATUS) return PUBLISHED_FILE_ABSENT;
  if (response.status !== OK_STATUS) {
    throw new Error(`GET ${path} answered ${String(response.status,)} ${response.statusText}. The Worker must serve the bucket anonymously for reads.`,);
  }
  return Buffer.from(await response.arrayBuffer(),);
}

/**
 Upload one file to the Worker.

 @param baseUrl - Worker origin with no trailing slash

 @param path - bucket key

 @param body - file bytes

 @param writeToken - upload secret from the workflow secret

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
  const authorization = Buffer.from(`release:${writeToken}`,)
    .toString('base64',);
  /**
   Answer to the upload.
   */
  const response = await fetch(
    repositoryUrl({
      baseUrl,
      path,
    },),
    {
      method: 'PUT',
      headers: {
        Authorization: `Basic ${authorization}`,
        'Content-Type': 'application/octet-stream',
      },
      body: new Uint8Array(body),
    },
  );
  if (!response.ok) {
    /**
     Response text, bounded so an HTML error page cannot flood the log.
     */
    const responseText = (await response.text()).slice(
      0,
      MAXIMUM_RESPONSE_TEXT_LENGTH,
    );
    throw new Error(`PUT ${path} answered ${String(response.status,)} ${response.statusText}${responseText === '' ? '' : `: ${responseText}`}. Files uploaded before this one are stored, but the old summary still points at the old version. Fix the cause and rerun the release step: it pulls the old summary and uploads the remaining changed files.`,);
  }
}
