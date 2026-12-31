/**
 Which changed paths a check ignores: a `package.json` whose only change is its top-level `version`, and a `CHANGELOG.md`.

 A version pull request changes many manifest version lines and changelogs and no code. Those changes start no check
 except one whose own programs read a package version or a changelog. `env-local-json-host` runs search-fetch tests that
 compare a manifest version with a runtime answer, and the repository linter and forbidden-strings scan read Markdown
 and the whole tree, both always run and left untouched.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { versionOnlyPackageManifestPathsOfRange, } from './ci-push-checks-package-manifests-version-only.ts';
import type {
  CommitTextReader,
  CommitTextsReader,
} from './ci-push-checks-package-tests-check.ts';
import type { ChangedPaths, } from './ci-push-checks-types.ts';

//region Constants

/**
 The name of a changelog file, which no non-always-run fixed check reads; the Markdown linter and whole-tree scan do.
 */
const CHANGELOG_FILE_NAME = 'CHANGELOG.md';

/**
 The checks that run tests comparing a package's manifest version with a runtime answer, and the manifests those tests
 read.

 `env-local-json-host` runs the search-fetch package tests that expect the server identity and the command's `--version`
 output to equal the package manifest's `version`:

 - `package/search-fetch/mcp/src/index.unit.test.ts`
 - `package/search-fetch/mcp/src/started-server.unit.test.ts`
 - `package/search-fetch/cli/src/run.unit.test.ts`
 - `package/search-fetch/cli/src/bin.unit.test.ts`

 A version-only change to one of those manifests keeps the check started. Every other check ignores every version-only
 manifest.
 */
export const PACKAGE_VERSION_READING_MANIFESTS_BY_CHECK: ReadonlyMap<string, readonly string[]> = new Map([
  [
    'env-local-json-host',
    [
      'package/search-fetch/cli/package.json',
      'package/search-fetch/mcp/package.json',
    ],
  ],
]);

//endregion Constants

//region Shapes

/**
 The changed paths of one range that a check can ignore, split by what makes them ignorable.
 */
export type IgnoredRangeChanges = {
  /**
   The changed `package.json` paths whose two texts differ only in their top-level `version`.
   */
  readonly versionOnlyManifestPaths: ReadonlySet<string>;
  /**
   The changed `CHANGELOG.md` paths.
   */
  readonly changelogPaths: ReadonlySet<string>;
};

//endregion Shapes

//region Reading one range

/**
 Whether one changed path names a `CHANGELOG.md` file.

 @param path - repository-relative path

 @returns whether the path is a changelog at the repository root or inside a folder

 @example
 ```ts
 isChangelogPath('package/fs-path/core/CHANGELOG.md'); // true
 ```
 */
export function isChangelogPath(path: string,): boolean {
  return (path === CHANGELOG_FILE_NAME) || path.endsWith(`/${CHANGELOG_FILE_NAME}`,);
}

/**
 The ignored changes of one range.

 @param changed - the check's range

 @param headCommit - the commit under test

 @param textAt - reads one file's text at one commit, empty when that commit holds none

 @param textsAt - reads many files of one commit at once, when the check chooser supplies one

 @returns the version-only manifests and changelogs in the range

 @example
 ```ts
 await ignoredRangeChangesOfRange({ changed, headCommit, textAt });
 ```
 */
export async function ignoredRangeChangesOfRange({
  changed,
  headCommit,
  textAt,
  textsAt,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
},): Promise<IgnoredRangeChanges> {
  /**
   The version-only package manifests of the range.
   */
  const versionOnlyManifestPaths = await versionOnlyPackageManifestPathsOfRange({
    changed,
    headCommit,
    textAt,
    ...(textsAt === undefined ? {} : { textsAt, }),
  },);
  /**
   The changed changelogs of the range.
   */
  const changelogPaths = new Set([...changed.paths,].filter(isChangelogPath,),);
  return {
    versionOnlyManifestPaths,
    changelogPaths,
  };
}

/**
 The ignored changed paths of one range for one check.

 @param checkId - the id of the check whose range is read

 @param changes - the ignored changes of the range

 @returns every changed path that check ignores

 @example
 ```ts
 ignoredPathsOfCheck({ checkId: 'build-logger-core', changes });
 ```
 */
export function ignoredPathsOfCheck({
  checkId,
  changes,
}: {
  readonly checkId: string;
  readonly changes: IgnoredRangeChanges;
},): ReadonlySet<string> {
  /**
   The paths the check ignores.
   */
  const ignored = new Set(changes.changelogPaths,);
  /**
   The manifests whose versions this check's own tests compare, when it has such tests.
   */
  const readManifests = PACKAGE_VERSION_READING_MANIFESTS_BY_CHECK.get(checkId,);
  for (const path of changes.versionOnlyManifestPaths) {
    if ((readManifests === undefined) || (!readManifests.includes(path,))) ignored.add(path,);
  }
  return ignored;
}

/**
 The ignored changed paths of one range for a check that reads neither a package version nor a changelog.

 @param changes - the ignored changes of the range

 @returns every version-only manifest and changelog path

 @example
 ```ts
 ignoredPathsOfAnyCheck({ changes });
 ```
 */
export function ignoredPathsOfAnyCheck({
  changes,
}: {
  readonly changes: IgnoredRangeChanges;
},): ReadonlySet<string> {
  return new Set([
    ...changes.changelogPaths,
    ...changes.versionOnlyManifestPaths,
  ],);
}

/**
 The ignored changed paths of one range, read from its two commits.

 @param changed - the check's range

 @param headCommit - the commit under test

 @param textAt - reads one file's text at one commit, empty when that commit holds none

 @param textsAt - reads many files of one commit at once, when the check chooser supplies one

 @returns every version-only manifest and changelog path

 @example
 ```ts
 await ignoredPathsOfRange({ changed, headCommit, textAt });
 ```
 */
export async function ignoredPathsOfRange({
  changed,
  headCommit,
  textAt,
  textsAt,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
},): Promise<ReadonlySet<string>> {
  return ignoredPathsOfAnyCheck({
    changes: await ignoredRangeChangesOfRange({
      changed,
      headCommit,
      textAt,
      ...(textsAt === undefined ? {} : { textsAt, }),
    },),
  },);
}

/**
 One range without its ignored changed paths.

 @param changed - the range

 @param ignoredPaths - the paths to leave out

 @returns the range with the same start and only the paths no check ignores

 @example
 ```ts
 changedPathsWithoutIgnored({ changed, ignoredPaths });
 ```
 */
export function changedPathsWithoutIgnored({
  changed,
  ignoredPaths,
}: {
  readonly changed: ChangedPaths;
  readonly ignoredPaths: ReadonlySet<string>;
},): ChangedPaths {
  return {
    start: changed.start,
    paths: new Set([...changed.paths,].filter(function isRead(path: string,): boolean {
      return !ignoredPaths.has(path,);
    },),),
  };
}

//endregion Reading one range
