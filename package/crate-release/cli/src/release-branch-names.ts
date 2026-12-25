/**
 The names of the branches a release makes. A release puts its version bump on a branch that starts at the commit being
 released and publishes from it, so every program that makes, publishes from, merges or looks for that branch names it
 here.

 @module
 */

import {
  branchRefPrefix,
  rehearsalBranchMarker,
  rehearsalTargetMarker,
  tagCheckMarker,
  releaseBranchNamespace,
} from './constants.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { isReleaseVersion } from './version.ts';

/**
 What a release branch is named after.
 */
export type ReleasedVersion = {
  readonly crate: string;
  readonly version: string;
};

/**
 Name of the branch a real release publishes from.

 @param crate - crate being released

 @param version - version being released

 @returns `release/<crate>-<version>`

 @example
 ```ts
 releaseBranchName({ crate: 'a', version: '1.0.0' }); // 'release/a-1.0.0'
 ```
 */
export function releaseBranchName({
  crate,
  version,
}: ReleasedVersion): string {
  return `${releaseBranchNamespace}${crate}-${version}`;
}

/**
 Name of the branch of a dry run, which nothing publishes from for real.

 @param crate - crate the dry run rehearses

 @param version - version the dry run rehearses

 @returns `release/dry-run-<crate>-<version>`

 @example
 ```ts
 rehearsalBranchName({ crate: 'a', version: '1.0.0' });
 ```
 */
export function rehearsalBranchName({
  crate,
  version,
}: ReleasedVersion): string {
  return `${releaseBranchNamespace}${rehearsalBranchMarker}${crate}-${version}`;
}

/**
 Name of the throwaway branch a dry run merges its bump into, in place of the default branch.

 @param crate - crate the dry run rehearses

 @param version - version the dry run rehearses

 @returns `release/dry-run-target-<crate>-<version>`

 @example
 ```ts
 rehearsalTargetBranchName({ crate: 'a', version: '1.0.0' });
 ```
 */
export function rehearsalTargetBranchName({
  crate,
  version,
}: ReleasedVersion): string {
  return `${releaseBranchNamespace}${rehearsalTargetMarker}${crate}-${version}`;
}

/**
 Name of the reference the release job makes and removes to learn whether GitHub would let it make the release tag.

 @param crate - crate being released

 @param version - version being released

 @returns `release/tag-check-<crate>-<version>`

 @example
 ```ts
 tagCheckBranchName({ crate: 'a', version: '1.0.0' });
 ```
 */
export function tagCheckBranchName({
  crate,
  version,
}: ReleasedVersion): string {
  return `${releaseBranchNamespace}${tagCheckMarker}${crate}-${version}`;
}

/**
 Read the branch a reference names.

 @param ref - full reference name, as `GITHUB_REF` holds it

 @returns the branch, or a miss for a tag or any other reference

 @example
 ```ts
 branchOfRef('refs/heads/release/a-1.0.0'); // found 'release/a-1.0.0'
 ```
 */
export function branchOfRef(ref: string): Lookup<string> {
  return ref.startsWith(branchRefPrefix)
    ? foundValue(ref.slice(branchRefPrefix.length))
    : missingValue(`${ref} is no branch.`);
}

/**
 Read the version out of the name of one crate's release branch.

 A crate name can start another's (`a` and `a-cli`), so what follows the crate name has to be a whole version.

 @param branch - branch name

 @param crate - crate whose release branches are looked for

 @returns the version, or a miss when the branch is no release branch of this crate

 @example
 ```ts
 versionOfReleaseBranch({ branch: 'release/a-1.0.0', crate: 'a' }); // found '1.0.0'
 ```
 */
export function versionOfReleaseBranch({
  branch,
  crate,
}: {
  readonly branch: string;
  readonly crate: string;
}): Lookup<string> {
  /**
   What the branch of this crate's releases starts with.
   */
  const prefix = releaseBranchName({
    crate,
    version: '',
  });
  if (!branch.startsWith(prefix))
    return missingValue(`${branch} is no release branch of ${crate}.`);
  /**
   What follows the crate name.
   */
  const version = branch.slice(prefix.length);
  return isReleaseVersion(version)
    ? foundValue(version)
    : missingValue(`${branch} names no version of ${crate}.`);
}
