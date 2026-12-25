/**
 The branches a release of a named commit publishes from, and in a dry run merges into, made at the commits they have to
 start at. The dispatch command makes them with the person's own token, and the release workflow makes what is missing.

 @module
 */

import {
  defaultWorkflow,
  ghProgram,
  runStatusCompleted,
  unfinishedRunLimit,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  rehearsalBranchName,
  rehearsalTargetBranchName,
  releaseBranchName,
  tagCheckBranchName,
  versionOfReleaseBranch,
} from './release-branch-names.ts';
import type { ReleaseSubject } from './release-guard.ts';
import {
  createBranch,
  deleteBranch,
  holdsCommit,
  listBranches,
  readBranchCommit,
  type RefRunner,
  type RepositoryAccess,
} from './release-refs.ts';
import { buildBranchRunsArguments } from './service-arguments.ts';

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

/**
 Refuse, before anything is published, a commit at which GitHub refuses this job a new reference: the job that makes the
 release tag holds the same token, and a tag refused after crates.io took the version leaves a release half made.

 GitHub refused the token of a job a new reference at commits whose workflow files differ much from the default branch's,
 also where a branch already held the commit
 (`doc/troubleshooting/github-refuses-a-job-token-a-branch-at-an-older-commit-with-other-workflow-files.md`).
 A tag cannot be tried without making one, so a branch is made in its place and removed again.

 @param subject - crate, version and repository; a crate without a GitHub release gets no tag and is not asked about

 @param commit - the named commit, whose workflow files the bump on top of it keeps

 @param run - runs a program call with the job's token

 @param print - prints one line

 @throws CrateReleaseError when GitHub refuses the reference

 @example
 ```ts
 await assertTagCanBeMade({ subject, commit, run, print: console.log });
 ```
 */
export async function assertTagCanBeMade({
  subject,
  commit,
  run,
  print,
}: {
  readonly subject: ReleaseSubject;
  readonly commit: string;
  readonly run: RefRunner;
  readonly print: (line: string) => void;
}): Promise<void> {
  if (!subject.hasGithubRelease)
    return;
  /**
   The repository the reference is made in.
   */
  const access: RepositoryAccess = {
    root: subject.root,
    repo: subject.repo,
    run,
  };
  /**
   The reference tried.
   */
  const branch = tagCheckBranchName(subject);
  // One a run that stopped half way left would make the creation fail for another reason.
  await deleteBranch({
    access,
    branch,
  });
  try {
    await createBranch({
      access,
      branch,
      commit,
    });
  }
  catch (error) {
    if (!(error instanceof CrateReleaseError))
      throw error;
    throw new CrateReleaseError(
      `GitHub refuses this job's token a new reference at ${commit}, so it would refuse the release tag after ${subject.crate} ${subject.version} is published. Release a newer commit of the default branch.`,
      { cause: error },
    );
  }
  await deleteBranch({
    access,
    branch,
  });
  print(`GitHub lets this job make a reference at ${commit}, so the release tag can be made (${branch} was made and removed)`);
}
