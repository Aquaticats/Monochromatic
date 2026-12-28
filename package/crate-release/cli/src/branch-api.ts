import { comparisonStatuses } from './constants.ts';
import { isObjectName } from './commit-request.ts';
import { CrateReleaseError } from './error.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import {
  parseBranchName,
  parseRepository,
  parseRepositoryPath,
} from './validate.ts';

/**
 Commits asked for in one page of the commits endpoint.
 */
export const commitsAskedPerRequest = 100;

/**
 How one commit stands to another.
 */
export type BranchComparison = {
  /**
   The status the compare endpoint reported: `ahead`, `behind`, `diverged` or `identical`.
   */
  readonly status: string;
};

/**
 Check that a text is a full object name, for a request that cannot name a short one.

 @param option - what the text is, for the message

 @param value - text under test

 @returns the value unchanged

 @throws CrateReleaseError when the value is not a full lower-case object name

 @example
 ```ts
 assertObjectName({ option: 'the base', value: 'a'.repeat(40) });
 ```
 */
function assertObjectName({
  option,
  value,
}: {
  readonly option: string;
  readonly value: string;
}): string {
  if (!isObjectName(value))
    throw new CrateReleaseError(`${option} must be a full lower-case object name, got ${JSON.stringify(value)}.`);
  return value;
}

/**
 Arguments of `gh api` that read the commit a branch points to.

 @param repo - `owner/name` of the repository

 @param branch - branch name

 @returns the arguments after `gh`; the answer is JSON

 @throws CrateReleaseError when the repository or the branch is malformed

 @example
 ```ts
 buildBranchHeadArguments({ repo: 'o/r', branch: 'main' });
 ```
 */
export function buildBranchHeadArguments({
  repo,
  branch,
}: {
  readonly repo: string;
  readonly branch: string;
}): readonly string[] {
  parseRepository({
    option: '--repo',
    value: repo
  });
  parseBranchName({
    option: '--branch',
    value: branch
  });
  return [
    'api',
    `repos/${repo}/git/ref/heads/${branch}`,
  ];
}

/**
 Read the commit a branch points to from the answer of the reference endpoint.

 @param body - JSON text printed by `gh api repos/<repo>/git/ref/heads/<branch>`

 @returns the full object name of the commit, or a miss when the answer is not JSON or names no commit

 @example
 ```ts
 parseBranchHead('{"object":{"type":"commit","sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}}');
 ```
 */
export function parseBranchHead(body: string): Lookup<string> {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if (!answer.found)
    return answer;
  /**
   The object the reference points to.
   */
  const target: unknown = isRecord(answer.value) ? answer.value
    .object : undefined;
  if ((!isRecord(target)) || (target.type !== 'commit')
    || ((typeof target.sha) !== 'string')
    || (!isObjectName(target.sha as string)))
    return missingValue('The reference answer names no commit.');
  return foundValue(target.sha as string);
}

/**
 Arguments of `gh api` that compare two commits.

 @param repo - `owner/name` of the repository

 @param base - full object name of the earlier commit

 @param head - full object name of the later commit

 @returns the arguments after `gh`; the answer is JSON

 @throws CrateReleaseError when the repository is malformed or a commit is not a full object name

 @example
 ```ts
 buildCompareArguments({ repo: 'o/r', base: 'a'.repeat(40), head: 'b'.repeat(40) });
 ```
 */
export function buildCompareArguments({
  repo,
  base,
  head,
}: {
  readonly repo: string;
  readonly base: string;
  readonly head: string;
}): readonly string[] {
  parseRepository({
    option: '--repo',
    value: repo
  });
  return [
    'api',
    `repos/${repo}/compare/${assertObjectName({
      option: 'the base',
      value: base
    })}...${assertObjectName({
      option: 'the head',
      value: head
    })}`,
  ];
}

/**
 Read a comparison from the answer of the compare endpoint.

 @param body - JSON text printed by `gh api repos/<repo>/compare/<base>...<head>`

 @returns the status, or a miss when the answer lacks it

 @example
 ```ts
 parseBranchComparison('{"status":"ahead"}');
 ```
 */
export function parseBranchComparison(body: string): Lookup<BranchComparison> {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if (!answer.found)
    return answer;
  if ((!isRecord(answer.value)) || ((typeof answer.value
    .status) !== 'string'))
    return missingValue('The compare answer lacks its status.');
  return foundValue({
    status: answer.value
      .status as string,
  });
}

/**
 Tell whether a comparison shows that the later commit holds the earlier one.

 @param comparison - the comparison

 @returns true when the head is ahead of the base or is the base, false when it is behind it or diverged from it

 @example
 ```ts
 movedForward({ status: 'ahead' });
 ```
 */
export function movedForward(comparison: BranchComparison): boolean {
  return (comparison.status === comparisonStatuses.ahead) || (comparison.status === comparisonStatuses.identical);
}

/**
 Arguments of `gh api` that list commits touching one path since a time, one page.

 GitHub documents pagination and that `since` filters by last update time within 1970 to 2099.

 @param repo - `owner/name` of the repository

 @param sha - full object name to start listing from

 @param path - repository-relative path

 @param since - ISO 8601 time

 @param page - page number from one

 @returns the arguments after `gh`

 @example
 ```ts
 buildPathCommitsArguments({ repo: 'o/r', sha: 'a'.repeat(40), path: 'package/a', since: '2026-12-01T00:00:00Z', page: 1 });
 ```
 */
export function buildPathCommitsArguments({
  repo,
  sha,
  path,
  since,
  page,
}: {
  readonly repo: string;
  readonly sha: string;
  readonly path: string;
  readonly since: string;
  readonly page: number;
}): readonly string[] {
  if (Number.isNaN(Date.parse(since)))
    throw new CrateReleaseError(`The commits since time must be an ISO 8601 time, got ${JSON.stringify(since)}.`);
  return [
    'api',
    `repos/${
      parseRepository({
        option: '--repo',
        value: repo,
      })
    }/commits?sha=${
      assertObjectName({
        option: 'the commit',
        value: sha,
      })
    }&path=${
      encodeURIComponent(parseRepositoryPath({
        option: 'the path',
        value: path,
      }))
    }&since=${encodeURIComponent(since)}&per_page=${String(commitsAskedPerRequest)}&page=${String(page)}`,
  ];
}

/**
 Read how many commits one page lists.

 @param body - JSON text of the commits answer

 @returns the count, or a miss when the answer is no list

 @example
 ```ts
 parseCommitsPage('[]');
 ```
 */
export function parseCommitsPage(body: string): Lookup<number> {
  /**
   Parsed answer.
   */
  const answer = parseJson(body);
  if (!answer.found)
    return answer;
  if (!Array.isArray(answer.value))
    return missingValue('The commits answer is no list.');
  /**
   The listed commits.
   */
  const { value } = answer;
  /**
   Number of commits in the page.
   */
  const { length: count } = value;
  return foundValue(count);
}
