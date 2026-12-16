/**
 Head fragment carrying the validated mount prefix to the browser, so the
 client address builder and server page shells read one contract.

 @module
 */
import { hHtml as h, } from '@monochromatic-dev/hyperscript-core/ts';
import { BASE_PATH_META_NAME, } from '../../lib/base-path.ts';

/**
 Renders the meta element that carries the mount prefix to client scripts.
 
 @param basePath - Normalized prefix from the request middleware
 
 @returns HTML meta tag string for the page head
 
 @example
 ```ts
 const meta = basePathMeta('/u/test-user');
 ```
 */
export function basePathMeta(basePath: string,): string {
  return h({
    tag: 'meta',
    attrs: {
      name: BASE_PATH_META_NAME,
      content: basePath,
    },
  },);
}
