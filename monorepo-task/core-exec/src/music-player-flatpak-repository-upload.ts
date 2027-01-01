/**
 Uploading one file to the published Flatpak repository and reporting its size.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { say, } from './github-actions-step-support.ts';
import { uploadRepositoryFile, } from './music-player-flatpak-repository-http.ts';

/**
 Upload one file to the Worker and say how many bytes it held.

 @param baseUrl - Worker origin with no trailing slash

 @param path - bucket key

 @param body - file bytes

 @param writeToken - upload secret from the workflow secret

 @returns bytes uploaded

 @throws {@link Error} When the Worker refuses or fails the upload

 @example
 ```ts
 await uploadOne({ baseUrl, path: 'music-player.flatpakref', body, writeToken });
 ```
 */
export async function uploadOne({
  baseUrl,
  path,
  body,
  writeToken,
}: {
  readonly baseUrl: string;
  readonly path: string;
  readonly body: Buffer;
  readonly writeToken: string;
}): Promise<number> {
  await uploadRepositoryFile({
    baseUrl,
    path,
    body,
    writeToken,
  },);
  say(`uploaded ${path} ${String(body.byteLength,)} bytes`,);
  return body.byteLength;
}

/**
 Read one local repository file, upload it to the Worker, and say how many
 bytes it held.

 @param baseUrl - Worker origin with no trailing slash

 @param path - bucket key

 @param absolutePath - local path of the file to read

 @param writeToken - upload secret from the workflow secret

 @returns bytes uploaded

 @throws {@link Error} When the file cannot be read or the Worker refuses the upload

 @example
 ```ts
 await uploadLocalFile({ baseUrl, path, absolutePath, writeToken });
 ```
 */
export async function uploadLocalFile({
  baseUrl,
  path,
  absolutePath,
  writeToken,
}: {
  readonly baseUrl: string;
  readonly path: string;
  readonly absolutePath: string;
  readonly writeToken: string;
}): Promise<number> {
  /**
   Bytes of the local file.
   */
  const body = await readFile(absolutePath,);
  return await uploadOne({
    baseUrl,
    path,
    body,
    writeToken,
  },);
}
