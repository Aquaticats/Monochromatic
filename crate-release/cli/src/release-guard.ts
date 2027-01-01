/**
 What stands between a named commit and its release. A release publishes exactly the commit it was given, so what is
 asked here is about that commit and the version, never about what the default branch holds meanwhile:

 - the commit is on the branch the release is dispatched on;
 - it carries the release steps of the current generation, because the publish workflow runs as that commit holds it;
 - the version is not released already, on crates.io or as a GitHub release.

 The dispatch command asks before it starts the workflow, and the workflow asks again on the runner. The branch the
 release publishes from is made by `release-branches-prepare.ts`.

 @module
 */

import {
  curlProgram,
  defaultCurlMaxTimeSeconds,
  defaultUserAgent,
  ghProgram,
  releaseGenerationFile,
} from './constants.ts';
import { goesToCratesIo } from './crates-io-version-label.ts';
import { CrateReleaseError } from './error.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import { releaseTag } from './publish-legs.ts';
import { parseCratesIoCheck } from './publish-results.ts';
import {
  holdsCommit,
  type RefRunner,
  type RepositoryAccess,
  tagExists,
} from './release-refs.ts';
import { buildFileContentsArguments } from './contents-arguments.ts';
import { buildCratesIoArguments } from './service-arguments.ts';

/**
 The version being released and where it is released from.
 */
export type ReleaseSubject = {
  /**
   Absolute directory the programs run in.
   */
  readonly root: string;
  /**
   `owner/name` of the repository.
   */
  readonly repo: string;
  /**
   Crate being released.
   */
  readonly crate: string;
  /**
   Version being released.
   */
  readonly version: string;
  /**
   Whether a release of this crate makes a GitHub release, whose tag says the version is out.
   */
  readonly hasGithubRelease: boolean;
};

/**
 Refuse a commit the branch does not hold.

 @param access - repository, directory and runner

 @param commit - commit named for the release

 @param branch - name of the branch and the commit it pointed to at the dispatch

 @throws CrateReleaseError when the branch does not hold the commit, or GitHub cannot say
 */
async function assertOnBranch({
  access,
  commit,
  branch,
}: {
  readonly access: RepositoryAccess;
  readonly commit: string;
  readonly branch: {
    readonly name: string;
    readonly head: string;
  };
}): Promise<void> {
  if (!(await holdsCommit({
    access,
    commit,
    head: branch.head,
  })))
    throw new CrateReleaseError(
      `${commit} is not on ${branch.name}: ${branch.name} at ${branch.head} does not hold it. Merge the commit into ${branch.name} and push it, or name a commit that is on it.`,
    );
}

/**
 Refuse a commit whose release steps are older than those of the branch the release is dispatched on.

 @param access - repository, directory and runner

 @param commit - commit named for the release

 @param generation - generation of the release steps of the dispatching checkout

 @throws CrateReleaseError when the commit holds no generation or an earlier one, or GitHub cannot say
 */
async function assertCarriesReleaseSteps({
  access,
  commit,
  generation,
}: {
  readonly access: RepositoryAccess;
  readonly commit: string;
  readonly generation: number;
}): Promise<void> {
  /**
   How the read of the file at the commit ended.
   */
  const result = await access.run({
    program: ghProgram,
    args: buildFileContentsArguments({
      path: releaseGenerationFile,
      sha: commit,
      repo: access.repo,
    }),
    cwd: access.root,
  });
  /**
   The generation the commit holds, zero when it holds none.
   */
  const held = result.status === 0 ? readGeneration(result.stdout) : 0;
  if (held < generation)
    throw new CrateReleaseError(
      `${commit} is older than the release steps of this branch: ${releaseGenerationFile} at it ${
        result.status === 0 ? `holds generation ${String(held)}` : `could not be read (${result.stderr
          .trim()})`
      }, and generation ${String(generation)} is needed. The publish workflow runs as the released commit holds it, so it would miss a gate. Name a newer commit.`,
    );
}

/**
 Read the generation out of the text of the generation file.

 @param text - the file's text

 @returns the generation, zero when the text names none

 @example
 ```ts
 readGeneration('{ "generation": 1 }'); // 1
 ```
 */
export function readGeneration(text: string): number {
  /**
   Parsed file.
   */
  const answer = parseJson(text);
  if ((!answer.found) || (!isRecord(answer.value)))
    return 0;
  /**
   The generation the file names.
   */
  const { generation } = answer.value;
  return (typeof generation) === 'number' ? generation as number : 0;
}

/**
 Refuse a version that is released already, on crates.io or as a GitHub release. crates.io accepts a version once and a
 release here cannot be replaced, so a second release of it could only mix two sources under one number.

 @param subject - crate, version and repository

 @param access - repository, directory and runner

 @throws CrateReleaseError when the version is released, or whether it is cannot be told
 */
async function assertNotReleased({
  subject,
  access,
}: {
  readonly subject: ReleaseSubject;
  readonly access: RepositoryAccess;
}): Promise<void> {
  /**
   Crate and version as messages name them.
   */
  const named = `${subject.crate} ${subject.version}`;
  if (goesToCratesIo(subject.version)) {
    /**
     How the crates.io query ended.
     */
    const answer = await access.run({
      program: curlProgram,
      args: buildCratesIoArguments({
        crateName: subject.crate,
        version: subject.version,
        userAgent: defaultUserAgent,
        maxTimeSeconds: defaultCurlMaxTimeSeconds,
      }),
      cwd: access.root,
    });
    /**
     What the answer says about the version.
     */
    const check = parseCratesIoCheck(answer);
    if (check.state === 'published')
      throw new CrateReleaseError(
        `${named} is on crates.io already, published ${check.createdAt}. Release a later version. If its release branch is still to be merged into the default branch, merge it.`,
      );
    if (check.state !== 'missing')
      throw new CrateReleaseError(`Whether ${named} is on crates.io could not be checked: ${check.reason}`);
  }
  if (!subject.hasGithubRelease)
    return;
  /**
   The tag the release of this version takes.
   */
  const tag = releaseTag({
    crate: subject.crate,
    version: subject.version,
  });
  if (await tagExists({
    access,
    tag,
  }))
    throw new CrateReleaseError(`${named} is released already: the tag ${tag} exists. Release a later version.`);
}

/**
 Refuse a release of a commit that cannot be released as named. Writes nothing.

 @param subject - crate, version and repository

 @param commit - full object name of the commit named for the release

 @param branch - name of the branch the release is dispatched on and the commit it pointed to

 @param generation - generation of the release steps of the dispatching checkout

 @param run - runs a program call and reports its status and output

 @throws CrateReleaseError naming what stands against the release

 @example
 ```ts
 await assertReleasable({ subject, commit, branch: { name: 'main', head }, generation: 1, run });
 ```
 */
export async function assertReleasable({
  subject,
  commit,
  branch,
  generation,
  run,
}: {
  readonly subject: ReleaseSubject;
  readonly commit: string;
  readonly branch: {
    readonly name: string;
    readonly head: string;
  };
  readonly generation: number;
  readonly run: RefRunner;
}): Promise<void> {
  /**
   The repository the checks ask.
   */
  const access: RepositoryAccess = {
    root: subject.root,
    repo: subject.repo,
    run,
  };
  await assertOnBranch({
    access,
    commit,
    branch,
  });
  await assertCarriesReleaseSteps({
    access,
    commit,
    generation,
  });
  await assertNotReleased({
    subject,
    access,
  });
}
