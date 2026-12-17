/**
 Reads Cargo's git cache: the database of a git source, a finished checkout of its revision, and whether git can still
 find that revision in the database.

 Cargo names a git database after the repository plus a hash of the URL, so this reader tells two URLs sharing a
 repository name apart by the URL the database records in its own `FETCH_HEAD`. A database that records no URL, a
 checkout without its `.cargo-ok`, or a revision git cannot find in the database is a fetch: the offline reader needs
 the database, a ready checkout and the locked revision all present.
 */

import { join, } from 'node:path';

import {
  type GitDatabase,
  entriesOf,
  isGitRevision,
  isHexText,
  NO_SOURCE,
  NO_STAT,
  statOf,
  textOf,
} from './fetch-rust-dependencies-lock-file.ts';

/**
 Length of the `.git` suffix stripped when comparing repository URLs.
 */
const GIT_SUFFIX_LENGTH = 4;
/**
 Length of the `' of '` separator git writes before a fetched URL in `FETCH_HEAD`.
 */
const OF_SEPARATOR_LENGTH = ' of '.length;

/**
 The git source was not understood; never a parsed source.
 */
const NOT_A_GIT_SOURCE: unique symbol = Symbol('NOT_A_GIT_SOURCE: the git source was not understood',);

/**
 Repository name, normalized URL and locked revision of one git source.
 */
type GitSource = {
  readonly repository: string;
  readonly revision: string;
  readonly url: string;
};

/**
 Normalizes a git URL as lock files and git's `FETCH_HEAD` write it: without `git+`, query, fragment, trailing
 slashes or `.git`.

 @param url - URL text to normalize

 @returns the comparable URL text

 */
function normalizedGitUrl(url: string,): string {
  /**
   URL after the `git+` prefix's fixed width is removed.
   */
  const withoutPrefix = url.slice('git+'.length,);
  /**
   Position of a query string, which may carry the requested revision.
   */
  const queryAt = withoutPrefix.indexOf('?',);
  /**
   URL before any query string.
   */
  const beforeQuery = queryAt === (-1) ? withoutPrefix : withoutPrefix.slice(
    0,
    queryAt,
  );
  /**
   Position where the resolved revision follows `#`.
   */
  const revisionAt = beforeQuery.indexOf('#',);
  /**
   URL before its revision fragment.
   */
  const beforeRevision = revisionAt === (-1) ? beforeQuery : beforeQuery.slice(
    0,
    revisionAt,
  );
  /**
   URL without trailing slashes, the form both records compare equal under.
   */
  const cleaned = (function withoutTrailingSlashes(): string {
    /**
     Exclusive end of the remaining URL, moved left over trailing slashes.
     */
    let end = beforeRevision.length;
    while ((end > 0) && (beforeRevision[end - 1] === '/')) end -= 1;
    return beforeRevision.slice(
      0,
      end,
    );
  })();
  return cleaned.endsWith('.git',) ? cleaned.slice(
    0,
    -GIT_SUFFIX_LENGTH,
  ) : cleaned;
}

/**
 Reads the upstream URLs a git database records having fetched from.

 @param databaseFolder - absolute Cargo git database folder

 @returns normalized URLs, or the no-source marker when `FETCH_HEAD` cannot be read

 */
async function fetchedUrlsOf(databaseFolder: string,): Promise<ReadonlySet<string> | typeof NO_SOURCE> {
  /**
   `FETCH_HEAD` text, whose lines end in the fetched URL.
   */
  const fetchHead = await textOf(join(
    databaseFolder,
    'FETCH_HEAD',
  ),);
  if ((typeof fetchHead) !== 'string') return NO_SOURCE;
  /**
   Normalized URLs seen in the file.
   */
  const urls = new Set<string>();
  for (const line of fetchHead.split('\n',)) {
    /**
     Revision hash and the rest of the line, which names a URL or a ref of one.
     */
    const [sha, ...rest] = line.split('\t',);
    if ((rest.length === 0) || (!isGitRevision((sha ?? '').trim(),))) continue;
    /**
     Fetched target text, trimmed.
     */
    const fetched = rest.join('\t',)
      .trim();
    /**
     Last `' of '` separator, present when the line names a ref before its URL.
     */
    const lastRefOf = fetched.lastIndexOf(' of ',);
    /**
     URL form compared with the lock file's source.
     */
    const normalized = normalizedGitUrl(lastRefOf === (-1) ? fetched : fetched.slice(lastRefOf + OF_SEPARATOR_LENGTH,),);
    if (normalized !== '') urls.add(normalized,);
  }
  return urls;
}

/**
 Splits a Cargo git database folder name into repository name and URL hash.

 @param folder - database folder name

 @returns the lowercased repository and hex hash, or the no-source marker

 */
function databaseNameOf(folder: string,): {
  readonly repository: string;
  readonly hash: string;
} | typeof NO_SOURCE {
  /**
   Last dash separating repository from the hash Cargo appends.
   */
  const dash = folder.lastIndexOf('-',);
  if ((dash <= 0) || (dash === (folder.length - 1))) return NO_SOURCE;
  /**
   Repository name before the dash, lowercased for lookup.
   */
  const repository = folder.slice(
    0,
    dash,
  )
    .toLowerCase();
  /**
   Hex hash after the dash.
   */
  const hash = folder.slice(dash + 1,);
  if (!isHexText(hash,)) return NO_SOURCE;
  return {
    repository,
    hash,
  };
}

/**
 Reads every Cargo git database under the home, grouped by repository name with its recorded upstream URLs.

 @param cargoHome - absolute Cargo home

 @returns databases by lowercased repository name

 @internal
 */
export async function readGitDatabases(cargoHome: string,): Promise<Map<string, GitDatabase[]>> {
  /**
   Databases grouped by repository name.
   */
  const gitDatabases = new Map<string, GitDatabase[]>();
  /**
   Database directories under `git/db`.
   */
  const databaseEntries = await entriesOf(join(
    cargoHome,
    'git',
    'db',
  ),);
  /**
   Parsed entries, with unreadable or unnamed directories omitted.
   */
  const readEntries = await Promise.all(databaseEntries.map(async function readDatabase(databaseEntry,) {
    /**
     Repository and hash named by this folder.
     */
    const named = databaseNameOf(databaseEntry.name,);
    if (named === NO_SOURCE) return NO_SOURCE;
    /**
     Absolute folder of this database.
     */
    const databaseFolder = join(
      cargoHome,
      'git',
      'db',
      databaseEntry.name,
    );
    /**
     Database folder metadata, used to skip a non-directory.
     */
    const folderStat = await statOf(databaseFolder,);
    if ((folderStat === NO_STAT) || (!folderStat.isDirectory())) return NO_SOURCE;
    /**
     URLs recorded in the database's `FETCH_HEAD`, absent when unreadable.
     */
    const upstreamUrls = await fetchedUrlsOf(databaseFolder,);
    return {
      repository: named.repository,
      folder: databaseEntry.name,
      ...((typeof upstreamUrls) === 'symbol' ? {} : { upstreamUrls, }),
    };
  },),);
  for (const entry of readEntries) {
    if ((typeof entry) === 'symbol') continue;
    /**
     List being built for this repository name.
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
 Parses a lock file's git source into repository name, normalized URL and locked revision.

 @param source - lock-file source text

 @returns the parsed source, or the not-a-git-source marker

 @internal
 */
export function gitSourceOf(source: string,): GitSource | typeof NOT_A_GIT_SOURCE {
  /**
   Source with its fixed `git+` prefix width removed.
   */
  const withoutPrefix = source.slice('git+'.length,);
  /**
   Position where the locked revision follows `#`.
   */
  const revisionAt = withoutPrefix.indexOf('#',);
  if (revisionAt === (-1)) return NOT_A_GIT_SOURCE;
  /**
   URL text before `#`.
   */
  const address = withoutPrefix.slice(
    0,
    revisionAt,
  );
  /**
   Locked revision after `#`.
   */
  const revision = withoutPrefix.slice(revisionAt + 1,);
  if (revision.includes('#',) || (!isGitRevision(revision,))) return NOT_A_GIT_SOURCE;
  /**
   Normalized URL, the form database `FETCH_HEAD` entries are compared under.
   */
  const url = normalizedGitUrl(address,);
  /**
   Last path or host separator, after which the repository name sits.
   */
  const slash = Math.max(
    url.lastIndexOf('/',),
    url.lastIndexOf(':',),
  );
  /**
   Repository name used to look up databases.
   */
  const repository = url.slice(slash + 1,)
    .toLowerCase();
  if (repository === '') return NOT_A_GIT_SOURCE;
  return {
    repository,
    revision,
    url,
  };
}
