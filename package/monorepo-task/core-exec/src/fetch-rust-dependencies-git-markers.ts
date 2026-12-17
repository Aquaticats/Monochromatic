
import spawn from 'nano-spawn';
import { join, } from 'node:path';

import {
  type CargoHome,
  type GitDatabase,
  type HoldsRevision,
  isGitRevision,
  isHexText,
  entriesOf,
  NO_REASON,
  NO_SOURCE,
  NO_STAT,
  statOf,
  textOf,
} from './fetch-rust-dependencies-markers.ts';

//region Constants

/**
 What `GIT_SUFFIX_LENGTH` holds at this step.
 */
const GIT_SUFFIX_LENGTH = 4;
/**
 What `OF_SEPARATOR_LENGTH` holds at this step.
 */
const OF_SEPARATOR_LENGTH = ' of '.length;
/**
 What `NOT_A_GIT_SOURCE` holds at this step.
 */
export const NOT_A_GIT_SOURCE: unique symbol = Symbol('NOT_A_GIT_SOURCE: the git source was not understood',);

//endregion Constants

//region Types

/**
 What `value` holds at this step.
 */
export type GitSource = {
  readonly repository: string;
  readonly revision: string;
  readonly url: string;
};

//endregion Types

//region Git markers

/**
 What `value` holds at this step.

 @param url - The url input.

 @returns The result of this step.
 */
function normalizedGitUrl(url: string,): string {
  /**
   What `withoutPrefix` holds at this step.
   */
  const withoutPrefix = url.slice('git+'.length,);
  /**
   What `queryAt` holds at this step.
   */
  const queryAt = withoutPrefix.indexOf('?',);
  /**
   What `beforeQuery` holds at this step.
   */
  const beforeQuery = queryAt === (-1) ? withoutPrefix : withoutPrefix.slice(
    0,
    queryAt,
  );
  /**
   What `revisionAt` holds at this step.
   */
  const revisionAt = beforeQuery.indexOf('#',);
  /**
   What `beforeRevision` holds at this step.
   */
  const beforeRevision = revisionAt === (-1) ? beforeQuery : beforeQuery.slice(
    0,
    revisionAt,
  );
  /**
   What `cleaned` holds at this step.
   */
  const cleaned = (function withoutTrailingSlashes(): string {
    /**
     What `end` holds at this step.
     */
    let end = beforeRevision.length;
    while ((end > 0) && (beforeRevision[end - 1] === '/'))
      end -= 1;
    return beforeRevision.slice(
      0,
      end,
    );
  })();
  return cleaned.endsWith('.git') ? cleaned.slice(
    0,
    -GIT_SUFFIX_LENGTH,
  ) : cleaned;
}

/**
 What `value` holds at this step.

 @param databaseFolder - The databaseFolder input.

 @returns The result of this step.
 */
async function fetchedUrlsOf(databaseFolder: string,): Promise<ReadonlySet<string> | typeof NO_SOURCE> {
  /**
   What `fetchHead` holds at this step.
   */
  const fetchHead = await textOf(join(
    databaseFolder,
    'FETCH_HEAD',
  ),);
  if ((typeof fetchHead) !== 'string')
    return NO_SOURCE;
  /**
   What `urls` holds at this step.
   */
  const urls = new Set<string>();
  for (const line of fetchHead.split('\n',)) {
    /**
     What `anonymous` holds at this step.
     */
    const [sha, ...rest] = line.split('\t',);
    if ((rest.length === 0) || (!isGitRevision((sha ?? '').trim(),)))
      continue;
    /**
     What `fetched` holds at this step.
     */
    const fetched = rest.join('\t',)
      .trim();
    /**
     What `lastRefOf` holds at this step.
     */
    const lastRefOf = fetched.lastIndexOf(' of ',);
    /**
     What `normalized` holds at this step.
     */
    const normalized = normalizedGitUrl(lastRefOf === (-1) ? fetched : fetched.slice(lastRefOf + OF_SEPARATOR_LENGTH,),);
    if (normalized !== '')
      urls.add(normalized,);
  }
  return urls;
}

/**
 What `value` holds at this step.

 @param folder - The folder input.

 @returns The result of this step.
 */
function databaseNameOf(folder: string,): {
  readonly repository: string;
  readonly hash: string
} | typeof NO_SOURCE {
  /**
   What `dash` holds at this step.
   */
  const dash = folder.lastIndexOf('-',);
  if ((dash <= 0) || (dash === (folder.length
    - 1)))
    return NO_SOURCE;
  /**
   What `repository` holds at this step.
   */
  const repository = folder.slice(
    0,
    dash,
  )
    .toLowerCase();
  /**
   What `hash` holds at this step.
   */
  const hash = folder.slice(dash + 1,);
  if (!isHexText(hash,))
    return NO_SOURCE;
  return {
    repository,
    hash,
  };
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = readGitDatabases;
 ```

 @param cargoHome - The cargoHome input.

 @returns The result of this step.
 */
export async function readGitDatabases(cargoHome: string,): Promise<Map<string, GitDatabase[]>> {
  /**
   What `gitDatabases` holds at this step.
   */
  const gitDatabases = new Map<string, GitDatabase[]>();
  /**
   What `databaseEntries` holds at this step.
   */
  const databaseEntries = await entriesOf(join(
    cargoHome,
    'git',
    'db',
  ),);
  /**
   What `readEntries` holds at this step.
   */
  const readEntries = await Promise.all(databaseEntries.map(async function readDatabase(databaseEntry,) {
    /**
     What `named` holds at this step.
     */
    const named = databaseNameOf(databaseEntry.name,);
    if (named === NO_SOURCE)
      return NO_SOURCE;
    /**
     What `databaseFolder` holds at this step.
     */
    const databaseFolder = join(
      cargoHome,
      'git',
      'db',
      databaseEntry.name,
    );
    /**
     What `folderStat` holds at this step.
     */
    const folderStat = await statOf(databaseFolder,);
    if ((folderStat === NO_STAT) || (!folderStat.isDirectory()))
      return NO_SOURCE;
    /**
     What `upstreamUrls` holds at this step.
     */
    const upstreamUrls = await fetchedUrlsOf(databaseFolder,);
    return {
      repository: named.repository,
      folder: databaseEntry.name,
      ...((typeof upstreamUrls) === 'symbol' ? {} : { upstreamUrls, }),
    };
  },),);
  for (const entry of readEntries) {
    if ((typeof entry) === 'symbol')
      continue;
    /**
     What `databases` holds at this step.
     */
    const databases = gitDatabases.get(entry.repository,) ?? [];
    databases.push({
      folder: entry.folder,
      ...(entry.upstreamUrls === undefined ? {} : { upstreamUrls: entry.upstreamUrls, }),
    },);
    gitDatabases.set(
      entry.repository,
      databases,
    );
  }
  return gitDatabases;
}

/**
 What `value` holds at this step.

 @example
 ```ts
 const example = gitSourceOf;
 ```

 @param source - The source input.

 @returns The result of this step.
 */
export function gitSourceOf(source: string,): GitSource | typeof NOT_A_GIT_SOURCE {
  /**
   What `withoutPrefix` holds at this step.
   */
  const withoutPrefix = source.slice('git+'.length,);
  /**
   What `revisionAt` holds at this step.
   */
  const revisionAt = withoutPrefix.indexOf('#',);
  if (revisionAt === (-1))
    return NOT_A_GIT_SOURCE;
  /**
   What `address` holds at this step.
   */
  const address = withoutPrefix.slice(
    0,
    revisionAt,
  );
  /**
   What `revision` holds at this step.
   */
  const revision = withoutPrefix.slice(revisionAt + 1,);
  if (revision.includes('#',) || (!isGitRevision(revision,)))
    return NOT_A_GIT_SOURCE;
  /**
   What `url` holds at this step.
   */
  const url = normalizedGitUrl(address,);
  /**
   What `slash` holds at this step.
   */
  const slash = Math.max(
    url.lastIndexOf('/',),
    url.lastIndexOf(':',),
  );
  /**
   What `repository` holds at this step.
   */
  const repository = url.slice(slash + 1,)
    .toLowerCase();
  if (repository === '')
    return NOT_A_GIT_SOURCE;
  return {
    repository,
    revision,
    url,
  };
}

//endregion Git markers
