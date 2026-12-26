/**
 Which changed `package.json` files differ only in the value of their top-level `version`, read at both ends of a range.

 A published package gets a new version line on almost every push here. Neither the package tests check nor the Oxlint
 check reads a package version for its decision, so a manifest whose only change is that line is no change for them. A
 new or removed file, a text that is not JSON, and any other differing field stay changes, exactly as before.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import type { CommitTextReader, } from './ci-push-checks-package-tests-check.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
  type ChangedPaths,
} from './ci-push-checks-types.ts';

//region Reading one manifest comparison

/**
 The name of a package manifest, which is read by its content at both ends of a range.

 The root `package.json` and every folder's `package.json` share this filename.
 */
const PACKAGE_MANIFEST_FILE_NAME = 'package.json';

/**
 How many changed manifests are read at once, so a range that changed many does not start every reader together.
 */
const MANIFESTS_PER_WAVE = 16;

/**
 Reads many files of one commit in one answer, as `fileTextsOf` does.
 */
export type CommitTextsReader = (request: {
  readonly commit: string;
  readonly paths: readonly string[];
},) => Promise<ReadonlyMap<string, string>>;

/**
 Whether one changed path names a `package.json` file.

 @param path - repository-relative path

 @returns whether the path is a manifest this content read compares

 @example
 ```ts
 isPackageManifestPath('package/logger/core/package.json'); // true
 ```
 */
function isPackageManifestPath(path: string,): boolean {
  return (path === PACKAGE_MANIFEST_FILE_NAME) || path.endsWith(`/${PACKAGE_MANIFEST_FILE_NAME}`,);
}

/**
 One manifest text reduced to its JSON value without the top-level `version` field.

 @param text - the manifest's text

 @returns the canonical text without `version`, or nothing when the text is not JSON

 @example
 ```ts
 withoutVersionOf('{"name":"a","version":"1"}'); // present('{"name":"a"}')
 ```
 */
function withoutVersionOf(text: string,): Absence<string> {
  if (text === '') return NOTHING_FOUND;
  try {
    /**
     The parsed manifest.
     */
    const parsed: unknown = JSON.parse(text,);
    if ((typeof parsed) !== 'object') return present(JSON.stringify(parsed,),);
    if (parsed === null) return present(JSON.stringify(parsed,),);
    if (Array.isArray(parsed,)) return present(JSON.stringify(parsed,),);
    /**
     The manifest entries other than the top-level version field.
     */
    const entries = Object.entries(parsed,)
      .filter(function isNotVersion([key,],): boolean {
        return key !== 'version';
      },);
    /**
     The value compared with the other end's, with the top-level version field removed.
     */
    const comparable = Object.fromEntries(entries,);
    return present(JSON.stringify(comparable,),);
  }
  catch (error) {
    // A manifest that cannot be parsed counts as a change, which keeps it selected.
    void String(error,);
    return NOTHING_FOUND;
  }
}

/**
 Whether two manifest texts are equal except for the top-level `version` field.

 A new or removed file is one empty text, and an empty text has no JSON value to compare, so both count as changed.

 @param before - the manifest's text at the range's start

 @param after - the manifest's text at the commit under test

 @returns whether the manifest changed only in its version

 @example
 ```ts
 manifestsDifferOnlyInVersion({ before: '{"name":"a","version":"1"}', after: '{"name":"a","version":"2"}' }); // true
 ```
 */
export function manifestsDifferOnlyInVersion({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): boolean {
  /**
   The earlier manifest without its version.
   */
  const earlier = withoutVersionOf(before,);
  /**
   The later manifest without its version.
   */
  const later = withoutVersionOf(after,);
  if (!earlier.present) return false;
  if (!later.present) return false;
  return earlier.value === later.value;
}

//endregion Reading one manifest comparison

//region Reading every changed manifest of a range

/**
 The changed `package.json` paths of one range whose two texts differ only in the top-level `version` field.

 @param changed - the check's range

 @param headCommit - the commit under test

 @param textAt - reads one file's text at one commit, empty when that commit holds none

 @param textsAt - reads many files of one commit at once, when the plan supplies one

 @returns the paths whose change is only the version line

 @example
 ```ts
 await versionOnlyPackageManifestPathsOfRange({ changed, headCommit, textAt });
 ```
 */
export async function versionOnlyPackageManifestPathsOfRange({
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
  /**
   The changed paths that are package manifests.
   */
  const manifestPaths = [...changed.paths,].filter(isPackageManifestPath,);
  /**
   The manifests whose only change is their version.
   */
  const versionOnly = new Set<string>();
  if (manifestPaths.length === 0) return versionOnly;
  if (textsAt !== undefined) {
    /**
     Both ends of every changed manifest, one batch read each.
     */
    const [before, after,] = await Promise.all([
      textsAt({
        commit: changed.start,
        paths: manifestPaths,
      },),
      textsAt({
        commit: headCommit,
        paths: manifestPaths,
      },),
    ],);
    for (const path of manifestPaths) {
      if (manifestsDifferOnlyInVersion({
        before: before.get(path,) ?? '',
        after: after.get(path,) ?? '',
      },)) versionOnly.add(path,);
    }
    return versionOnly;
  }
  /* oxlint-disable eslint/no-await-in-loop -- each wave of manifests is read before the next starts, so many changed manifests do not start every reader together. */
  for (let at = 0; at < manifestPaths.length; at += MANIFESTS_PER_WAVE) {
    /**
     This wave's manifests.
     */
    const wave = manifestPaths.slice(
      at,
      at + MANIFESTS_PER_WAVE,
    );
    /**
     The two ends of each manifest in the wave, read together.
     */
    const texts = await Promise.all(wave.map(async function endsOf(path: string,): Promise<{
      readonly path: string;
      readonly before: string;
      readonly after: string;
    }> {
      /**
       The manifest's text at both ends.
       */
      const [before, after,] = await Promise.all([
        textAt({
          commit: changed.start,
          path,
        },),
        textAt({
          commit: headCommit,
          path,
        },),
      ],);
      return {
        path,
        before,
        after,
      };
    },),);
    for (const {
      path,
      before,
      after,
    } of texts) {
      if (manifestsDifferOnlyInVersion({
        before,
        after,
      },)) versionOnly.add(path,);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return versionOnly;
}

/**
 The changed paths of one range without the manifests whose only change is their top-level version.

 @param changed - the check's range

 @param headCommit - the commit under test

 @param textAt - reads one file's text at one commit

 @param textsAt - reads many files of one commit at once, when the plan supplies one

 @returns the changed paths that stay changes for the check

 @example
 ```ts
 await pathsWithoutVersionOnly({ changed, headCommit, textAt });
 ```
 */
export async function pathsWithoutVersionOnly({
  changed,
  headCommit,
  textAt,
  textsAt,
}: {
  readonly changed: ChangedPaths;
  readonly headCommit: string;
  readonly textAt: CommitTextReader;
  readonly textsAt?: CommitTextsReader;
},): Promise<readonly string[]> {
  /**
   The changed manifests whose only change is their version line.
   */
  const versionOnly = await versionOnlyPackageManifestPathsOfRange({
    changed,
    headCommit,
    textAt,
    ...(textsAt === undefined ? {} : { textsAt, }),
  },);
  return [...changed.paths,].filter(function isNotVersionOnly(path: string,): boolean {
    return !versionOnly.has(path,);
  },);
}

//endregion Reading every changed manifest of a range
