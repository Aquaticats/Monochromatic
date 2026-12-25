/**
 What stands between a named commit and its release. A release publishes exactly the commit it was given, so what is
 asked here is about that commit and the version, never about what the default branch holds meanwhile:

 - the commit is on the branch the release is dispatched on;
 - it carries the release steps of the current generation, because the publish workflow runs as that commit holds it;
 - the version is not released already, on crates.io or as a GitHub release;
 - the branch the release publishes from starts at that commit.

 The dispatch command asks before it starts the workflow, and the workflow asks again on the runner.

 @module
 */

import {
  curlProgram,
  defaultCurlMaxTimeSeconds,
  defaultUserAgent,
  defaultWorkflow,
  ghProgram,
  releaseGenerationFile,
  runStatusCompleted,
  unfinishedRunLimit,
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
  rehearsalBranchName,
  rehearsalTargetBranchName,
  releaseBranchName,
  versionOfReleaseBranch,
} from './release-branch-names.ts';
import {
  createBranch,
  deleteBranch,
  holdsCommit,
  listBranches,
  readBranchCommit,
  type RefRunner,
  type RepositoryAccess,
  tagExists,
} from './release-refs.ts';
import {
  buildBranchRunsArguments,
  buildCratesIoArguments,
  buildFileContentsArguments,
} from './service-arguments.ts';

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
  return answer.found && isRecord(answer.value) && ((typeof answer.value
    .generation) === 'number')
    ? answer.value
      .generation as number
    : 0;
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

/**
 Name the other release branches of the crate that the branch does not hold, which a person has still to merge or
 delete. They stop nothing: the version being released has its own branch.

 @param subject - crate, version and repository

 @param access - repository, directory and runner

 @param headCommit - commit of the branch the release is dispatched on

 @param print - prints one line
 */
async function noteBranchesTheHeadLacks({
  subject,
  access,
  headCommit,
  print,
}: {
  readonly subject: ReleaseSubject;
  readonly access: RepositoryAccess;
  readonly headCommit: string;
  readonly print: (line: string) => void;
}): Promise<void> {
  /**
   The release branches of this crate for other versions.
   */
  const others = (await listBranches({
    access,
    prefix: releaseBranchName({
      crate: subject.crate,
      version: '',
    }),
  })).filter(function isOtherVersion({ branch }) {
    /**
     The version the branch is for.
     */
    const version = versionOfReleaseBranch({
      branch,
      crate: subject.crate,
    });
    return version.found && (version.value !== subject.version);
  });
  await Promise.all(others.map(async function noteIfLacking({
    branch,
    commit,
  }) {
    if (!(await holdsCommit({
      access,
      commit,
      head: headCommit,
    })))
      print(
        `::warning::${branch} is not merged: it holds a release whose version the default branch may lack. Merge it if that release was published, delete it if it was not.`,
      );
  }));
}

/**
 Make a branch start at a commit.

 A branch that is there elsewhere is what an earlier attempt at the same version left. The version is not released (the
 caller asked), so nothing was published from it, and it is made anew; unless a publish run on it has not ended yet,
 which could still publish from it.

 @param access - repository, directory and runner

 @param branch - branch to make

 @param commit - commit it has to start at

 @param print - prints one line

 @throws CrateReleaseError when a publish run on the branch has not ended, or the branch cannot be made
 */
async function ensureBranchAt({
  access,
  branch,
  commit,
  print,
}: {
  readonly access: RepositoryAccess;
  readonly branch: string;
  readonly commit: string;
  readonly print: (line: string) => void;
}): Promise<void> {
  /**
   Where the branch points now, when it exists.
   */
  const existing = await readBranchCommit({
    access,
    branch,
  });
  if (existing.found) {
    if (existing.value === commit) {
      print(`${branch} is at ${commit} already`);
      return;
    }
    await assertNoUnfinishedPublish({
      access,
      branch,
    });
    print(
      `${branch} was left at ${existing.value} by an earlier attempt that released nothing; making it anew at ${commit}`,
    );
    await deleteBranch({
      access,
      branch,
    });
  }
  await createBranch({
    access,
    branch,
    commit,
  });
  print(`${branch} starts at ${commit}`);
}

/**
 Refuse to move a branch that a publish run may still publish from.

 @param access - repository, directory and runner

 @param branch - branch that is about to be made anew

 @throws CrateReleaseError when a run on the branch has not ended, or the runs cannot be listed
 */
async function assertNoUnfinishedPublish({
  access,
  branch,
}: {
  readonly access: RepositoryAccess;
  readonly branch: string;
}): Promise<void> {
  /**
   How the listing ended.
   */
  const result = await access.run({
    program: ghProgram,
    args: buildBranchRunsArguments({
      workflow: defaultWorkflow,
      branch,
      limit: unfinishedRunLimit,
      repo: access.repo,
    }),
    cwd: access.root,
  });
  /**
   The listed runs.
   */
  const answer = parseJson(result.stdout);
  if ((result.status !== 0) || (!answer.found)
    || (!Array.isArray(answer.value)))
    throw new CrateReleaseError(
      `The ${defaultWorkflow} runs of ${branch} could not be listed, so whether one of them still publishes from it is unknown: ${result.stderr
        .trim()}`,
    );
  /**
   The first run that has not ended.
   */
  const unfinished = (answer.value as readonly unknown[]).find(function hasNotEnded(run) {
    return (!isRecord(run)) || (run.status !== runStatusCompleted);
  });
  if (unfinished !== undefined)
    throw new CrateReleaseError(
      `${branch} exists and ${defaultWorkflow} run ${String(isRecord(unfinished) ? unfinished.databaseId : '?')} on it has not ended, so it could still publish. Wait for it to end or cancel it, then release again.`,
    );
}

/**
 Make the branch a release publishes from, at the named commit, and for a dry run also the branch it merges into.

 @param subject - crate, version and repository

 @param commit - full object name of the commit named for the release

 @param headCommit - commit of the branch the release is dispatched on, which a dry run's merge goes into a copy of

 @param rehearsal - whether the run is a dry run, which gets branches of its own that nothing publishes from

 @param run - runs a program call and reports its status and output

 @param print - prints one line

 @returns the branch the release publishes from

 @throws CrateReleaseError when a branch cannot be made

 @example
 ```ts
 await prepareReleaseBranches({ subject, commit, headCommit, rehearsal: false, run, print: console.log });
 ```
 */
export async function prepareReleaseBranches({
  subject,
  commit,
  headCommit,
  rehearsal,
  run,
  print,
}: {
  readonly subject: ReleaseSubject;
  readonly commit: string;
  readonly headCommit: string;
  readonly rehearsal: boolean;
  readonly run: RefRunner;
  readonly print: (line: string) => void;
}): Promise<string> {
  /**
   The repository the branches are made in.
   */
  const access: RepositoryAccess = {
    root: subject.root,
    repo: subject.repo,
    run,
  };
  await noteBranchesTheHeadLacks({
    subject,
    access,
    headCommit,
    print,
  });
  /**
   The branch the release publishes from.
   */
  const branch = rehearsal ? rehearsalBranchName(subject) : releaseBranchName(subject);
  await ensureBranchAt({
    access,
    branch,
    commit,
    print,
  });
  if (rehearsal)
    await ensureBranchAt({
      access,
      branch: rehearsalTargetBranchName(subject),
      commit: headCommit,
      print,
    });
  return branch;
}
