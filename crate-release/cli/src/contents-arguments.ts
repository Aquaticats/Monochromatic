/**
 Arguments of the `gh api` calls that read a file of the repository as one commit holds it.

 @module
 */

import { workingDirectoryRepository } from './constants.ts';
import {
  parseManifestPath,
  parseRepository,
  parseRepositoryPath,
  parseSha,
} from './validate.ts';

/**
 Media type that makes the contents endpoint of the GitHub API answer with the file's bytes instead of JSON.
 */
const rawContentsMediaType = 'application/vnd.github.raw+json';

/**
 Arguments of `gh api` that read one file as it was at one commit, answering with the file's text.

 `gh api` has no repository option, so a named repository is written into the endpoint, and an unnamed one leaves the
 `{owner}/{repo}` placeholders for `gh` to fill from its working directory. The path is percent-encoded segment by
 segment and the commit must be hexadecimal, so neither can add a query parameter or leave the endpoint.

 @param manifestPath - repository-relative path of the file, which must be a `Cargo.toml`

 @param sha - commit to read the file at, as a hexadecimal hash

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the path is not a manifest path inside the repository, the commit is not a hexadecimal
 hash, or the repository is not of the form `owner/name`

 @example
 ```ts
 buildManifestContentsArguments({ manifestPath: 'package/a/Cargo.toml', sha: 'abc1234' });
 ```
 */
export function buildManifestContentsArguments({
  manifestPath,
  sha,
  repo,
}: {
  readonly manifestPath: string;
  readonly sha: string;
  readonly repo?: string;
}): readonly string[] {
  parseManifestPath({
    option: 'the manifest path',
    value: manifestPath
  });
  return buildFileContentsArguments({
    path: manifestPath,
    sha,
    ...(repo === undefined ? {} : { repo })
  });
}

/**
 Arguments of `gh api` that read any file of the repository as it was at one commit, answering with the file's text.

 @param path - repository-relative path of the file

 @param sha - commit to read the file at, as a hexadecimal hash

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the path leaves the repository, the commit is not a hexadecimal hash, or the repository
 is not of the form `owner/name`

 @example
 ```ts
 buildFileContentsArguments({ path: 'package/a/a.json', sha: 'abc1234' });
 ```
 */
export function buildFileContentsArguments({
  path,
  sha,
  repo,
}: {
  readonly path: string;
  readonly sha: string;
  readonly repo?: string;
}): readonly string[] {
  parseRepositoryPath({
    option: 'the path',
    value: path
  });
  return [
    'api',
    `repos/${
      repo === undefined
        ? workingDirectoryRepository
        : parseRepository({
          option: 'the repository',
          value: repo
        })
    }/contents/${
      path.split('/')
        .map(function encodeSegment(segment) {
          return encodeURIComponent(segment);
        })
        .join('/')
    }?ref=${
      parseSha({
        option: 'the commit',
        value: sha
      })
    }`,
    `--header=Accept: ${rawContentsMediaType}`,
  ];
}
