/**
 Resolves the file a page's relative references resolve against: the page itself, a local `<base href>`, or the
 sentinel marking another origin.

 @module
 */

import {
  dirname,
  join,
  resolve as pathResolve,
} from 'node:path';

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import { startsWithUriScheme, } from './url-detect.ts';

/**
 Marker filename appended to a document base directory so the shared reference resolver, which resolves against a
 file's directory, receives the base directory as the reference's containing directory.
 */
const BASE_MARKER_FILENAME = '__page_weight_document_base__';

/**
 Sentinel returned by {@link documentBaseFile} when the document's `<base href>` names another origin, so every
 relative reference leaves this site.
 */
export const EXTERNAL_DOCUMENT_BASE: unique symbol = Symbol('page-weight document base is external',);

/**
 Resolves the file whose directory the page's relative references resolve against: the document's first
 `<base href>` when it names a local path, the page itself when there is none, or {@link EXTERNAL_DOCUMENT_BASE}
 when the base points at another origin.

 @param root - absolute dist root

 @param htmlPath - absolute path of the HTML page

 @param baseHref - the document's first `<base href>`, when present

 @returns resolution base file, or {@link EXTERNAL_DOCUMENT_BASE}

 @example
 ```ts
 documentBaseFile({ root: '/srv/dist', htmlPath: '/srv/dist/index.html', baseHref: '/assets/' });
 ```
 */
export function documentBaseFile(
  {
    root,
    htmlPath,
    baseHref,
  }: {
    readonly root: string;
    readonly htmlPath: string;
    readonly baseHref?: string;
  },
): string | typeof EXTERNAL_DOCUMENT_BASE {
  if (baseHref === undefined)
    return htmlPath;
  /**
   Base href with any fragment removed; a fragment does not select a path.
   */
  const withoutFragment = nonNullishOrThrow(baseHref.split('#',)[0],);
  /**
   Base href path with its query string removed.
   */
  const withoutQuery = nonNullishOrThrow(withoutFragment.split('?',)[0],);
  /**
   Base href path trimmed of surrounding whitespace.
   */
  const basePath = withoutQuery.trim();
  if (basePath === '')
    return htmlPath;
  if (basePath.startsWith('//',) || startsWithUriScheme(basePath,))
    return EXTERNAL_DOCUMENT_BASE;
  /**
   Absolute path the base URL names on disk.
   */
  const absoluteBase = basePath.startsWith('/')
    ? pathResolve(
      root,
      `.${basePath}`,
    )
    : pathResolve(
      dirname(htmlPath,),
      basePath,
    );
  if (basePath.endsWith('/',))
    return join(
      absoluteBase,
      BASE_MARKER_FILENAME,
    );
  return absoluteBase;
}
