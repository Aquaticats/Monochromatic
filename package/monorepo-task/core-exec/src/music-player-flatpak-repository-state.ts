/**
 Reading the published ref commit from a local OSTree repository and cleaning
 a base URL's trailing slashes.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

/**
 Application id the single file and ref use.
 */
const APP_ID = 'dev.monochromatic.musicplayer';

/**
 Architecture of the published Flatpak.
 */
const ARCHITECTURE = 'x86_64';

/**
 Branch the Flatpak is published on.
 */
const BRANCH = 'stable';

/**
 Marker returned when the local repository has no published ref yet.
 */
export const NO_PUBLISHED_COMMIT: unique symbol = Symbol('local repository holds no published ref commit yet',);

/**
 Remove trailing slashes from a base URL.

 @param url - base URL as given

 @returns URL with no trailing slash

 @example
 ```ts
 stripTrailingSlashes('https://example.workers.dev/'); // 'https://example.workers.dev'
 ```
 */
export function stripTrailingSlashes(url: string,): string {
  /**
   URL with trailing slashes removed so far.
   */
  let trimmed = url;
  while (trimmed.endsWith('/',)) trimmed = trimmed.slice(
    0,
    -1,
  );
  return trimmed;
}

/**
 Read the commit id of the app's published ref in a local repository.

 @param repositoryDirectory - local repository directory

 @returns commit id, or {@link NO_PUBLISHED_COMMIT} when the ref does not exist yet

 @throws {@link Error} When the ref file exists and is blank

 @example
 ```ts
 const commit = await readPublishedCommit('/work/repo');
 ```
 */
export async function readPublishedCommit(
  repositoryDirectory: string,
): Promise<string | typeof NO_PUBLISHED_COMMIT> {
  /**
   Path of the ref file OSTree writes for the app branch.
   */
  const refPath = join(
    repositoryDirectory,
    'refs/heads/app',
    APP_ID,
    ARCHITECTURE,
    BRANCH,
  );
  /**
   Ref file text, absent before the first import.
   */
  let commit = '';
  try {
    commit = (await readFile(
      refPath,
      'utf8',
    )).trim();
  }
  catch (error) {
    if (
      ((typeof error) === 'object')
        && (error !== null)
        && ('code' in error)
        && (error.code === 'ENOENT')
    ) {
      return NO_PUBLISHED_COMMIT;
    }
    throw new Error(
      `The ref file ${refPath} could not be read (${String(error,)}). Rebuild the single file and rerun the release step.`,
      { cause: error, },
    );
  }
  if (commit === '') {
    throw new Error(`${refPath} is empty, so the commit id cannot be read. Rebuild the single file and rerun the release step.`,);
  }
  return commit;
}
