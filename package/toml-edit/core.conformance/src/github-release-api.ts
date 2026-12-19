/**
 Request the latest `toml-test` release from GitHub's release API.

 The request authenticates with `GH_TOKEN` or `GITHUB_TOKEN` when either holds
 a non-blank value, and a refusal diagnostic names the status, likely cause,
 and ways to fix it without ever printing the token.

 @module
 */

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

//region Names and bounds

/**
 GitHub API endpoint naming the latest `toml-test` release.
 */
const RELEASE_API_URL = 'https://api.github.com/repos/toml-lang/toml-test/releases/latest';

/**
 Header GitHub's release API requires on anonymous requests.
 */
const GITHUB_API_ACCEPT = 'application/vnd.github+json';

/**
 User agent GitHub requires on anonymous API and asset requests.
 */
export const GITHUB_USER_AGENT = 'monochromatic-toml-edit-conformance';

/**
 Environment variables carrying an optional GitHub token, in preference order.
 The push-checks workflow passes its job token as GH_TOKEN; GITHUB_TOKEN is
 accepted for local runs and other workflows.
 */
const GITHUB_TOKEN_VARIABLES = [
  'GH_TOKEN',
  'GITHUB_TOKEN',
] as const;

/**
 Signal that the environment carries no GitHub token.
 */
const NO_GITHUB_TOKEN: unique symbol = Symbol('no GitHub token in the environment');

/**
 HTTP status GitHub uses for a forbidden request.
 */
const HTTP_FORBIDDEN = 403;

/**
 HTTP status GitHub uses when an authenticated request exceeds a rate limit.
 */
const HTTP_TOO_MANY_REQUESTS = 429;

/**
 First HTTP 5xx status that marks a temporary GitHub server failure.
 */
const HTTP_SERVER_ERROR_FIRST = 500;

/**
 Deadline for one release API or asset request in milliseconds.
 A release asset is about 2.7 MB and mise installed the same asset in 3.6 s
 on 2026-12-17; 60 s leaves room for a slower network without waiting forever.
 */
export const REQUEST_TIMEOUT_MILLISECONDS = 60_000;

//endregion Names and bounds

//region Authentication and refusal diagnostics

/**
 Read the optional GitHub token from the environment.

 @param environment - process environment to search

 @returns trimmed token value, or undefined when absent or blank
 */
function githubTokenOf({
  environment,
}: {
  readonly environment: ForeignBorrowed<NodeJS.ProcessEnv>;
},): string | typeof NO_GITHUB_TOKEN {
  for (const variableName of GITHUB_TOKEN_VARIABLES) {
    /**
     Raw candidate token value for this variable name.
     */
    const raw = environment[variableName];
    if (raw === undefined) continue;
    /**
     Trimmed token value; a blank value counts as absent.
     */
    const value = raw.trim();
    if (value !== '') return value;
  }
  return NO_GITHUB_TOKEN;
}

/**
 Describe a refused release API request with its status, likely cause, and fixes.

 @param status - HTTP status GitHub answered

 @param authenticated - whether the request sent a token

 @returns diagnostic message naming the status, likely cause, and fixes
 */
function releaseApiRefusalOf({
  status,
  authenticated,
}: {
  readonly status: number;
  readonly authenticated: boolean;
},): string {
  /**
   Status rendered for the diagnostic.
   */
  const statusText = String(status,);
  if ((status === HTTP_FORBIDDEN) || (status === HTTP_TOO_MANY_REQUESTS)) {
    if (authenticated) {
      return `toml-test conformance: release API answered ${statusText}: likely a GitHub rate limit or a refused token. Check that GH_TOKEN or GITHUB_TOKEN can read public repositories, wait for the rate limit reset, or use a different token.`;
    }
    return `toml-test conformance: release API answered ${statusText}: likely GitHub's unauthenticated rate limit (60 requests per hour per IP address, shared by the runner). Fix it by providing a token in GH_TOKEN or GITHUB_TOKEN (the push-checks workflow passes github.token), or wait for the rate limit reset.`;
  }
  if (status >= HTTP_SERVER_ERROR_FIRST) {
    return `toml-test conformance: release API answered ${statusText}: likely a temporary GitHub server failure. Fix it by retrying the task later.`;
  }
  return `toml-test conformance: release API answered ${statusText}: likely the toml-lang/toml-test release is missing or the token cannot read it. Check that the release exists, or set GH_TOKEN or GITHUB_TOKEN to a token that can read public repositories.`;
}

//endregion Authentication and refusal diagnostics

//region Request

/**
 Fetch the latest release description from GitHub, authenticating with
 GH_TOKEN or GITHUB_TOKEN when either is set.

 @returns parsed JSON response body

 @throws When the request fails or answers a non-success status

 @example
 ```ts
 const release = await fetchLatestRelease();
 ```
 */
export async function fetchLatestRelease(): Promise<unknown> {
  /**
   Optional GitHub token; never printed or placed in a diagnostic.
   */
  const token = githubTokenOf({ environment: process.env, },);
  /**
   Whether the request carries a token.
   */
  const authenticated = token !== NO_GITHUB_TOKEN;
  /**
   GitHub release API response for the latest release.
   */
  const response = await fetch(
    RELEASE_API_URL,
    {
      headers: {
        accept: GITHUB_API_ACCEPT,
        ...authenticated
          ? { authorization: `Bearer ${token}`, }
          : {},
        'user-agent': GITHUB_USER_AGENT,
      },
      signal: AbortSignal.timeout(REQUEST_TIMEOUT_MILLISECONDS,),
    },
  );
  if (!response.ok)
    throw new Error(releaseApiRefusalOf({
      status: response.status,
      authenticated,
    },),);
  return response.json();
}

//endregion Request
