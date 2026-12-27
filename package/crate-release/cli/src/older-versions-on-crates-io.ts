/**
 What the crates.io index says of a crate's versions: which of them a release leaves behind, and what a version asks of
 other crates. Also the rule that says whether a crate's older versions are yanked at all.

 @module
 */

import {
  compare,
  prerelease,
} from 'semver';

import {
  exactPinPrefix,
  registryFileName,
} from './constants.ts';
import type { CrateRegistry, } from './crate-registry.ts';
import { manifestOf, } from './detect-publish-state-names.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { CrateReleaseError } from './error.ts';
import type { RepositoryReleaseFiles, } from './repository-release-files.ts';
import { isReleaseVersion, } from './version.ts';

//region Whether a crate's older versions are yanked

/**
 What a release does with the older versions of its crate on crates.io.
 */
export type OlderVersionsRule =
  | {
    readonly yanked: true;
    /**
     Crates of the registry whose manifest pins this crate, and whose newest version may still ask for a yanked one.
     */
    readonly dependents: readonly string[];
  }
    | {
      readonly yanked: false;
      /**
       Why they stay, for the line the wait prints.
       */
      readonly reason: string;
    };

/**
 Say what a release does with the older versions of a crate.

 Every crate of the registry has them yanked unless its entry says otherwise. A crate the registry does not list is not
 one this repository publishes, so nothing of it is yanked.

 @param registry - the registry of releasable crates, absent when the caller has none

 @param crateName - crate being released

 @param repositoryFiles - repository snapshot whose pin files name the dependents, needed for a crate the registry lists

 @returns whether they are yanked, with the crates that build on this one or the reason they stay

 @throws CrateReleaseError when the versions of a listed crate would be yanked and the repository was not read

 @example
 ```ts
 olderVersionsRuleOf({ registry, crateName: 'monochromatic-jsonc-edit', repositoryFiles });
 ```
 */
export function olderVersionsRuleOf({
  registry,
  crateName,
  repositoryFiles,
}: {
  readonly registry?: CrateRegistry;
  readonly crateName: string;
  readonly repositoryFiles?: RepositoryReleaseFiles;
}): OlderVersionsRule {
  /**
   The crate's entry.
   */
  const entry = registry?.get(crateName);
  if ((registry === undefined) || (entry === undefined))
    return {
      yanked: false,
      reason: `${registryFileName} does not list the crate`,
    };
  if (entry.publishSettings
    .keepsOlderVersions)
    return {
      yanked: false,
      reason: `the crate's entry of ${registryFileName} says "keepsOlderVersions"`,
    };
  if (repositoryFiles === undefined)
    throw new CrateReleaseError(`Nobody read which manifests pin ${crateName}, so what builds on its older versions is not known.`);
  /**
   The snapshot's files of this crate.
   */
  const crateFiles = repositoryFiles.filesOf({
    crateName,
    crateDirectory: entry.crateDirectory
  });
  /**
   Manifests that pin this crate, which name the crates of the registry that build on it.
   */
  const { pinFiles } = crateFiles;
  /**
   Crates of the registry whose manifest is among those that pin this one.
   */
  const dependents: string[] = [];
  for (const [name, other] of registry) {
    if (pinFiles.includes(manifestOf(other)))
      dependents.push(name);
  }
  return {
    yanked: true,
    dependents,
  };
}

//endregion Whether a crate's older versions are yanked

//region The index of one crate

/**
 What one version asks of another crate.
 */
export type IndexedRequirement = {
  readonly crate: string;
  readonly requirement: string;
};

/**
 One version as the index lists it.
 */
export type IndexedVersion = {
  readonly version: string;
  readonly yanked: boolean;
  readonly requirements: readonly IndexedRequirement[];
};

/**
 Read what one dependency entry of an index line asks for.

 @param entry - one element of the line's `deps`

 @returns the requirement alone in a list, or nothing for an entry without a crate or a requirement

 @example
 ```ts
 requirementOf({ name: 'a', req: '=1.0.0' });
 ```
 */
function requirementOf(entry: unknown): readonly IndexedRequirement[] {
  if ((!isRecord(entry)) || ((typeof entry.req) !== 'string'))
    return [];
  /**
   The crate's own name: a dependency under another name keeps it in `package`.
   */
  const crate = entry.package ?? entry.name;
  return (typeof crate) === 'string'
    ? [{
      crate: crate as string,
      requirement: entry.req as string,
    }]
    : [];
}

/**
 Read one line of the index.

 @param line - JSON text of one version

 @returns the version, or a miss when the line is not a version the index could have written

 @example
 ```ts
 indexedVersionOf('{"vers":"1.0.0","yanked":false,"deps":[]}');
 ```
 */
function indexedVersionOf(line: string): Lookup<IndexedVersion> {
  /**
   The line as JSON.
   */
  const entry = parseJson(line);
  if (!entry.found)
    return entry;
  if ((!isRecord(entry.value))
    || ((typeof entry.value
      .vers) !== 'string')
    || (!isReleaseVersion(entry.value
      .vers as string))
    || ((typeof entry.value
      .yanked) !== 'boolean')
    || (!Array.isArray(entry.value
      .deps)))
    return missingValue('The crates.io index answered with a line that is no version.');
  return foundValue({
    version: entry.value
      .vers as string,
    yanked: entry.value
      .yanked as boolean,
    requirements: (entry.value
      .deps as readonly unknown[])
      .flatMap(requirementOf),
  });
}

/**
 Read every version the index lists of a crate. One line that cannot be read refuses the whole answer, because a yank
 decided on part of it could be the wrong one.

 @param body - the index file of the crate, one JSON object a line

 @returns the versions in the order they were published, or a miss that says what could not be read

 @example
 ```ts
 parseCrateIndex('{"vers":"1.0.0","yanked":false,"deps":[]}\n');
 ```
 */
export function parseCrateIndex(body: string): Lookup<readonly IndexedVersion[]> {
  /**
   The versions read so far.
   */
  const versions: IndexedVersion[] = [];
  for (const line of body.split('\n')) {
    if (line.trim() === '')
      continue;
    /**
     The version of this line.
     */
    const version = indexedVersionOf(line);
    if (!version.found)
      return version;
    versions.push(version.value);
  }
  return versions.length === 0 ? missingValue('The crates.io index lists no version.') : foundValue(versions);
}

/**
 Find the stable version a release candidate leaves on offer: the newest one. `cargo install <crate>` takes no candidate
 by itself, so without it the crate could not be installed by its name until the next stable release, which yanks it (the
 owner on 2026-12-25).

 @param versions - every version the index lists

 @param released - version just released

 @returns the version, or a miss when the release is stable itself or no stable version is on offer

 @example
 ```ts
 stableVersionLeftOnOffer({ versions, released: '0.3.0-rc.1' });
 ```
 */
export function stableVersionLeftOnOffer({
  versions,
  released,
}: {
  readonly versions: readonly IndexedVersion[];
  readonly released: string;
}): Lookup<string> {
  if (prerelease(released) === null)
    return missingValue('A stable release leaves no other version on offer.');
  /**
   The newest stable version still offered.
   */
  const [newest] = versions
    .filter(function isOfferedAndStable({
      version,
      yanked,
    }) {
      return (!yanked) && (prerelease(version) === null);
    })
    .toSorted(function newestFirst(
      one,
      other,
    ) {
      return compare(
        other.version,
        one.version,
      );
    });
  return newest === undefined ? missingValue('No stable version is on offer.') : foundValue(newest.version);
}

/**
 List the versions a release leaves behind: those still offered that are older than it, by the order of version numbers.
 A version with a higher number that was published earlier is not older, so a mend of an old line yanks nothing newer. A
 release candidate leaves the newest stable version on offer (see `stableVersionLeftOnOffer`).

 @param versions - every version the index lists

 @param released - version just released

 @returns the versions to yank, the oldest first

 @example
 ```ts
 olderOfferedVersions({ versions, released: '0.2.0' });
 ```
 */
export function olderOfferedVersions({
  versions,
  released,
}: {
  readonly versions: readonly IndexedVersion[];
  readonly released: string;
}): readonly string[] {
  /**
   The stable version a candidate does not touch.
   */
  const left = stableVersionLeftOnOffer({
    versions,
    released,
  });
  return versions
    .filter(function isLeftBehind({
      version,
      yanked,
    }) {
      return (!yanked) && (compare(
        version,
        released,
      ) < 0)
        && ((!left.found) || (version !== left.value));
    })
    .map(function versionOf({ version }) {
      return version;
    })
    .toSorted(function oldestFirst(
      one,
      other,
    ) {
      return compare(
        one,
        other,
      );
    });
}

/**
 Find the exact pin on a yanked version that the newest offered version of a crate still holds.

 @param versions - every version the index lists of the crate that depends on the released one

 @param crateName - crate just released

 @param yanked - its yanked versions

 @returns the version that holds the pin and the yanked version it asks for, or a miss when it asks for none

 @example
 ```ts
 pinOnYankedVersion({ versions, crateName: 'a', yanked: new Set(['0.1.0']) });
 ```
 */
export function pinOnYankedVersion({
  versions,
  crateName,
  yanked,
}: {
  readonly versions: readonly IndexedVersion[];
  readonly crateName: string;
  readonly yanked: ReadonlySet<string>;
}): Lookup<{
  readonly holder: string;
  readonly pinned: string;
}> {
  /**
   The newest version still offered, which is the one a new project takes.
   */
  const [newest] = versions
    .filter(function isOffered(version) {
      return !version.yanked;
    })
    .toSorted(function newestFirst(
      one,
      other,
    ) {
      return compare(
        other.version,
        one.version,
      );
    });
  /**
   The yanked version it asks for by an exact pin.
   */
  const pinned = newest?.requirements
    .filter(function isExactPin({
      crate,
      requirement,
    }) {
      return (crate === crateName) && requirement.startsWith(exactPinPrefix);
    })
    .map(function pinnedVersion({ requirement }) {
      return requirement.slice(exactPinPrefix.length)
        .trim();
    })
    .find(function isYanked(version) {
      return yanked.has(version);
    });
  return (newest === undefined) || (pinned === undefined)
    ? missingValue('It asks for no yanked version.')
    : foundValue({
      holder: newest.version,
      pinned,
    });
}

//endregion The index of one crate
