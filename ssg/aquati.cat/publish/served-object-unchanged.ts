/**
 Whether a served file needs uploading again: the comparison `publish:aws` makes between the bucket's own manifest
 and the new build's (the owner, 2026-12-06: "Skip unchanged, rewrite on request (Recommended)").

 Split from `aws-publish.ts`, which reads both manifests and sends the uploads, so that file stays under the
 repository's line limit and this rule sits where a reader looks for it.

 @module
 */

import type { SiteBuildFileEntry, } from '../src/build/publish-manifest.ts';

/**
 Reports whether the bucket already holds a served file as the new build has it.

 @internal

 @param previous - the bucket's manifest entry for the key

 @param entry - the new build's entry for the same key

 @returns whether digest, content type and cache class all match
 */
export function sameServedObject(
  {
    previous,
    entry,
  }: {
    readonly previous: SiteBuildFileEntry;
    readonly entry: SiteBuildFileEntry;
  },
): boolean {
  return (previous.sha256 === entry.sha256)
    && (previous.contentType === entry.contentType)
    && (previous.cacheControl === entry.cacheControl);
}
