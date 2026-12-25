/**
 The last step of a publish run from a release branch: the version bump reaches the default branch by a merge, after the
 version is published and only then, so the default branch never holds a version that is not out, and the push that
 follows a merge by hand finds it released.

 A dry run rehearses the same call on a throwaway branch in place of the default branch and deletes the branches it
 used.

 @module
 */

import {
  curlProgram,
  defaultCurlMaxTimeSeconds,
  defaultUserAgent,
  failureExitCode,
  ghProgram,
  publishJobNames,
} from './constants.ts';
import { goesToCratesIo } from './crates-io-version-label.ts';
import { CrateReleaseError } from './error.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  type JobResults,
  unpassedJobs,
} from './release-job-results.ts';
import { releaseTag } from './publish-legs.ts';
import { parseCratesIoCheck } from './publish-results.ts';
import {
  rehearsalBranchName,
  rehearsalTargetBranchName,
} from './release-branch-names.ts';
import {
  createBranch,
  deleteBranch,
  readBranchCommit,
  type RefRunner,
  type RepositoryAccess,
  tagExists,
} from './release-refs.ts';
import { buildCratesIoArguments } from './service-arguments.ts';

/**
 What the merge of one publish run is told.
 */
export type ReleaseMerge = {
  /**
   Absolute path of the checkout.
   */
  readonly root: string;
  /**
   `owner/name` of the repository.
   */
  readonly repo: string;
  /**
   The release branch the run is on.
   */
  readonly branch: string;
  /**
   The bump the run published.
   */
  readonly releaseCommit: string;
  /**
   Whether the run is a dry run.
   */
  readonly rehearsal: boolean;
  readonly crate: string;
  readonly version: string;
  /**
   Whether a release of this crate makes a GitHub release.
   */
  readonly hasGithubRelease: boolean;
  readonly defaultBranch: string;
  /**
   How the jobs before this one ended.
   */
  readonly needs: JobResults;
};

/**
 Refuse to merge a version that is not out: not listed by crates.io where it goes there, or without its release tag.

 @param merge - the run's facts

 @param access - repository, directory and runner

 @throws CrateReleaseError naming what is missing
 */
async function assertPublished({
  merge,
  access,
}: {
  readonly merge: ReleaseMerge;
  readonly access: RepositoryAccess;
}): Promise<void> {
  if (goesToCratesIo(merge.version)) {
    /**
     What crates.io answers about the version.
     */
    const check = parseCratesIoCheck(await access.run({
      program: curlProgram,
      args: buildCratesIoArguments({
        crateName: merge.crate,
        version: merge.version,
        userAgent: defaultUserAgent,
        maxTimeSeconds: defaultCurlMaxTimeSeconds,
      }),
      cwd: access.root,
    }));
    if (check.state !== 'published')
      throw new CrateReleaseError(`${merge.crate} ${merge.version} is not on crates.io: ${check.reason}`);
  }
  if (!merge.hasGithubRelease)
    return;
  /**
   The tag of the version's release.
   */
  const tag = releaseTag({
    crate: merge.crate,
    version: merge.version,
  });
  if (!(await tagExists({
    access,
    tag,
  })))
    throw new CrateReleaseError(`${merge.crate} ${merge.version} has no release tag ${tag}.`);
}

/**
 Merge the bump into a branch through GitHub, which signs the merge commit it makes with the token of the job.

 @param merge - the run's facts

 @param access - repository, directory and runner

 @param base - branch merged into

 @param print - prints one line

 @returns true when the branch holds the bump afterwards, false when GitHub refused the merge
 */
async function mergeInto({
  merge,
  access,
  base,
  print,
}: {
  readonly merge: ReleaseMerge;
  readonly access: RepositoryAccess;
  readonly base: string;
  readonly print: (line: string) => void;
}): Promise<boolean> {
  /**
   How the merge ended.
   */
  const result = await access.run({
    program: ghProgram,
    args: [
      'api',
      `repos/${access.repo}/merges`,
      '--method=POST',
      `--raw-field=base=${base}`,
      `--raw-field=head=${merge.releaseCommit}`,
      `--raw-field=commit_message=Merge branch '${merge.branch}': ${merge.crate} ${merge.version} is published`,
    ],
    cwd: access.root,
  });
  if (result.status !== 0) {
    print(`GitHub refused to merge ${merge.releaseCommit} into ${base}: ${result.stderr
      .trim()}`);
    return false;
  }
  if (result.stdout
    .trim()
    === '') {
    print(`${base} holds ${merge.releaseCommit} already, so there was nothing to merge`);
    return true;
  }
  /**
   The merge commit GitHub made.
   */
  const answer = parseJson(result.stdout);
  /**
   The commit's own record, which says whether GitHub signed it.
   */
  const commit: unknown = answer.found && isRecord(answer.value) ? answer.value
    .commit : undefined;
  /**
   Whether the signature was verified.
   */
  const verified: unknown = isRecord(commit) && isRecord(commit.verification) ? commit.verification
    .verified : undefined;
  print(
    `merged ${merge.releaseCommit} into ${base} as ${
      answer.found && isRecord(answer.value) ? String(answer.value
        .sha) : '(unreadable answer)'
    }, signed by GitHub: ${String(verified)}`,
  );
  return true;
}

/**
 Delete a branch that is still at the published bump.

 @param access - repository, directory and runner

 @param branch - branch to delete

 @param commit - commit it must still be at

 @param print - prints one line
 */
async function deleteBranchAt({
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
   Where the branch is now.
   */
  const head = await readBranchCommit({
    access,
    branch,
  });
  if (!head.found)
    return;
  if (head.value !== commit) {
    print(`${branch} is kept: it moved on to ${head.value}`);
    return;
  }
  await deleteBranch({
    access,
    branch,
  });
  print(`deleted ${branch}`);
}

/**
 Rehearse the merge on the throwaway branch and delete the trial branches. Nothing reaches the default branch.

 @param merge - the run's facts

 @param access - repository, directory and runner

 @param unpassed - why the run did not pass, empty when it did

 @param print - prints one line

 @returns zero, or the failure status when the rehearsed merge was refused
 */
async function rehearseMerge({
  merge,
  access,
  unpassed,
  print,
}: {
  readonly merge: ReleaseMerge;
  readonly access: RepositoryAccess;
  readonly unpassed: readonly string[];
  readonly print: (line: string) => void;
}): Promise<number> {
  /**
   The throwaway branch the bump is merged into.
   */
  const target = rehearsalTargetBranchName(merge);
  /**
   Where that branch is, when the dispatch made it.
   */
  const existing = await readBranchCommit({
    access,
    branch: target,
  });
  if (unpassed.length > 0) {
    print(`the merge is not rehearsed: ${unpassed.join(', ')}. ${merge.branch} is kept, so failed jobs can be run again; the next dry run of this version makes it anew.`);
    if (existing.found)
      await deleteBranch({
        access,
        branch: target,
      });
    return 0;
  }
  if (!existing.found) {
    /**
     Where the default branch is, which the throwaway branch starts from.
     */
    const base = await readBranchCommit({
      access,
      branch: merge.defaultBranch,
    });
    if (!base.found)
      throw new CrateReleaseError(base.reason);
    await createBranch({
      access,
      branch: target,
      commit: base.value,
    });
  }
  /**
   Whether the rehearsed merge went through.
   */
  const merged = await mergeInto({
    merge,
    access,
    base: target,
    print,
  });
  await deleteBranch({
    access,
    branch: target,
  });
  print(`deleted ${target}`);
  if (!merged)
    return failureExitCode;
  if (merge.branch === rehearsalBranchName(merge))
    await deleteBranchAt({
      access,
      branch: merge.branch,
      commit: merge.releaseCommit,
      print,
    });
  return 0;
}

/**
 Merge the published bump of a release branch into the default branch, or say why not.

 Nothing is merged when a job of the run failed: the version may not be out, and the branch stays for failed jobs to be
 run again or for the next release of the version to replace. A merge GitHub refuses leaves the branch and fails the
 job, because the version is out and only a person can resolve the conflict.

 @param run - runs a program call and reports its status and output

 @param print - prints one line

 @param merge - the run's facts

 @returns zero when the default branch holds the bump or nothing was to be merged, the failure status otherwise

 @example
 ```ts
 process.exitCode = await mergeRelease({ merge, run, print: console.log });
 ```
 */
export async function mergeRelease({
  merge,
  run,
  print,
}: {
  readonly merge: ReleaseMerge;
  readonly run: RefRunner;
  readonly print: (line: string) => void;
}): Promise<number> {
  /**
   The repository the calls go to.
   */
  const access: RepositoryAccess = {
    root: merge.root,
    repo: merge.repo,
    run,
  };
  /**
   Why the run did not pass.
   */
  const unpassed = unpassedJobs(merge.needs);
  /**
   Whether any publish job of the run ran and passed.
   */
  const published = publishJobNames.some(function ran(job) {
    /**
     How the job ended, absent when the run had no such job.
     */
    const ended = merge.needs[job];
    return ended
      ?.result
      === 'success';
  });
  if ((unpassed.length === 0) && (!published)) {
    print(`::error::No publish job ran, so ${merge.crate} ${merge.version} is not published and nothing is merged.`);
    return failureExitCode;
  }
  if (merge.rehearsal)
    return await rehearseMerge({
      merge,
      access,
      unpassed,
      print,
    });
  if (unpassed.length > 0) {
    print(
      `::notice::Nothing is merged: ${unpassed.join(', ')}. ${merge.branch} is kept: run the failed jobs again, or release the version anew from a corrected commit.`,
    );
    return 0;
  }
  try {
    await assertPublished({
      merge,
      access,
    });
  }
  catch (error) {
    if (!(error instanceof CrateReleaseError))
      throw error;
    print(`::error::Nothing is merged: ${error.message}`);
    return failureExitCode;
  }
  if (!(await mergeInto({
    merge,
    access,
    base: merge.defaultBranch,
    print,
  }))) {
    print(
      `::error::${merge.crate} ${merge.version} is published, and ${merge.defaultBranch} does not hold its version bump. Merge it by hand: git fetch origin, then on ${merge.defaultBranch}: git merge origin/${merge.branch}; a conflict can only be in version lines and lock files (keep the newer version, then run cargo update --workspace beside each conflicted Cargo.lock), commit and push. The push publishes nothing, because the version is released. Then delete the branch ${merge.branch}.`,
    );
    return failureExitCode;
  }
  await deleteBranchAt({
    access,
    branch: merge.branch,
    commit: merge.releaseCommit,
    print,
  });
  return 0;
}
