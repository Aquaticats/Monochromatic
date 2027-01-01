/**
 The upload and delete command lists one mirror publish sends.
 
 @module
 */

import { resolve, } from 'node:path';

import type {
  SiteBuildFileEntry,
  SiteBuildManifest,
} from '../src/build/publish-manifest.ts';

import {
  deleteArguments,
  prunableKeys,
  uploadArguments,
} from './aws-arguments.ts';
import type { AwsCommand, } from './aws-publish-types.ts';
import { sameServedObject, } from './served-object-unchanged.ts';

/**
 Every served file's upload with its own class and type, in the manifest's own
 key order so two publishes of one tree send the same commands.
 
 @internal
 
 @param bucket - bucket receiving the uploads
 
 @param distDir - the built tree holding each served file
 
 @param manifest - the tree's manifest naming every served file
 
 @param previousFiles - what the bucket's own manifest records per key
 
 @returns upload commands for the files that changed or are not recorded yet
 */
export function uploadCommandsFor({
  bucket,
  distDir,
  manifest,
  previousFiles,
}: {
  readonly bucket: string;
  readonly distDir: string;
  readonly manifest: SiteBuildManifest;
  readonly previousFiles: ReadonlyMap<string, SiteBuildFileEntry>;
},): AwsCommand[] {
  /**
   Uploads to send, in manifest key order.
   */
  const uploads: AwsCommand[] = [];
  for (const [key, entry,] of Object.entries(manifest.files,)) {
    /**
     The bucket's entry for this key, when its manifest has one.
     */
    const previous = previousFiles.get(key,);
    if ((previous !== undefined) && sameServedObject({
      previous,
      entry,
    },))
      continue;
    uploads.push(uploadArguments({
      bucket,
      key,
      sourcePath: resolve(
        distDir,
        key,
      ),
      contentType: entry.contentType,
      cacheControl: entry.cacheControl,
    },),);
  }
  return uploads;
}

/**
 Delete commands for every key under the bucket's root the new manifest does not name.
 
 @internal
 
 @param bucket - bucket whose unlisted keys are pruned
 
 @param existingKeys - keys the bucket held before this publish
 
 @param manifest - the new build's manifest
 
 @returns delete commands for the prunable keys
 */
export function deleteCommandsFor({
  bucket,
  existingKeys,
  manifest,
}: {
  readonly bucket: string;
  readonly existingKeys: readonly string[];
  readonly manifest: SiteBuildManifest;
},): AwsCommand[] {
  return prunableKeys({
    existingKeys,
    manifest,
  },)
    .map(function deleteOf(key: string,) {
      return deleteArguments({
        bucket,
        key,
      },);
    },);
}
