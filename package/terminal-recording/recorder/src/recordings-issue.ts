/**
 Keeping one GitHub issue current for the weekly recording report.

 A later run updates the open issue owned by this check, opens one when none
 exists, and closes it once every recording matches. Only an issue written by
 the workflow bot with the exact title and the marker as its first body line is
 owned; every other issue is read-only to this reporter.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  assertWorkflowBotToken,
  DEFAULT_GITHUB_API_BASE_URL,
  githubRequest,
  githubUserFrom,
  isWorkflowBotAccount,
  type GitHubUser,
} from './recordings-issue-api.ts';
import {
  README_RECORDINGS_ISSUE_MARKER,
  README_RECORDINGS_ISSUE_TITLE,
  renderRecordingsIssueBody,
} from './recordings-issue-body.ts';
import type {
  ReplayReport,
} from './recordings-replay.ts';
import {
  isUnknownRecord,
} from './unknown-record.ts';

/**
 One GitHub issue as far as this reporter reads it.
 */
type GitHubIssue = {
  readonly number: number;
  readonly user: GitHubUser;
  readonly title: string;
  readonly body: string;
  readonly state: string;
  readonly pull_request?: unknown;
};

/**
 Sentinel returned when a JSON value is not a GitHub issue this reporter reads.
 */
const NOT_AN_ISSUE: unique symbol = Symbol(
  'value is not a GitHub issue this reporter reads',
);

/**
 Action taken on the weekly issue.
 */
export type RecordingsIssueUpdate = {
  readonly action: 'opened' | 'updated' | 'closed' | 'none';
  readonly issueNumber?: number;
};

/**
 Options for {@link updateRecordingsIssue}.
 */
export type UpdateRecordingsIssueOptions = {
  readonly report: ReplayReport;
  readonly repository: string;
  readonly token: string;
  readonly apiBaseUrl?: string;
};

/**
 Reads one GitHub issue object from a JSON value.

 @param value - parsed issue JSON

 @returns checked issue, or {@link NOT_AN_ISSUE} when the fields this reporter needs are missing
 */
function issueFrom(value: unknown,): GitHubIssue | typeof NOT_AN_ISSUE {
  if (!isUnknownRecord(value,))
    return NOT_AN_ISSUE;
  /**
   Raw issue number.
   */
  const { number, } = value;
  if ((typeof number) !== 'number')
    return NOT_AN_ISSUE;
  return {
    number,
    user: githubUserFrom(value.user,),
    title: ((typeof value.title) === 'string') ? value.title : '',
    body: ((typeof value.body) === 'string') ? value.body : '',
    state: ((typeof value.state) === 'string') ? value.state : '',
    ...value.pull_request === undefined ? {} : { pull_request: value.pull_request, },
  };
}

/**
 First line of an issue body without its trailing carriage return when present.

 @param body - issue body text

 @returns first line text
 */
function firstBodyLine(body: string,): string {
  /**
   Position of the first line break.
   */
  const newlineAt = body.indexOf('\n',);
  /**
   First line with any line break removed.
   */
  const line = newlineAt === (-1) ? body : body.slice(
    0,
    newlineAt,
  );
  return line.endsWith('\r',) ? line.slice(
    0,
    (-1),
  ) : line;
}

/**
 Whether an issue belongs to this check.

 Only an issue written by the workflow bot with the check's exact title and
 the marker as its first body line is owned.

 @param issue - issue read from GitHub

 @returns whether the check may write to this issue
 */
function isOwnedIssue(issue: GitHubIssue,): boolean {
  if ((issue.pull_request !== undefined)
    || (issue.title !== README_RECORDINGS_ISSUE_TITLE)
    || (!isWorkflowBotAccount(issue.user,))) {
    return false;
  }
  return firstBodyLine(issue.body,) === README_RECORDINGS_ISSUE_MARKER;
}

/**
 Finds open issues owned by this check.

 @param apiBaseUrl - GitHub API base URL

 @param repository - repository in owner/name form

 @param token - workflow token

 @returns owned open issues in listing order
 */
async function openOwnedIssues({
  apiBaseUrl,
  repository,
  token,
}: {
  readonly apiBaseUrl: string;
  readonly repository: string;
  readonly token: string;
},): Promise<readonly GitHubIssue[]> {
  /**
   Owned open issues collected across pages.
   */
  const owned: GitHubIssue[] = [];
  for (let page = 1;; page += 1) {
    /**
     Raw issues page from the GitHub API.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- pages are fetched until the listing ends.
    const answer = await githubRequest({
      apiBaseUrl,
      path: `/repos/${repository}/issues?state=open&per_page=100&page=${String(page,)}`,
      method: 'GET',
      token,
    },);
    if (!Array.isArray(answer,))
      throw new Error('GitHub issue listing was not an array',);
    /**
     Valid issue entries on this page.
     */
    const pageIssues = answer.map(issueFrom,)
      .filter(function present(issue,): issue is GitHubIssue {
        return issue !== NOT_AN_ISSUE;
      },);
    for (const issue of pageIssues) {
      if (isOwnedIssue(issue,))
        owned.push(issue,);
    }
    if (answer.length < 100)
      break;
  }
  return owned;
}

/**
 Updates or closes the one weekly recordings issue.

 @param report - weekly recording check report

 @param repository - repository in owner/name form

 @param token - workflow token

 @param apiBaseUrl - GitHub API base URL

 @returns which action was taken and the issue number when one was touched

 @throws Error when the token is not the workflow bot's, the GitHub API
   refuses a request, or the options are empty

 @example
 ```ts
 const update = await updateRecordingsIssue({
   report,
   repository: 'owner/repo',
   token: process.env.GITHUB_TOKEN ?? '',
 });
 ```
 */
export async function updateRecordingsIssue({
  report,
  repository,
  token,
  apiBaseUrl = DEFAULT_GITHUB_API_BASE_URL,
}: UpdateRecordingsIssueOptions,): Promise<RecordingsIssueUpdate> {
  if (token.length === 0)
    throw new Error('GITHUB_TOKEN is required to update the recordings issue',);
  if (repository.length === 0) {
    throw new Error(
      'GITHUB_REPOSITORY is required to update the recordings issue',
    );
  }
  await assertWorkflowBotToken({
    apiBaseUrl,
    token,
  },);
  /**
   Open issues owned by this check.
   */
  const openIssues = await openOwnedIssues({
    apiBaseUrl,
    repository,
    token,
  },);
  /**
   Issue body for this report.
   */
  const body = renderRecordingsIssueBody(report,);
  /**
   Whether any recording failed to match.
   */
  const hasProblems = report.results
    .some(function notMatched(result,): boolean {
      return result.kind !== 'match';
    },);
  if (hasProblems) {
    if (openIssues.length === 0) {
      /**
       Created issue answer.
       */
      const created = await githubRequest({
        apiBaseUrl,
        path: `/repos/${repository}/issues`,
        method: 'POST',
        token,
        body: {
          title: README_RECORDINGS_ISSUE_TITLE,
          body,
        },
      },);
      /**
       Checked created issue.
       */
      const issue = issueFrom(created,);
      if (issue === NOT_AN_ISSUE)
        throw new Error('GitHub issue creation answer held no issue number',);
      return {
        action: 'opened',
        issueNumber: issue.number,
      };
    }
    /**
     First open issue updated with the new report.
     */
    const [primary,] = openIssues;
    if (primary === undefined)
      throw new Error('the open issue listing held no primary issue',);
    await githubRequest({
      apiBaseUrl,
      path: `/repos/${repository}/issues/${String(primary.number,)}`,
      method: 'PATCH',
      token,
      body: {
        title: README_RECORDINGS_ISSUE_TITLE,
        body,
      },
    },);
    for (const duplicate of openIssues.slice(1,)) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- duplicate issues are closed one at a time.
      await githubRequest({
        apiBaseUrl,
        path: `/repos/${repository}/issues/${String(duplicate.number,)}`,
        method: 'PATCH',
        token,
        body: {
          state: 'closed',
          body,
        },
      },);
    }
    return {
      action: 'updated',
      issueNumber: primary.number,
    };
  }
  if (openIssues.length === 0)
    return { action: 'none', };
  for (const issue of openIssues) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- owned open issues are closed one at a time.
    await githubRequest({
      apiBaseUrl,
      path: `/repos/${repository}/issues/${String(issue.number,)}`,
      method: 'PATCH',
      token,
      body: {
        state: 'closed',
        body,
      },
    },);
  }
  /**
   First issue closed with the all-matching report.
   */
  const [closed,] = openIssues;
  if (closed === undefined)
    throw new Error('the open issue listing held no issue to close',);
  return {
    action: 'closed',
    issueNumber: closed.number,
  };
}
