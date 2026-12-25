/**
 Whether a push publishes a version whose bump it carries, which a release or a release branch can have settled.

 @module
 */

import {
  alreadyOnCratesIoNotice,
  cratesThatStayIdleForAnIndexedVersion,
  releasedAlreadyNotice,
} from './constants.ts';
import { goesToCratesIo } from './crates-io-version-label.ts';
import { CrateReleaseError } from './error.ts';
import { releaseTag } from './publish-legs.ts';
import { releaseBranchName } from './release-branch-names.ts';

/**
 What the push rules ask about a version.
 */
export type PushLookups = {
  /**
   Ask the crates.io index whether it lists this version of this crate.

   A query that could not be made answers `false`, which publishes: a version the index does not list is the one
   crates.io accepts, so a failure to ask must never become a failure to publish.
   */
  readonly indexListsVersion: (input: {
    readonly crate: string;
    readonly version: string;
  }) => Promise<boolean>;
  /**
   Ask GitHub whether a release tag exists. A lookup that cannot be made throws, because a push that guessed could make
   a release from another source than the version's.
   */
  readonly releaseTagExists: (input: { readonly tag: string }) => Promise<boolean>;
  /**
   Ask GitHub whether a release branch exists. A lookup that cannot be made throws.
   */
  readonly releaseBranchExists: (input: { readonly branch: string }) => Promise<boolean>;
};

/**
 What this run should do about one crate.
 */
export type PublishDecision = {
  /**
   `true` when the crate's publish, build and release jobs run.
   */
  readonly publish: boolean;
  /**
   A notice to log, absent unless the decision has a reason a reader would otherwise have to reconstruct.
   */
  readonly note?: string;
};

/**
 Whether everything a publish of a version would make exists: the version on crates.io where it goes there, and the tag
 of its GitHub release where the crate has one.

 @param crate - crate name

 @param version - version

 @param hasGithubRelease - whether a release of the crate makes a GitHub release

 @param effects - the index query and the tag lookup

 @returns true when the version is released

 @example
 ```ts
 await isReleased({ crate: 'a', version: '1.0.0', hasGithubRelease: true, effects });
 ```
 */
async function isReleased({
  crate,
  version,
  hasGithubRelease,
  effects,
}: {
  readonly crate: string;
  readonly version: string;
  readonly hasGithubRelease: boolean;
  readonly effects: PushLookups;
}): Promise<boolean> {
  if (hasGithubRelease) {
    if (!(await effects.releaseTagExists({
      tag: releaseTag({
        crate,
        version,
      }),
    })))
      return false;
    return (!goesToCratesIo(version)) || (await effects.indexListsVersion({
      crate,
      version,
    }));
  }
  return goesToCratesIo(version) && (await effects.indexListsVersion({
    crate,
    version,
  }));
}

/**
 Whether a push publishes a version whose bump it carries.

 A release publishes from its own branch and merges the bump afterwards, so a push that carries a released version
 publishes nothing: a release here cannot be made twice. A version that a release branch still holds unreleased was
 merged before its release ended, and a push that published it would build the default branch's tree, which is not the
 commit that was named; the crate fails instead. A version with nothing to publish anywhere is not held to that. The crate whose chain stays idle for a version crates.io lists does so
 as before. Every other crate publishes, which is how a first version is finished after the hand publish the runbook
 records.

 @param crate - crate name, which is also its name on crates.io

 @param after - version the working tree holds

 @param hasGithubRelease - whether a release of the crate makes a GitHub release

 @param effects - the index query and the lookups

 @returns whether the push publishes the version, and the notice to log when it does not

 @throws CrateReleaseError when a release branch holds the version unreleased, or a lookup cannot be made

 @example
 ```ts
 await publishesOnPush({ crate: 'forbidden-strings', after: '0.4.2', hasGithubRelease: true, effects });
 ```
 */
export async function publishesOnPush({
  crate,
  after,
  hasGithubRelease,
  effects,
}: {
  readonly crate: string;
  readonly after: string;
  readonly hasGithubRelease: boolean;
  readonly effects: PushLookups;
}): Promise<PublishDecision> {
  if (await isReleased({
    crate,
    version: after,
    hasGithubRelease,
    effects,
  }))
    return {
      publish: false,
      note: `${crate} ${after} ${releasedAlreadyNotice}`,
    };
  // A version that neither goes to crates.io nor gets a GitHub release is published nowhere: the planner gives it no
  // job, and its release is the bump on the default branch, however that bump got there.
  if ((!hasGithubRelease) && (!goesToCratesIo(after)))
    return { publish: true };
  /**
   The branch a release of this version publishes from.
   */
  const branch = releaseBranchName({
    crate,
    version: after,
  });
  if (await effects.releaseBranchExists({ branch }))
    throw new CrateReleaseError(
      `${branch} holds ${crate} ${after}, which is not released, so this push publishes nothing of it: its release publishes it from that branch. Finish that release by running its failed publish jobs again, or delete the branch to let a push publish what the default branch holds.`,
    );
  if ((!cratesThatStayIdleForAnIndexedVersion.has(crate)) || (!goesToCratesIo(after)))
    return { publish: true };
  /**
   Whether the index already lists this version, which nothing could publish a second time.
   */
  const listed = await effects.indexListsVersion({
    crate,
    version: after,
  });
  return listed
    ? {
      publish: false,
      note: `${crate} ${after} ${alreadyOnCratesIoNotice}`,
    }
    : { publish: true };
}
