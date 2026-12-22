/**
 Tests for the weekly issue report: hostile recording text in the rendered
 body, and opening, updating and closing the issue against a stand-in GitHub
 API.
 */

import {
  spawn,
} from 'node:child_process';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  README_RECORDINGS_ISSUE_MARKER,
  README_RECORDINGS_ISSUE_TITLE,
  README_RECORDING_ISSUE_TEXT_LIMIT,
  renderRecordingsIssueBody,
  updateRecordingsIssue,
  type ContainerRequirementKind,
  type RecordingReplayResult,
  type ReplayReport,
} from '../dist/final/node/index.mjs';

/**
 One GitHub account as the stand-in reports it.
 */
type StandInUser = {
  readonly login: string;
  readonly type: string;
};

/**
 The workflow bot account used by stand-in responses by default.
 */
const WORKFLOW_BOT_USER: StandInUser = {
  login: 'github-actions[bot]',
  type: 'Bot',
};

/**
 One issue stored by the GitHub API stand-in.
 */
type StandInIssue = {
  readonly number: number;
  readonly user: StandInUser;
  title: string;
  body: string;
  state: 'open' | 'closed';
  readonly pull_request?: unknown;
};

/**
 Behaviour choices for the GitHub API stand-in.
 */
type StandInOptions = {
  readonly viewer?: StandInUser;
  readonly refuseUserStatus?: number;
  readonly refuseUserMessage?: string;
};

/**
 Marks this test process as a GitHub Actions job and restores it after.

 @returns async disposable restoring the variable
 */
function githubActionsScope(): AsyncDisposable {
  /**
   Previous GITHUB_ACTIONS value.
   */
  const previous = process.env.GITHUB_ACTIONS;
  process.env.GITHUB_ACTIONS = 'true';
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      if (previous === undefined)
        delete process.env.GITHUB_ACTIONS;
      else
        process.env.GITHUB_ACTIONS = previous;
    },
  };
}

/**
 Captures the failure text of one async action.

 @param action - action that may throw

 @returns error text, or empty text when the action succeeded
 */
async function failureOf(action: () => Promise<unknown>,): Promise<string> {
  try {
    await action();
    return '';
  }
  catch (error) {
    return caughtValueText(error,);
  }
}

/**
 Runs the built CLI and captures its result.

 @param options - fixture folder, arguments and child environment

 @returns exit status and both streams
 */
async function runCli({
  cwd,
  args,
  env,
}: {
  readonly cwd: string;
  readonly args: readonly string[];
  readonly env: NodeJS.ProcessEnv;
},): Promise<{
  readonly code: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   Path of the built CLI entry.
   */
  const cliPath = join(
    import.meta.dirname,
    '..',
    'dist',
    'final',
    'node',
    'cli.mjs',
  );
  /**
   Spawned CLI child.
   */
  const child = spawn(
    process.execPath,
    [
      cliPath,
      ...args,
    ],
    {
      cwd,
      env,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Output chunks from the CLI.
   */
  const stdout: string[] = [];
  /**
   Error chunks from the CLI.
   */
  const stderr: string[] = [];
  child.stdout.setEncoding('utf8',);
  child.stderr.setEncoding('utf8',);
  child.stdout.on(
    'data',
    function onStdout(chunk: string,): void {
      stdout.push(chunk,);
    },
  );
  child.stderr.on(
    'data',
    function onStderr(chunk: string,): void {
      stderr.push(chunk,);
    },
  );
  /**
   Exit status of the CLI child.
   */
  const code = await new Promise<number>(function waitForClose(resolve, reject,) {
    child.once('error', reject,);
    child.once(
      'close',
      function onClose(status,): void {
        resolve(status ?? 1,);
      },
    );
  },);
  return {
    code,
    stdout: stdout.join('',),
    stderr: stderr.join('',),
  };
}

/**
 One HTTP request received by the GitHub API stand-in.
 */
type StandInRequest = {
  readonly method: string;
  readonly path: string;
  readonly headers: {
    readonly authorization: string;
    readonly accept: string;
    readonly apiVersion: string;
  };
  readonly body: unknown;
};

/**
 GitHub API stand-in and its stored issues.
 */
type GitHubStandIn = {
  readonly apiBaseUrl: string;
  readonly issues: StandInIssue[];
  readonly requests: StandInRequest[];
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Whether a value is a JSON-like record.

 @param value - value to check

 @returns whether value is a non-array object
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reads one request body as text.

 @param request - incoming request

 @returns request body text
 */
function readRequestBody(request: IncomingMessage,): Promise<string> {
  /**
   Deferred body text.
   */
  const result = Promise.withResolvers<string>();
  /**
   Body chunks in arrival order.
   */
  const chunks: string[] = [];
  request.setEncoding('utf8',);
  request.on(
    'data',
    function onData(chunk: string,): void {
      chunks.push(chunk,);
    },
  );
  request.on(
    'end',
    function onEnd(): void {
      result.resolve(chunks.join('',),);
    },
  );
  request.on(
    'error',
    function onError(error): void {
      result.reject(error,);
    },
  );
  return result.promise;
}

/**
 Writes a JSON response.

 @param response - server response

 @param status - HTTP status code

 @param payload - JSON value to send
 */
function sendJson(
  response: ServerResponse,
  status: number,
  payload: unknown,
): void {
  response.writeHead(
    status,
    { 'Content-Type': 'application/json', },
  );
  response.end(JSON.stringify(payload,),);
}

/**
 Starts a local HTTP server that answers as a small GitHub issues API.

 @param initialIssues - issues present before the test starts
 @param options - viewer identity and refusal behaviour

 @returns stand-in URL, requests and stored issues
 */
async function startGitHubStandIn(
  initialIssues: readonly StandInIssue[],
  options: StandInOptions = {},
): Promise<GitHubStandIn> {
  /**
   Account the stand-in reports for the authenticated token.
   */
  const viewer = options.viewer ?? WORKFLOW_BOT_USER;
  /**
   Issues stored by this stand-in, mutated by later requests.
   */
  const issues: StandInIssue[] = initialIssues.map(function copy(issue,): StandInIssue {
    return { ...issue, };
  },);
  /**
   Requests received by this stand-in.
   */
  const requests: StandInRequest[] = [];
  /**
   Mutable counters and issues held by this stand-in.
   */
  const state = {
    nextIssueNumber: initialIssues.reduce(function afterMax(
      next,
      issue,
    ): number {
      return Math.max(
        next,
        issue.number + 1,
      );
    }, 1,),
  };
  /**
   Answers one request as the stand-in GitHub API.

   @param request - incoming request
   @param response - server response
   */
  async function answer(
    request: IncomingMessage,
    response: ServerResponse,
  ): Promise<void> {
    /**
     Parsed request URL.
     */
    const url = new URL(
      request.url ?? '/',
      'http://127.0.0.1',
    );
    /**
     Request body text.
     */
    const text = await readRequestBody(request,);
    /**
     Parsed JSON request body.
     */
    const body: unknown = text.length === 0 ? undefined : JSON.parse(text,);
    /**
     Request method.
     */
    const method = request.method ?? 'GET';
    /**
     Raw API version header value.
     */
    const apiVersionHeader = request.headers['x-github-api-version'];
    requests.push({
      method,
      path: `${url.pathname}${url.search}`,
      headers: {
        authorization: request.headers.authorization ?? '',
        accept: request.headers.accept ?? '',
        apiVersion: ((typeof apiVersionHeader) === 'string') ? apiVersionHeader : '',
      },
      body,
    },);
    if ((method === 'GET')
      && (url.pathname === '/user')) {
      if (options.refuseUserStatus !== undefined) {
        sendJson(
          response,
          options.refuseUserStatus,
          { message: options.refuseUserMessage ?? 'request refused', },
        );
        return;
      }
      sendJson(
        response,
        200,
        viewer,
      );
      return;
    }
    if ((method === 'GET')
      && (url.pathname === '/repos/owner/repo/issues')) {
      sendJson(
        response,
        200,
        issues.filter(function isOpen(issue,): boolean {
          return issue.state === 'open';
        },),
      );
      return;
    }
    if ((method === 'POST')
      && (url.pathname === '/repos/owner/repo/issues')) {
      /**
       Request body fields for the created issue.
       */
      const fields = isRecord(body,) ? body : {};
      /**
       Newly created issue.
       */
      const issue: StandInIssue = {
        number: state.nextIssueNumber,
        user: viewer,
        title: ((typeof fields.title) === 'string') ? fields.title : '',
        body: ((typeof fields.body) === 'string') ? fields.body : '',
        state: 'open',
      };
      state.nextIssueNumber += 1;
      issues.push(issue,);
      sendJson(
        response,
        201,
        issue,
      );
      return;
    }
    /**
     Path segments of a request such as /repos/owner/repo/issues/42.
     */
    const segments = url.pathname.split('/',);
    if ((method === 'PATCH')
      && (segments.length === 6)
      && (segments[1] === 'repos')
      && (segments[2] === 'owner')
      && (segments[3] === 'repo')
      && (segments[4] === 'issues')) {
      /**
       Issue number named in the request path.
       */
      const issueNumber = Number(segments[5],);
      /**
       Stored issue being updated.
       */
      const issue = issues.find(function byNumber(candidate,): boolean {
        return candidate.number === issueNumber;
      },);
      if (issue === undefined) {
        sendJson(
          response,
          404,
          { message: 'Not Found', },
        );
        return;
      }
      /**
       Request body fields for the update.
       */
      const fields = isRecord(body,) ? body : {};
      if ((typeof fields.title) === 'string')
        issue.title = fields.title;
      if ((typeof fields.body) === 'string')
        issue.body = fields.body;
      if (fields.state === 'closed')
        issue.state = 'closed';
      if (fields.state === 'open')
        issue.state = 'open';
      sendJson(
        response,
        200,
        issue,
      );
      return;
    }
    sendJson(
      response,
      404,
      { message: 'Not Found', },
    );
  }
  /**
   Stand-in HTTP server.
   */
  const server = createServer(function handle(
    request,
    response,
  ): void {
    void (async function answerSafely(): Promise<void> {
      try {
        await answer(
          request,
          response,
        );
      }
      catch (error) {
        sendJson(
          response,
          500,
          { message: String(error,), },
        );
      }
    })();
  },);
  /**
   Deferred server listen.
   */
  const listening = Promise.withResolvers<void>();
  server.listen(
    0,
    '127.0.0.1',
    function onListen(): void {
      listening.resolve();
    },
  );
  await listening.promise;
  /**
   Bound address of the listening stand-in.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('stand-in server has no TCP port',);
  return {
    apiBaseUrl: `http://127.0.0.1:${String(address.port,)}`,
    issues,
    requests,
    async [Symbol.asyncDispose](): Promise<void> {
      server.closeAllConnections();
      /**
       Deferred server close.
       */
      const closed = Promise.withResolvers<void>();
      server.close(function onClose(): void {
        closed.resolve();
      },);
      await closed.promise;
    },
  };
}

/**
 Builds an all-matching report for one fixture recording.

 @returns report with one match
 */
function matchingReport(): ReplayReport {
  return {
    results: [
      {
        kind: 'match',
        packagePath: 'package/watch-restart/cli',
        scenarioPath: 'package/watch-restart/cli/asset/readme/restart-on-change.scenario.ts',
        castPath: 'package/watch-restart/cli/asset/readme/restart-on-change.cast',
      },
    ],
  };
}

/**
 Builds a changed recording result for fixtures.

 @param packagePath - package folder named in the result

 @param left - committed differing line

 @param right - replayed differing line

 @returns changed result
 */
function changedResult({
  packagePath,
  left,
  right,
}: {
  readonly packagePath: string;
  readonly left: string;
  readonly right: string;
},): RecordingReplayResult {
  /**
   Readme scenario name shared by the fixture paths.
   */
  const scenario = 'demo.scenario.ts';
  return {
    kind: 'changed',
    packagePath,
    scenarioPath: `${packagePath}/asset/readme/${scenario}`,
    castPath: `${packagePath}/asset/readme/demo.cast`,
    difference: {
      region: 'session',
      line: 4,
      left,
      right,
    },
  };
}

/**
 Builds an unreplayable recording result for fixtures.

 @param packagePath - package folder named in the result

 @param reason - why replay failed

 @returns unreplayable result
 */
function unreplayableResult({
  packagePath,
  reason,
}: {
  readonly packagePath: string;
  readonly reason: string;
},): RecordingReplayResult {
  return {
    kind: 'unreplayable',
    packagePath,
    scenarioPath: `${packagePath}/asset/readme/demo.scenario.ts`,
    castPath: `${packagePath}/asset/readme/demo.cast`,
    reason,
  };
}

/**
 Builds a missing-requirement recording result for fixtures.

 @param packagePath - package folder named in the result

 @param requirementKind - kind of requirement the container lacked

 @param requirementName - name of the missing requirement

 @param reason - detail from the requirement probe

 @returns missing-requirement result
 */
function missingRequirementResult({
  packagePath,
  requirementKind,
  requirementName,
  reason,
}: {
  readonly packagePath: string;
  readonly requirementKind: ContainerRequirementKind;
  readonly requirementName: string;
  readonly reason: string;
},): RecordingReplayResult {
  return {
    kind: 'missing-requirement',
    packagePath,
    scenarioPath: `${packagePath}/asset/readme/demo.scenario.ts`,
    castPath: `${packagePath}/asset/readme/demo.cast`,
    requirementKind,
    requirementName,
    reason,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: renderRecordingsIssueBody.name,
      children: [
        it({
          name: 'names each package, recording and first differing line, with unreplayable results separate',
          fn: async () => {
            /**
             Report holding one changed recording and one that failed.
             */
            const report: ReplayReport = {
              results: [
                changedResult({
                  packagePath: 'package/demo/cli',
                  left: 'old line',
                  right: 'new line',
                },),
                unreplayableResult({
                  packagePath: 'package/broken/cli',
                  reason: 'prompt never appeared',
                },),
              ],
            };
            /**
             Rendered issue body.
             */
            const body = renderRecordingsIssueBody(report,);
            expect(body,).toContain(README_RECORDINGS_ISSUE_MARKER,);
            expect(body,).toContain('package/demo/cli',);
            expect(body,).toContain('package/demo/cli/asset/readme/demo.cast',);
            expect(body,).toContain('First difference: session line 4.',);
            expect(body,).toContain('old line',);
            expect(body,).toContain('new line',);
            expect(body,).toContain('## Recordings that could not be replayed',);
            expect(body,).toContain('package/broken/cli',);
            expect(body,).toContain('prompt never appeared',);
            expect(body,).toContain('not counted as unchanged',);
          },
        },),
        it({
          name: 'reports missing container requirements as their own section naming what is missing',
          fn: async () => {
            /**
             Report holding one changed recording, one missing requirement and one failed replay.
             */
            const report: ReplayReport = {
              results: [
                changedResult({
                  packagePath: 'package/demo/cli',
                  left: 'old line',
                  right: 'new line',
                },),
                missingRequirementResult({
                  packagePath: 'package/network/cli',
                  requirementKind: 'kernel-module',
                  requirementName: 'wireguard',
                  reason: 'ip link add dev wgqprobe0 type wireguard failed: Operation not supported',
                },),
                unreplayableResult({
                  packagePath: 'package/broken/cli',
                  reason: 'prompt never appeared',
                },),
              ],
            };
            /**
             Rendered issue body.
             */
            const body = renderRecordingsIssueBody(report,);
            expect(body,).toContain('## Recordings whose container lacks a requirement',);
            expect(body,).toContain('Missing kernel-module: `wireguard`.',);
            expect(body,).toContain('ip link add dev wgqprobe0 type wireguard failed',);
            expect(body,).toContain('## Recordings that could not be replayed',);
          },
        },),
        it({
          name: 'fences hostile text longer than its backticks, defangs mentions and cuts to the stated length',
          fn: async () => {
            /**
             Hostile line with a backtick fence, mention, HTML and long tail.
             */
            const hostile = [
              '```',
              '@everyone <script>alert(1)</script>',
              'x'.repeat(README_RECORDING_ISSUE_TEXT_LIMIT + 25,),
            ].join('\n',);
            /**
             Rendered body carrying the hostile recording text.
             */
            const body = renderRecordingsIssueBody({
              results: [
                changedResult({
                  packagePath: 'package/hostile/cli',
                  left: 'safe line',
                  right: hostile,
                },),
                unreplayableResult({
                  packagePath: 'package/hostile/cli',
                  reason: 'failed with ``` and @here',
                },),
              ],
            },);
            expect(body,).not.toContain('@everyone',);
            expect(body,).not.toContain('@here',);
            expect(body,).toContain('@\u200B',);
            expect(body,).toContain('````text',);
            expect(body,).toContain('cut to 500 characters',);
            expect(body,).not.toContain('x'.repeat(
              README_RECORDING_ISSUE_TEXT_LIMIT + 1,
            ),);
          },
        },),
        it({
          name: 'renders an all-matching body that says every recording matches',
          fn: async () => {
            /**
             Rendered body for an all-matching report.
             */
            const body = renderRecordingsIssueBody(matchingReport(),);
            expect(body,).toContain(README_RECORDINGS_ISSUE_MARKER,);
            expect(body,).toContain('All committed README recordings match the current source.',);
            expect(body,).not.toContain('## Outdated recordings',);
            expect(body,).not.toContain('## Recordings that could not be replayed',);
          },
        },),
      ],
    },),
    describe({
      name: updateRecordingsIssue.name,
      children: [
        it({
          name: 'opens one issue with hostile text safely included',
          fn: async () => {
            await using standIn = await startGitHubStandIn([],);
            /**
             Report with one changed recording carrying hostile text.
             */
            const report: ReplayReport = {
              results: [
                changedResult({
                  packagePath: 'package/demo/cli',
                  left: 'old',
                  right: '``` @everyone',
                },),
                unreplayableResult({
                  packagePath: 'package/broken/cli',
                  reason: 'container failed',
                },),
              ],
            };
            /**
             Issue update result.
             */
            const update = await updateRecordingsIssue({
              report,
              repository: 'owner/repo',
              token: 'test-token',
              apiBaseUrl: standIn.apiBaseUrl,
            },);
            expect(update,).toEqual({
              action: 'opened',
              issueNumber: 1,
            },);
            expect(standIn.issues,).toHaveLength(1,);
            const [issue,] = standIn.issues;
            if (issue === undefined)
              throw new Error('stand-in stored no issue',);
            expect(issue.title,).toBe(README_RECORDINGS_ISSUE_TITLE,);
            expect(issue.state,).toBe('open',);
            expect(issue.body,).toContain(README_RECORDINGS_ISSUE_MARKER,);
            expect(issue.body,).toContain('package/demo/cli',);
            expect(issue.body,).not.toContain('@everyone',);
            /**
             Listing request for open issues.
             */
            const listRequest = standIn.requests
              .find(function isList(request,): boolean {
                return request.path.includes('/repos/owner/repo/issues?state=open',);
              },);
            /**
             Issue creation request.
             */
            const createRequest = standIn.requests
              .find(function isCreate(request,): boolean {
                return request.method === 'POST';
              },);
            expect(listRequest?.method,).toBe('GET',);
            expect(createRequest?.method,).toBe('POST',);
            expect(createRequest?.path,).toBe('/repos/owner/repo/issues',);
            expect(createRequest?.headers.authorization,).toBe('Bearer test-token',);
            expect(createRequest?.headers.apiVersion,).toBe('2022-11-28',);
          },
        },),
        it({
          name: 'updates the existing open issue instead of opening another',
          fn: async () => {
            await using standIn = await startGitHubStandIn([
              {
                number: 42,
                user: WORKFLOW_BOT_USER,
                title: README_RECORDINGS_ISSUE_TITLE,
                body: `${README_RECORDINGS_ISSUE_MARKER}\nold report`,
                state: 'open',
              },
            ],);
            /**
             New report with a different outdated recording.
             */
            const report: ReplayReport = {
              results: [
                changedResult({
                  packagePath: 'package/new/cli',
                  left: 'before',
                  right: 'after',
                },),
              ],
            };
            /**
             Issue update result.
             */
            const update = await updateRecordingsIssue({
              report,
              repository: 'owner/repo',
              token: 'test-token',
              apiBaseUrl: standIn.apiBaseUrl,
            },);
            expect(update,).toEqual({
              action: 'updated',
              issueNumber: 42,
            },);
            expect(standIn.issues,).toHaveLength(1,);
            const [issue,] = standIn.issues;
            expect(issue?.body,).toContain('package/new/cli',);
            expect(issue?.body,).not.toContain('old report',);
            expect(issue?.state,).toBe('open',);
            expect(standIn.requests.some(function isPost(request,): boolean {
              return request.method === 'POST';
            },),).toBe(false,);
            /**
             Update request sent to the existing issue.
             */
            const patchRequest = standIn.requests
              .find(function isPatch(request,): boolean {
                return request.method === 'PATCH';
              },);
            expect(patchRequest?.path,).toBe('/repos/owner/repo/issues/42',);
          },
        },),
        it({
          name: 'closes the open issue and records the matching report when nothing is outdated',
          fn: async () => {
            await using standIn = await startGitHubStandIn([
              {
                number: 42,
                user: WORKFLOW_BOT_USER,
                title: README_RECORDINGS_ISSUE_TITLE,
                body: `${README_RECORDINGS_ISSUE_MARKER}\nold report`,
                state: 'open',
              },
            ],);
            /**
             Issue update result for an all-matching report.
             */
            const update = await updateRecordingsIssue({
              report: matchingReport(),
              repository: 'owner/repo',
              token: 'test-token',
              apiBaseUrl: standIn.apiBaseUrl,
            },);
            expect(update,).toEqual({
              action: 'closed',
              issueNumber: 42,
            },);
            const [issue,] = standIn.issues;
            expect(issue?.state,).toBe('closed',);
            expect(issue?.body,).toContain('All committed README recordings match the current source.',);
            /**
             Update request that closed the issue.
             */
            const patchRequest = standIn.requests
              .find(function isPatch(request,): boolean {
                return request.method === 'PATCH';
              },);
            expect(patchRequest?.path,).toBe('/repos/owner/repo/issues/42',);
            expect(standIn.requests.some(function isPost(request,): boolean {
              return request.method === 'POST';
            },),).toBe(false,);
          },
        },),
        it({
          name: 'does nothing when nothing is outdated and no issue is open',
          fn: async () => {
            await using standIn = await startGitHubStandIn([],);
            const update = await updateRecordingsIssue({
              report: matchingReport(),
              repository: 'owner/repo',
              token: 'test-token',
              apiBaseUrl: standIn.apiBaseUrl,
            },);
            expect(update,).toEqual({ action: 'none', },);
            expect(standIn.requests.every(function isGet(request,): boolean {
              return request.method === 'GET';
            },),).toBe(true,);
          },
        },),
        it({
          name: 'leaves a stranger issue and a bot issue quoting the marker further down alone',
          fn: async () => {
            /**
             Non-owned open issues the check must never write to.
             */
            const initialIssues: readonly StandInIssue[] = [
              {
                number: 7,
                user: {
                  login: 'a-stranger',
                  type: 'User',
                },
                title: README_RECORDINGS_ISSUE_TITLE,
                body: `${README_RECORDINGS_ISSUE_MARKER}\nstranger report`,
                state: 'open',
              },
              {
                number: 8,
                user: WORKFLOW_BOT_USER,
                title: README_RECORDINGS_ISSUE_TITLE,
                body: `Quoted marker follows:\n${README_RECORDINGS_ISSUE_MARKER}\nlater text`,
                state: 'open',
              },
              {
                number: 9,
                user: WORKFLOW_BOT_USER,
                title: 'A different issue title',
                body: `${README_RECORDINGS_ISSUE_MARKER}\nold report`,
                state: 'open',
              },
            ];
            await using standIn = await startGitHubStandIn(initialIssues,);
            /**
             Report with one outdated recording.
             */
            const report: ReplayReport = {
              results: [
                changedResult({
                  packagePath: 'package/demo/cli',
                  left: 'old',
                  right: 'new',
                },),
              ],
            };
            /**
             First update opens a new owned issue without touching the others.
             */
            const opened = await updateRecordingsIssue({
              report,
              repository: 'owner/repo',
              token: 'test-token',
              apiBaseUrl: standIn.apiBaseUrl,
            },);
            expect(opened,).toEqual({
              action: 'opened',
              issueNumber: 10,
            },);
            /**
             Update that closes the owned issue when everything matches.
             */
            const closed = await updateRecordingsIssue({
              report: matchingReport(),
              repository: 'owner/repo',
              token: 'test-token',
              apiBaseUrl: standIn.apiBaseUrl,
            },);
            expect(closed,).toEqual({
              action: 'closed',
              issueNumber: 10,
            },);
            expect(standIn.issues,).toHaveLength(4,);
            for (const original of initialIssues) {
              /**
               Stored copy of a non-owned issue after both runs.
               */
              const stored = standIn.issues.find(function byNumber(issue,): boolean {
                return issue.number === original.number;
              },);
              expect(stored?.body,).toBe(original.body,);
              expect(stored?.state,).toBe('open',);
              expect(stored?.title,).toBe(original.title,);
            }
            expect(standIn.requests.some(function touchesNonOwned(request,): boolean {
              return (request.method === 'PATCH')
                && (request.path !== '/repos/owner/repo/issues/10');
            },),).toBe(false,);
          },
        },),
        it({
          name: 'refuses a personal token before opening, updating or closing any issue',
          fn: async () => {
            await using standIn = await startGitHubStandIn([], {
              viewer: {
                login: 'a-person',
                type: 'User',
              },
            },);
            const failure = await failureOf(async function updateWithPersonalToken() {
              await updateRecordingsIssue({
                report: {
                  results: [
                    changedResult({
                      packagePath: 'package/demo/cli',
                      left: 'old',
                      right: 'new',
                    },),
                  ],
                },
                repository: 'owner/repo',
                token: 'personal-token',
                apiBaseUrl: standIn.apiBaseUrl,
              },);
            },);
            expect(failure,).toContain('personal token',);
            expect(failure,).toContain('github-actions[bot]',);
            expect(standIn.issues,).toHaveLength(0,);
            expect(standIn.requests.map(function pathOf(request,): string {
              return `${request.method} ${request.path}`;
            },),).toEqual(['GET /user',],);
          },
        },),
        it({
          name: 'rejects when GitHub refuses the token identity request',
          fn: async () => {
            await using standIn = await startGitHubStandIn([], { refuseUserStatus: 500, },);
            const failure = await failureOf(async function updateWithRefusedIdentity() {
              await updateRecordingsIssue({
                report: matchingReport(),
                repository: 'owner/repo',
                token: 'test-token',
                apiBaseUrl: standIn.apiBaseUrl,
              },);
            },);
            expect(failure,).toContain('GET /user answered 500',);
            expect(standIn.issues,).toHaveLength(0,);
          },
        },),
        it({
          name: 'accepts the Actions installation token refusal as the workflow bot',
          fn: async () => {
            await using actionsScope = githubActionsScope();
            expect(actionsScope,).toBeDefined();
            await using standIn = await startGitHubStandIn([], {
              refuseUserStatus: 403,
              refuseUserMessage: 'Resource not accessible by integration',
            },);
            /**
             Issue update result for an Actions installation token.
             */
            const update = await updateRecordingsIssue({
              report: {
                results: [
                  changedResult({
                    packagePath: 'package/demo/cli',
                    left: 'old',
                    right: 'new',
                  },),
                ],
              },
              repository: 'owner/repo',
              token: 'test-token',
              apiBaseUrl: standIn.apiBaseUrl,
            },);
            expect(update,).toEqual({
              action: 'opened',
              issueNumber: 1,
            },);
            expect(standIn.issues,).toHaveLength(1,);
            expect(standIn.requests[0]?.path,).toBe('/user',);
          },
        },),
        it({
          name: 'updates the issue once after concurrent replays settle in package order',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-cli-concurrency-',
              ),
            );
            for (const packagePath of ['package/first/cli', 'package/second/cli',]) {
              /**
               Readme folder of one fixture package without a manifest.
               */
              const readmeDirectory = join(
                directory.path,
                ...packagePath.split('/',),
                'asset',
                'readme',
              );
              // oxlint-disable-next-line eslint/no-await-in-loop -- each fixture folder is created before its files are written.
              await mkdir(
                readmeDirectory,
                { recursive: true, },
              );
              // oxlint-disable-next-line eslint/no-await-in-loop -- each fixture folder is created before its files are written.
              await writeFile(
                join(
                  readmeDirectory,
                  'demo.scenario.ts',
                ),
                "export default { name: 'demo', title: 'Demo', steps: [{ kind: 'waitForExit' }] };\n",
                'utf8',
              );
              // oxlint-disable-next-line eslint/no-await-in-loop -- each fixture folder is created before its files are written.
              await writeFile(
                join(
                  readmeDirectory,
                  'demo.cast',
                ),
                'not a cast yet\n',
                'utf8',
              );
            }
            await using standIn = await startGitHubStandIn([],);
            /**
             CLI result for the concurrent replay and issue update.
             */
            const result = await runCli({
              cwd: directory.path,
              args: [
                'replay',
                '--concurrency',
                '2',
                '--update-issue',
              ],
              env: {
                ...process.env,
                GITHUB_TOKEN: 'test-token',
                GITHUB_REPOSITORY: 'owner/repo',
                GITHUB_API_URL: standIn.apiBaseUrl,
              },
            },);
            expect(result.code,).toBe(0,);
            expect(result.stderr,).toContain('unreplayable: package/first/cli/asset/readme/demo.cast',);
            expect(result.stderr,).toContain('unreplayable: package/second/cli/asset/readme/demo.cast',);
            expect(result.stderr.indexOf('package/first/cli',),).toBeLessThan(
              result.stderr.indexOf('package/second/cli',),
            );
            expect(standIn.issues,).toHaveLength(1,);
            const posts = standIn.requests.filter(function isPost(request,): boolean {
              return request.method === 'POST';
            },);
            expect(posts,).toHaveLength(1,);
            expect(standIn.requests.at(-1,)?.method,).toBe('POST',);
          },
        },),
        it({
          name: 'fails the replay command when the GitHub token identity request is refused',
          fn: async () => {
            await using directory = await mkdtempDisposable(
              join(
                scratchRoot(),
                'recordings-cli-refusal-',
              ),
            );
            /**
             Readme folder of the fixture package without a manifest.
             */
            const readmeDirectory = join(
              directory.path,
              'package',
              'demo',
              'cli',
              'asset',
              'readme',
            );
            await mkdir(
              readmeDirectory,
              { recursive: true, },
            );
            await writeFile(
              join(
                readmeDirectory,
                'demo.scenario.ts',
              ),
              "export default { name: 'demo', title: 'Demo', steps: [{ kind: 'waitForExit' }] };\n",
              'utf8',
            );
            await using standIn = await startGitHubStandIn([], { refuseUserStatus: 500, },);
            /**
             CLI result for the refused update.
             */
            const result = await runCli({
              cwd: directory.path,
              args: [
                'replay',
                '--update-issue',
              ],
              env: {
                ...process.env,
                GITHUB_TOKEN: 'test-token',
                GITHUB_REPOSITORY: 'owner/repo',
                GITHUB_API_URL: standIn.apiBaseUrl,
              },
            },);
            expect(result.code,).toBe(1,);
            expect(result.stderr,).toContain('terminal-recorder:',);
            expect(result.stderr,).toContain('GET /user answered 500',);
            expect(standIn.issues,).toHaveLength(0,);
          },
        },),
      ],
    },),
  ],
},);
