/**
 GitHub API requests and token identity checks for the weekly recordings issue.

 The check writes only issues authored by the workflow bot. A personal token
 is refused before any issue request so it cannot create an issue the check
 cannot own.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  isUnknownRecord,
} from './unknown-record.ts';

/**
 Default public GitHub API base URL.
 */
export const DEFAULT_GITHUB_API_BASE_URL = 'https://api.github.com';

/**
 Login GitHub assigns to the workflow's own account.
 */
const WORKFLOW_BOT_LOGIN = 'github-actions[bot]';

/**
 Account type GitHub reports for app bots.
 */
const BOT_USER_TYPE = 'Bot';

/**
 One GitHub account as far as this reporter reads it.
 */
export type GitHubUser = {
  readonly login: string;
  readonly type: string;
};

/**
 The workflow account the check treats as its own.
 */
const WORKFLOW_BOT_USER: GitHubUser = {
  login: WORKFLOW_BOT_LOGIN,
  type: BOT_USER_TYPE,
};

/**
 Whether a GitHub account is the workflow's own bot account.

 @param account - account login and type from GitHub

 @returns whether the account is `github-actions[bot]` of type `Bot`

 @example
 ```ts
 isWorkflowBotAccount({ login: 'github-actions[bot]', type: 'Bot' });
 ```
 */
export function isWorkflowBotAccount(account: GitHubUser,): boolean {
  return (account.login === WORKFLOW_BOT_LOGIN)
    && (account.type === BOT_USER_TYPE);
}

/**
 Reads one GitHub account from a JSON-like value.

 @param value - parsed user or issue author value

 @returns login and account type, empty when absent or malformed

 @example
 ```ts
 const user = githubUserFrom({ login: 'github-actions[bot]', type: 'Bot' });
 ```
 */
export function githubUserFrom(value: unknown,): GitHubUser {
  if (!isUnknownRecord(value,))
    return {
      login: '',
      type: '',
    };
  return {
    login: ((typeof value.login) === 'string') ? value.login : '',
    type: ((typeof value.type) === 'string') ? value.type : '',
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

 @example
 ```ts
 const answer = await githubRequest({ apiBaseUrl, path: '/user', method: 'GET', token });
 ```
 */
export async function githubRequest({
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
 Whether a request failed as a GitHub App installation token refusing
 `GET /user`.

 @param error - failure from the account request

 @returns whether GitHub refused the user lookup for an installation token
 */
function isInstallationTokenForbidden(error: unknown,): boolean {
  /**
   Error text to inspect.
   */
  const text = caughtValueText(error,);
  return text.includes('GET /user answered 403',)
    && text.includes('Resource not accessible by integration',);
}

/**
 Reads the account a token belongs to.

 GitHub refuses `GET /user` for a GitHub App installation token such as the
 Actions workflow token. Inside GitHub Actions that refusal names the workflow
 bot; outside it the identity stays unknown and issue writes are refused.

 @param apiBaseUrl - GitHub API base URL
 
 @param token - token sent as bearer authorization

 @returns account login and type

 @throws Error when GitHub refuses the request or the answer has no account
 */
async function authenticatedAccount({
  apiBaseUrl,
  token,
}: {
  readonly apiBaseUrl: string;
  readonly token: string;
},): Promise<GitHubUser> {
  try {
    /**
     Account answer from GitHub.
     */
    const answer = await githubRequest({
      apiBaseUrl,
      path: '/user',
      method: 'GET',
      token,
    },);
    if (!isUnknownRecord(answer,)) {
      throw new Error(
        'GitHub API GET /user did not return an account object',
      );
    }
    return githubUserFrom(answer,);
  }
  catch (error) {
    if (isInstallationTokenForbidden(error,)
      && (process.env
        .GITHUB_ACTIONS
        === 'true')) {
      return WORKFLOW_BOT_USER;
    }
    throw error;
  }
}

/**
 Refuses issue writes unless the token belongs to the workflow bot.

 @param apiBaseUrl - GitHub API base URL
 
 @param token - token sent as bearer authorization

 @throws Error when the token belongs to a person or another account

 @example
 ```ts
 await assertWorkflowBotToken({ apiBaseUrl, token });
 ```
 */
export async function assertWorkflowBotToken({
  apiBaseUrl,
  token,
}: {
  readonly apiBaseUrl: string;
  readonly token: string;
},): Promise<void> {
  /**
   Account the token belongs to.
   */
  const account = await authenticatedAccount({
    apiBaseUrl,
    token,
  },);
  if (isWorkflowBotAccount(account,))
    return;
  throw new Error(
    `refusing to open, update or close any issue: this token belongs to ${account.login || '(unknown login)'} (${account.type || 'unknown type'}), not the workflow bot ${WORKFLOW_BOT_LOGIN} (${BOT_USER_TYPE}); a personal token would create an issue this check cannot own`,
  );
}
