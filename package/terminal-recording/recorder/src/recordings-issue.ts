/**
 Keeping one GitHub issue current for the weekly recording report.

 A later run updates the open issue owned by this check, opens one when none
 exists, and closes it once every recording matches.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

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
 Default public GitHub API base URL.
 */
export const DEFAULT_GITHUB_API_BASE_URL = 'https://api.github.com';

/**
 One GitHub issue as far as this reporter reads it.
 */
type GitHubIssue = {
  readonly number: number;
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
  /**
   Raw issue title.
   */
  const title = ((typeof value.title) === 'string') ? value.title : '';
  /**
   Raw issue body.
   */
  const body = ((typeof value.body) === 'string') ? value.body : '';
  /**
   Raw issue state.
   */
  const state = ((typeof value.state) === 'string') ? value.state : '';
  return {
    number,
    title,
    body,
    state,
    ...value.pull_request === undefined ? {} : { pull_request: value.pull_request, },
  };
}

/**
 Removes trailing slashes from an API base URL.

 @param url - base URL text

 @returns URL without trailing slashes
 */
function withoutTrailingSlashes(url: string,): string {
  /**
   Index of the last character that is not a slash.
   */
  const lastNonSlash = Array.from(url,)
    .findLastIndex(function notSlash(character,): boolean {
      return character !== '/';
    },);
  return url.slice(
    0,
    lastNonSlash + 1,
  );
}

/**
 Makes one GitHub API request and parses its JSON answer when present.

 @param apiBaseUrl - GitHub API base URL
 
 @param path - API path after the base URL
 
 @param method - HTTP method
 
 @param token - workflow token sent as bearer authorization
 
 @param body - optional JSON request body

 @returns parsed JSON answer, or undefined for an empty answer

 @throws Error when GitHub answers with a non-success status
 */
async function githubRequest({
  apiBaseUrl,
  path,
  method,
  token,
  body,
}: {
  readonly apiBaseUrl: string;
  readonly path: string;
  readonly method: 'GET' | 'POST' | 'PATCH';
  readonly token: string;
  readonly body?: unknown;
},): Promise<unknown> {
  /**
   Response from the GitHub API.
   */
  const response = await fetch(
    `${withoutTrailingSlashes(apiBaseUrl,)}${path}`,
    {
      method,
      headers: {
        Accept: 'application/vnd.github+json',
        Authorization: `Bearer ${token}`,
        'Content-Type': 'application/json',
        'X-GitHub-Api-Version': '2022-11-28',
      },
      ...body === undefined ? {} : { body: JSON.stringify(body,), },
    },
  );
  /**
   Response text read before deciding success.
   */
  const text = await response.text();
  if (!response.ok) {
    throw new Error(
      `GitHub API ${method} ${path} answered ${String(response.status,)}: ${text}`,
    );
  }
  if (text.length === 0)
    return undefined;
  try {
    return JSON.parse(text,);
  }
  catch (error) {
    throw new Error(
      `GitHub API ${method} ${path} returned invalid JSON: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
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
      // oxlint-disable-next-line stylistic/chain-per-line -- two checks read one issue.
      if ((issue.pull_request === undefined)
        && issue.body.includes(README_RECORDINGS_ISSUE_MARKER,))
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

 @throws Error when the GitHub API refuses a request or the options are empty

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
