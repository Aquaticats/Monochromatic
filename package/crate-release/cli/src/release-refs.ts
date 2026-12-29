/**
 The calls a release makes about branches, tags and commits of the repository through `gh api`, each taking the runner
 as an argument, so a test answers them.

 An answer that says a reference does not exist is told apart from a call that failed: a rate limit or an outage must
 never read as "nothing is there".

 @module
 */

import {
  gotNoAnswer,
} from './ask-github-within-its-rate-limit.ts';
import {
  buildBranchHeadArguments,
  buildCompareArguments,
  movedForward,
  parseBranchComparison,
  parseBranchHead,
} from './branch-api.ts';
import {
  branchRefPrefix,
  ghProgram,
  notFoundAnswer,
  refAlreadyExistsAnswer,
  refMissingOnDeleteAnswer,
  refusedByRoleAnswer,
} from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  type Lookup,
  missingValue,
} from './lookup.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import {
  parseBranchName,
  parseRepository,
} from './validate.ts';

/**
 Runs one program call to completion and reports how it ended.
 */
export type RefRunner = (call: ProgramCall) => Promise<ProgramResult>;

/**
 Which repository the calls ask about, from which directory, and how they are run.
 */
export type RepositoryAccess = {
  /**
   Absolute directory the calls run in.
   */
  readonly root: string;
  /**
   `owner/name` of the repository.
   */
  readonly repo: string;
  readonly run: RefRunner;
};

/**
 One branch of the repository and the commit it points to.
 */
export type BranchAt = {
  readonly branch: string;
  readonly commit: string;
};

/**
 Run one `gh` call.

 @param access - repository, directory and runner

 @param args - arguments after `gh`

 @returns how the call ended
 */
async function ask({
  access,
  args,
}: {
  readonly access: RepositoryAccess;
  readonly args: readonly string[];
}): Promise<ProgramResult> {
  return await access.run({
    program: ghProgram,
    args,
    cwd: access.root,
  });
}

/**
 Tell whether a failed call failed because the reference it asked about does not exist.

 @param result - finished call

 @returns true when GitHub answered that nothing is there
 */
function saysNotFound(result: ProgramResult): boolean {
  return `${result.stdout}${result.stderr}`.includes(notFoundAnswer);
}

/**
 What `gh` said about a call that failed.

 @param result - finished call

 @returns its error text, or its exit status when it printed none
 */
function failureOf(result: ProgramResult): string {
  /**
   The error text without its trailing line break.
   */
  const why = result.stderr
    .trim();
  return why === '' ? `gh exited with status ${String(result.status)}` : why;
}

/**
 The `repos/<owner>/<name>` start of a REST path.

 @param repo - `owner/name`

 @returns the path start

 @throws CrateReleaseError when the repository is malformed
 */
function repositoryPath(repo: string): string {
  return `repos/${
    parseRepository({
      option: 'the repository',
      value: repo,
    })
  }`;
}

/**
 Read the commit a branch points to.

 @param access - repository, directory and runner

 @param branch - branch name

 @returns the commit, or a miss when no such branch exists

 @throws CrateReleaseError when GitHub cannot be asked, or answers something that names no commit

 @example
 ```ts
 await readBranchCommit({ access, branch: 'release/a-1.0.0' });
 ```
 */
export async function readBranchCommit({
  access,
  branch,
}: {
  readonly access: RepositoryAccess;
  readonly branch: string;
}): Promise<Lookup<string>> {
  /**
   How the lookup ended.
   */
  const result = await ask({
    access,
    args: buildBranchHeadArguments({
      repo: access.repo,
      branch,
    }),
  });
  if (result.status !== 0) {
    if (saysNotFound(result))
      return missingValue(`${access.repo} has no branch ${branch}.`);
    throw new CrateReleaseError(`The branch ${branch} of ${access.repo} could not be read: ${failureOf(result)}`);
  }
  /**
   The commit the answer names.
   */
  const head = parseBranchHead(result.stdout);
  if (!head.found)
    throw new CrateReleaseError(`The branch ${branch} of ${access.repo} could not be read: ${head.reason}`);
  return head;
}

/**
 Read what a tag points to. A release made by `gh release create` has a tag that points straight at its commit.

 @param access - repository, directory and runner

 @param tag - tag name

 @returns the object name the tag points to, or a miss when there is no such tag

 @throws CrateReleaseError when GitHub cannot be asked, or answers something that cannot be read

 @example
 ```ts
 await readTagCommit({ access, tag: 'a-v1.0.0' });
 ```
 */
export async function readTagCommit({
  access,
  tag,
}: {
  readonly access: RepositoryAccess;
  readonly tag: string;
}): Promise<Lookup<string>> {
  /**
   How the lookup ended.
   */
  const result = await ask({
    access,
    args: [
      'api',
      `${repositoryPath(access.repo)}/git/ref/tags/${tag}`,
    ],
  });
  if (result.status !== 0) {
    if (saysNotFound(result))
      return missingValue(`${access.repo} has no tag ${tag}.`);
    throw new CrateReleaseError(`Whether the tag ${tag} exists could not be read from ${access.repo}: ${failureOf(result)}`);
  }
  /**
   The object name the answer gives.
   */
  const target = parseBranchHead(result.stdout);
  if (!target.found)
    throw new CrateReleaseError(`The tag ${tag} of ${access.repo} could not be read: ${target.reason}`);
  return target;
}

/**
 Tell whether a tag exists.

 @param access - repository, directory and runner

 @param tag - tag name

 @returns true when it does

 @throws CrateReleaseError when GitHub cannot be asked

 @example
 ```ts
 await tagExists({ access, tag: 'a-v1.0.0' });
 ```
 */
export async function tagExists({
  access,
  tag,
}: {
  readonly access: RepositoryAccess;
  readonly tag: string;
}): Promise<boolean> {
  /**
   Where the tag points, when it exists.
   */
  const target = await readTagCommit({
    access,
    tag,
  });
  return target.found;
}

/**
 Make a branch at a commit.

 A branch another caller made at the same commit meanwhile counts as made. GitHub refuses the token of a workflow job a
 new branch at some commits whose files under `.github/workflows` differ from those of the default branch, so its
 refusal by role says who can make it.

 @param access - repository, directory and runner

 @param branch - branch to make

 @param commit - full object name it has to start at

 @throws CrateReleaseError when the branch is not at the commit afterwards

 @example
 ```ts
 await createBranch({ access, branch: 'release/a-1.0.0', commit });
 ```
 */
export async function createBranch({
  access,
  branch,
  commit,
}: {
  readonly access: RepositoryAccess;
  readonly branch: string;
  readonly commit: string;
}): Promise<void> {
  parseBranchName({
    option: 'the branch',
    value: branch,
  });
  /**
   How the creation ended.
   */
  const result = await ask({
    access,
    args: [
      'api',
      `${repositoryPath(access.repo)}/git/refs`,
      '--method=POST',
      `--raw-field=ref=${branchRefPrefix}${branch}`,
      `--raw-field=sha=${commit}`,
    ],
  });
  if (result.status === 0)
    return;
  /**
   What GitHub answered, on both streams.
   */
  const said = `${result.stdout}${result.stderr}`;
  if (said.includes(refAlreadyExistsAnswer)) {
    /**
     Where the branch that was there already points.
     */
    const existing = await readBranchCommit({
      access,
      branch,
    });
    if (existing.found && (existing.value === commit))
      return;
  }
  if (said.includes(refusedByRoleAnswer))
    throw new CrateReleaseError(
      `GitHub refused to make the branch ${branch} at ${commit}: ${failureOf(result)}. The token of a workflow job is refused a branch at some commits whose files under .github/workflows differ from the default branch's. Start the release with the dispatch command on your machine, which makes the branch with your own token.`,
    );
  if (gotNoAnswer(result))
    throw new CrateReleaseError(`GitHub gave no answer to the request that makes branch ${branch} at ${commit} (${failureOf(result)}), so whether the branch was made is unknown: check with: gh api repos/${access.repo}/git/ref/heads/${branch}`);
  throw new CrateReleaseError(`The branch ${branch} could not be made at ${commit}: ${failureOf(result)}`);
}

/**
 Delete a branch. A branch that is gone already counts as deleted.

 @param access - repository, directory and runner

 @param branch - branch to delete

 @throws CrateReleaseError when GitHub refuses

 @example
 ```ts
 await deleteBranch({ access, branch: 'release/a-1.0.0' });
 ```
 */
export async function deleteBranch({
  access,
  branch,
}: {
  readonly access: RepositoryAccess;
  readonly branch: string;
}): Promise<void> {
  parseBranchName({
    option: 'the branch',
    value: branch,
  });
  /**
   How the deletion ended.
   */
  const result = await ask({
    access,
    args: [
      'api',
      `${repositoryPath(access.repo)}/git/refs/heads/${branch}`,
      '--method=DELETE',
    ],
  });
  if ((result.status !== 0)
    && (!saysNotFound(result))
    && (!`${result.stdout}${result.stderr}`.includes(refMissingOnDeleteAnswer))) {
    if (gotNoAnswer(result))
      throw new CrateReleaseError(`GitHub gave no answer to the request that deletes branch ${branch} (${failureOf(result)}), so whether the branch was deleted is unknown: check with: gh api repos/${access.repo}/git/ref/heads/${branch}`);
    throw new CrateReleaseError(`The branch ${branch} could not be deleted: ${failureOf(result)}`);
  }
}

/**
 List the branches whose names start with a text.

 @param access - repository, directory and runner

 @param prefix - start of the branch names

 @returns each such branch with the commit it points to

 @throws CrateReleaseError when GitHub cannot be asked or answers no list

 @example
 ```ts
 await listBranches({ access, prefix: 'release/a-' });
 ```
 */
export async function listBranches({
  access,
  prefix,
}: {
  readonly access: RepositoryAccess;
  readonly prefix: string;
}): Promise<readonly BranchAt[]> {
  parseBranchName({
    option: 'the start of the branch names',
    value: prefix,
  });
  /**
   How the listing ended.
   */
  const result = await ask({
    access,
    args: [
      'api',
      `${repositoryPath(access.repo)}/git/matching-refs/heads/${prefix}`,
    ],
  });
  if (result.status !== 0)
    throw new CrateReleaseError(`The branches that start with ${prefix} could not be listed: ${failureOf(result)}`);
  /**
   Parsed answer.
   */
  const answer = parseJson(result.stdout);
  if ((!answer.found) || (!Array.isArray(answer.value)))
    throw new CrateReleaseError(`The listing of the branches that start with ${prefix} is no list.`);
  return (answer.value as readonly unknown[]).flatMap(function branchOf(entry): BranchAt[] {
    if ((!isRecord(entry))
      || ((typeof entry.ref) !== 'string')
      || (!isRecord(entry.object)))
      return [];
    /**
     The commit the branch points to.
     */
    const { sha } = entry.object;
    if ((typeof sha) !== 'string')
      return [];
    return [{
      branch: (entry.ref as string).slice(branchRefPrefix.length),
      commit: sha as string,
    }];
  });
}

/**
 Tell whether one commit holds another: whether the later one is the earlier one or comes after it.

 @param access - repository, directory and runner

 @param commit - commit looked for

 @param head - commit whose history is searched

 @returns true when `head` holds `commit`

 @throws CrateReleaseError when GitHub cannot compare the two

 @example
 ```ts
 await holdsCommit({ access, commit, head });
 ```
 */
export async function holdsCommit({
  access,
  commit,
  head,
}: {
  readonly access: RepositoryAccess;
  readonly commit: string;
  readonly head: string;
}): Promise<boolean> {
  /**
   How the comparison ended.
   */
  const result = await ask({
    access,
    args: buildCompareArguments({
      repo: access.repo,
      base: commit,
      head,
    }),
  });
  if (result.status !== 0)
    throw new CrateReleaseError(`${commit}...${head} cannot be compared: ${failureOf(result)}`);
  /**
   The comparison, or why it cannot be read.
   */
  const comparison = parseBranchComparison(result.stdout);
  if (!comparison.found)
    throw new CrateReleaseError(`${commit}...${head} cannot be compared: ${comparison.reason}`);
  return movedForward(comparison.value);
}
