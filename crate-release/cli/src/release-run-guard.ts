/**
 The guard of a publish run against publishing source nobody tested: the run is built from the commit named for the
 release plus the release's version bump, and nothing else.

 A release puts its bump on a branch that starts at the named commit and publishes from that branch, so on such a branch
 the run's commit has to be that bump: the release workflow names it, the branch is the one of the crate and version the
 commit holds, the bump's one parent is on the default branch, the bump changes only what a bump writes, and the branch
 has not moved on. What the default branch holds since the parent is of no concern to the run.

 @module
 */

import {
  gitProgram,
  releaseBranchNamespace,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  branchOfRef,
  rehearsalBranchName,
  releaseBranchName,
} from './release-branch-names.ts';
import {
  holdsCommit,
  readBranchCommit,
  type RefRunner,
  type RepositoryAccess,
} from './release-refs.ts';
import {
  readRepositoryReleaseFiles,
  type RepositoryReleaseFiles,
} from './repository-release-files.ts';
import { commitPaths } from './release-steps.ts';

/**
 What the guard is asked about one run.
 */
export type ReleaseRun = {
  /**
   Absolute path of the checkout.
   */
  readonly root: string;
  /**
   `owner/name` of the repository.
   */
  readonly repo: string;
  /**
   Full name of the reference the run is on.
   */
  readonly ref: string;
  /**
   Commit the run is built from, which every job checks out.
   */
  readonly headCommit: string;
  /**
   Bump commit the dispatch names, empty when it names none.
   */
  readonly releaseCommit: string;
  /**
   Whether the run uploads, attests and releases nothing.
   */
  readonly rehearsal: boolean;
  /**
   Crate the dispatch names.
   */
  readonly crate: string;
  /**
   The crate's directory, absent when the registry lists no such crate.
   */
  readonly entry?: {
    readonly crateDirectory: string;
  };
  /**
   The repository snapshot whose pin files and lock directories a bump writes, read once when absent.
   */
  readonly repositoryFiles?: RepositoryReleaseFiles;
  /**
   Reads the version the crate's manifest holds in the checkout.
   */
  readonly readVersion: () => Promise<string>;
  /**
   Name of the repository's default branch.
   */
  readonly defaultBranch: string;
};

/**
 Run one `git` call in the checkout and return what it printed.

 @param root - absolute path of the checkout

 @param run - runs a program call and reports its status and output

 @param args - arguments after `git`

 @returns standard output of the call

 @throws CrateReleaseError when `git` fails
 */
async function askGit({
  root,
  run,
  args,
}: {
  readonly root: string;
  readonly run: RefRunner;
  readonly args: readonly string[];
}): Promise<string> {
  /**
   How `git` ended.
   */
  const result = await run({
    program: gitProgram,
    args,
    cwd: root,
  });
  if (result.status !== 0)
    throw new CrateReleaseError(
      `git ${args.join(' ')} failed with status ${String(result.status)}: ${result.stderr
        .trim()}`,
    );
  return result.stdout;
}

/**
 Read the one parent of the commit a run is built from.

 @param releaseRun - the run

 @param run - runs a program call

 @returns full object name of the parent

 @throws CrateReleaseError when the commit does not have exactly one
 */
async function onlyParent({
  releaseRun,
  run,
}: {
  readonly releaseRun: ReleaseRun;
  readonly run: RefRunner;
}): Promise<string> {
  /**
   The commit's own name, then its parents' names.
   */
  const [, ...parents] = (await askGit({
    root: releaseRun.root,
    run,
    args: [
      'rev-list',
      '--parents',
      '--max-count=1',
      'HEAD',
    ],
  })).trim()
    .split(' ');
  /**
   The parent, when there is exactly one.
   */
  const [parent] = parents;
  if ((parents.length !== 1) || (parent === undefined))
    throw new CrateReleaseError(
      `A publish from a release branch is built from a bump with exactly one parent, the commit named for the release; ${releaseRun.headCommit} has ${String(parents.length)}.`,
    );
  return parent;
}

/**
 Refuse a commit that changes something a version bump does not write.

 @param releaseRun - the run

 @param entry - the crate's paths

 @param run - runs a program call

 @throws CrateReleaseError naming each other changed file
 */
async function assertOnlyTheBump({
  releaseRun,
  entry,
  run,
}: {
  readonly releaseRun: ReleaseRun;
  readonly entry: Required<ReleaseRun>['entry'];
  readonly run: RefRunner;
}): Promise<void> {
  /**
   The repository snapshot whose pin files and lock directories a bump writes.
   */
  const repositoryFiles = releaseRun.repositoryFiles ?? await readRepositoryReleaseFiles({ root: releaseRun.root });
  /**
   The files a bump of the crate writes.
   */
  const written = new Set(commitPaths({
    crateDirectory: entry.crateDirectory,
    ...repositoryFiles.filesOf({
      crateName: releaseRun.crate,
      crateDirectory: entry.crateDirectory
    }),
  }));
  /**
   The files the commit changes that no bump writes.
   */
  const others = (await askGit({
    root: releaseRun.root,
    run,
    args: [
      'diff',
      '--name-only',
      '--no-renames',
      '-z',
      'HEAD^',
      'HEAD',
    ],
  })).split('\0')
    .filter(function isOtherChange(path) {
      return (path !== '') && (!written.has(path));
    });
  if (others.length > 0)
    throw new CrateReleaseError(
      `${releaseRun.headCommit} changes what a version bump does not write: ${others.join(', ')}. Only the commit named for the release plus its bump is published.`,
    );
}

/**
 Refuse a publish run that is not built from the named commit plus the release's bump.

 A run on any other branch than a release branch publishes what that branch holds, as a push or a hand dispatch always
 has; there only a release commit that is not the run's own is refused.

 @param releaseRun - the run's facts

 @param run - runs a program call and reports its status and output

 @param print - prints one line

 @throws CrateReleaseError naming what stands against the run

 @example
 ```ts
 await verifyReleaseRun({ releaseRun, run, print: console.log });
 ```
 */
export async function verifyReleaseRun({
  releaseRun,
  run,
  print,
}: {
  readonly releaseRun: ReleaseRun;
  readonly run: RefRunner;
  readonly print: (line: string) => void;
}): Promise<void> {
  /**
   The facts of the run this guard reads.
   */
  const {
    ref,
    headCommit,
    releaseCommit,
    rehearsal,
    crate,
    entry,
    defaultBranch,
  } = releaseRun;
  if ((releaseCommit !== '') && (releaseCommit !== headCommit))
    throw new CrateReleaseError(
      `release-commit names ${releaseCommit}, but this run is built from ${headCommit}; nothing is built or published.`,
    );
  /**
   The branch the run is on, when it is on one.
   */
  const branch = branchOfRef(ref);
  if ((!branch.found) || (!branch.value
    .startsWith(releaseBranchNamespace)))
    return;
  if (releaseCommit === '')
    throw new CrateReleaseError(
      `This run is on the release branch ${branch.value}, so it needs release-commit: the bump commit its release run pushed, which that run's log gives as PUSHED <commit>.`,
    );
  if (entry === undefined)
    throw new CrateReleaseError(`This run is on the release branch ${branch.value}, and the registry lists no crate ${JSON.stringify(crate)}.`);
  /**
   The released version the checkout holds.
   */
  const version = await releaseRun.readVersion();
  /**
   The branches a run of this crate and version may publish from: the real one, and in a dry run the dry run's own.
   */
  const branches = [
    releaseBranchName({
      crate,
      version,
    }),
    ...(rehearsal ? [rehearsalBranchName({
      crate,
      version,
    })] : []),
  ];
  if (!branches.includes(branch.value))
    throw new CrateReleaseError(
      `${crate} at ${version} is published from ${branches.join(' or ')}, not from ${branch.value}.`,
    );
  /**
   The commit named for the release.
   */
  const named = await onlyParent({
    releaseRun,
    run,
  });
  await assertOnlyTheBump({
    releaseRun,
    entry,
    run,
  });
  /**
   The repository the two reference questions go to.
   */
  const access: RepositoryAccess = {
    root: releaseRun.root,
    repo: releaseRun.repo,
    run,
  };
  /**
   Where the default branch points now.
   */
  const defaultHead = await readBranchCommit({
    access,
    branch: defaultBranch,
  });
  if (!defaultHead.found)
    throw new CrateReleaseError(defaultHead.reason);
  if (!(await holdsCommit({
    access,
    commit: named,
    head: defaultHead.value,
  }))) {
    if (!rehearsal)
      throw new CrateReleaseError(`${named} is not on ${defaultBranch}, so it was not named as a release names a commit; nothing is built or published.`);
    print(`${defaultBranch} does not hold ${named}: a real release would refuse it, this dry run goes on`);
  }
  /**
   Where the release branch points now.
   */
  const branchHead = await readBranchCommit({
    access,
    branch: branch.value,
  });
  if ((!branchHead.found) || (branchHead.value !== headCommit))
    throw new CrateReleaseError(
      `${branch.value} ${branchHead.found ? `is at ${branchHead.value}` : 'is gone'}, no longer at ${headCommit}, the commit this run is built from: another release took its place. Nothing is built or published.`,
    );
  print(`this run is the named commit ${named} plus the bump ${headCommit}, on ${branch.value}`);
}
