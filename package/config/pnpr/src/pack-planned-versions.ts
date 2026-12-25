import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { packPlannedVersions, } from './packing-of-planned-versions.ts';
import {
  readWorkspaceEntries,
  REPOSITORY_ROOT,
} from './registry-read.ts';

//region The pack job

/**
 Builds and packs the folders `PNPR_PACK` names into `PNPR_PACKED_DIRECTORY`, with `results.json` beside them.

 @throws Error naming the folders that could not be built and packed, after the others were.

 @example
 ```ts
 await packForThePublishJob();
 ```
 */
async function packForThePublishJob(): Promise<void> {
  /**
   Where the tarballs and the results go.
   */
  const outputDirectory = process.env
    .PNPR_PACKED_DIRECTORY
    ?? '';
  if (outputDirectory === '')
    throw new Error('PNPR_PACKED_DIRECTORY is not set; .github/workflows/pnpr-publish.yml sets it for this step',);
  await mkdir(
    outputDirectory,
    { recursive: true, },
  );
  /**
   What became of each folder.
   */
  const results = await packPlannedVersions({
    folders: (process.env
      .PNPR_PACK
      ?? '').split(' ',)
      .filter(function isNamed(folder,) {
        return folder !== '';
      },),
    entries: await readWorkspaceEntries({ rootDir: REPOSITORY_ROOT, },),
    outputDirectory,
  },);
  await writeFile(
    join(
      outputDirectory,
      'results.json',
    ),
    `${JSON.stringify(results,)}\n`,
  );
  /**
   The folders that failed.
   */
  const failed = results.filter(function hasReason({ reason, },) {
    return reason !== '';
  },);
  if (failed.length > 0)
    throw new Error(`could not build and pack ${failed.map(function toFolder({ folder, },) {
      return folder;
    },)
      .join(', ',)}; the others are packed`,);
}

await packForThePublishJob();

//endregion The pack job
