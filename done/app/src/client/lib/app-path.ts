/**
 The browser's single address builder: reads the mount prefix the server
 embedded in the page's meta element and joins it with a logical app path.
 All links, client navigations and API requests use {@link appPath}, so none
 writes a root-anchored address by hand.

 @module
 */
import {
  BASE_PATH_META_NAME,
  joinBasePath,
} from '../../lib/base-path.ts';

/**
 Reads the normalized mount prefix from the rendered page meta element, or the
 empty prefix when the page has none (for example a unit test without the
 rendered page).
 
 @returns Normalized prefix string, or `''` at the root
 
 @example
 ```ts
 const basePath = readBasePath();
 ```
 */
function readBasePath(): string {
  if ((typeof document) === 'undefined')
    return '';
  /**
   Meta element the server page shell renders into `<head>`; optional access
   also tolerates a minimal document stand-in that answers `undefined`.
   */
  const meta = document.querySelector<HTMLMetaElement>(
    `meta[name="${BASE_PATH_META_NAME}"]`,
  );
  return meta?.getAttribute('content',)
    ?? '';
}

/**
 Builds one browser-visible address under the configured mount prefix.
 
 @param path - Logical app path relative to the app root (no leading slash needed)
 
 @returns Address anchored under the mount prefix
 
 @example
 ```ts
 globalThis.location.href = appPath(`tasks/${taskId}`);
 ```
 */
export function appPath(path: string,): string {
  return joinBasePath({
    basePath: readBasePath(),
    path,
  },);
}
