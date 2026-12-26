/**
 Answering a page's requests under named URL prefixes from local folders, so a page that reads a fixed remote address
 can be timed with a fixture on disk and nothing on the network.

 @module
 */

import type { Route, } from '@playwright/test';
import { readFile, } from 'node:fs/promises';
import {
  resolve,
  sep,
} from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

//region Constants

/**
 Status of a file served from a folder.
 */
const HTTP_OK = 200;

/**
 Status of a request whose file is missing from its served folder.
 */
const HTTP_NOT_FOUND = 404;

/**
 Status of a request whose path would leave its served folder.
 */
const HTTP_FORBIDDEN = 403;

/**
 Media type of a served-folder refusal body.
 */
const PLAIN_TEXT = 'text/plain; charset=utf-8';

/**
 Logger for a request a served folder cannot answer.
 */
const loggerForServedFolders = tagged({ tag: 'serve-page-requests-from-folders', },);

/**
 Sentinel returned when no served folder prefix matches a requested URL.
 */
export const NO_SERVED_FOLDER: unique symbol = Symbol('requested URL matches no served folder prefix',);

/**
 Sentinel returned when a served request's path would leave its folder.
 */
const REQUEST_LEAVES_FOLDER: unique symbol = Symbol('requested URL path leaves its served folder',);

//endregion Constants

//region Shapes

/**
 A URL prefix whose requests one folder answers from its own files.
 */
export type RequestPrefixServedFromFolder = {
  /**
   Prefix of every request URL the folder answers; the remaining URL path is the path inside the folder.
   */
  readonly urlPrefix: string;

  /**
   Folder on disk whose files answer those requests.
   */
  readonly folder: string;

  /**
   Media type every answered file is given.
   */
  readonly contentType: string;
};

//endregion Shapes

//region Matching

/**
 Finds the folder whose URL prefix answers one requested URL.

 @param url - requested URL

 @param servedFolders - folders answering request prefixes

 @returns the matching folder entry, or {@link NO_SERVED_FOLDER} when no prefix matches

 @example
 ```ts
 servedFromFolderFor({ url: 'https://example.test/readme/a.cast', servedFolders: [] }); // NO_SERVED_FOLDER
 ```
 */
export function servedFromFolderFor({
  url,
  servedFolders,
}: {
  readonly url: string;
  readonly servedFolders: readonly RequestPrefixServedFromFolder[];
},): RequestPrefixServedFromFolder | typeof NO_SERVED_FOLDER {
  return servedFolders.find(function prefixMatches(servedFolder,): boolean {
    return url.startsWith(servedFolder.urlPrefix,);
  },)
    ?? NO_SERVED_FOLDER;
}

/**
 Path inside a served folder for one URL, or {@link REQUEST_LEAVES_FOLDER} when the URL would leave that folder.

 @param url - requested URL

 @param servedFolder - folder entry whose prefix matches the URL

 @returns absolute path of the file to read, or {@link REQUEST_LEAVES_FOLDER} when the path escapes the folder
 */
function servedFilePathOf({
  url,
  servedFolder,
}: {
  readonly url: string;
  readonly servedFolder: RequestPrefixServedFromFolder;
},): string | typeof REQUEST_LEAVES_FOLDER {
  /**
   URL path after the matched prefix, before any query or fragment.
   */
  /**
   Length of the matched prefix removed from the requested URL.
   */
  const prefixLength = servedFolder
    .urlPrefix
    .length;
  /**
   URL path after the matched prefix, before any query or fragment.
   */
  const relativeUrl = url
    .slice(
    prefixLength,
    )
    .split(
    '?',
    1,
    )[0]
    ?.split(
    '#',
    1,
    )[0]
    ?? '';
  /**
   Decoded relative path inside the folder.
   */
  const relativePath = decodeURIComponent(relativeUrl,);
  /**
   Candidate file path inside the folder.
   */
  const filePath = resolve(
    servedFolder.folder,
    relativePath,
  );
  if ((filePath !== servedFolder.folder)
    && (!filePath.startsWith(`${servedFolder.folder}${sep}`,))) {
    return REQUEST_LEAVES_FOLDER;
  }
  return filePath;
}

//endregion Matching

//region Answering

/**
 Answers one request from its served folder, with the entry's media type, or answers an error status when the file
 cannot be served.

 @param route - Playwright route holding the request

 @param url - requested URL

 @param servedFolder - folder entry whose prefix matches the URL

 @example
 ```ts
 await answerServedRequest({ route, url, servedFolder, });
 ```
 */
export async function answerServedRequest({
  route,
  url,
  servedFolder,
}: {
  readonly route: Route;
  readonly url: string;
  readonly servedFolder: RequestPrefixServedFromFolder;
},): Promise<void> {
  /**
   File path the request names inside its served folder, when it stays inside.
   */
  const filePath = servedFilePathOf({
    url,
    servedFolder,
  },);
  if (filePath === REQUEST_LEAVES_FOLDER) {
    loggerForServedFolders.error(`request ${url} leaves served folder ${servedFolder.folder}`,);
    await route.fulfill({
      status: HTTP_FORBIDDEN,
      contentType: PLAIN_TEXT,
      body: `The request path leaves the served folder ${servedFolder.folder}.`,
    },);
    return;
  }
  try {
    /**
     Bytes of the file the served folder holds.
     */
    const body = await readFile(filePath,);
    await route.fulfill({
      status: HTTP_OK,
      contentType: servedFolder.contentType,
      body,
    },);
  }
  catch (error) {
    loggerForServedFolders.error(`served file ${filePath} for ${url} could not be read: ${String(error,)}`,);
    await route.fulfill({
      status: HTTP_NOT_FOUND,
      contentType: PLAIN_TEXT,
      body: `The served folder has no readable file at ${filePath}.`,
    },);
  }
}

//endregion Answering
