/**
 Waiting until an origin serves a build: its `site-build.json` is asked again and again until the `build` field is the
 one asked for, or the deadline passes.

 A request that fails, an answer that is not 2xx, one that is not JSON and one without a `build` field all count as "not
 yet" and are reported, so a restarting origin does not end the wait. The last wait is the shorter of one interval and
 what is left of the deadline, so the wait never sleeps past it.

 Imports only `node:` modules and sibling files that do, because the workflow step that uses it runs on the runner's own
 Node.

 @module
 */

import { setTimeout as wait, } from 'node:timers/promises';

import { jsonAt, } from './github-actions-step-support.ts';

/**
 Milliseconds in a minute, for the message that states the deadline.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 The origin did not serve the build before the deadline.
 */
export class OriginBehindError extends Error {
  /**
   Creates the refusal.

   @param build - Build that was waited for

   @param deadlineMilliseconds - How long the wait was allowed to last

   @param lastAnswer - What the origin answered last
   */
  constructor(
    {
      build,
      deadlineMilliseconds,
      lastAnswer,
    }: {
      readonly build: string;
      readonly deadlineMilliseconds: number;
      readonly lastAnswer: string;
    },
  ) {
    super(
      `The origin did not answer build ${build} within ${deadlineMilliseconds / MILLISECONDS_PER_MINUTE} minutes. Both mirrors were written before this wait began, so they may already serve a build the origin lacks. The last answer read was: ${lastAnswer}. A server that has not taken the release needs the Recent Deliveries of the aquati.cat-builds webhook and the journals of aquati.cat-sysupdate-webhook.service and aquati.cat-sysupdate.service read (package/ssg/aquati.cat/HANDOVER.origin-webhook-setup.md, section What to check); a build that answers another id means the release never reached releases/latest/download.`,
    );
    this.name = 'OriginBehindError';
  }
}

/**
 What one request to the origin told: the build it serves, or why that could not be read.
 */
type OriginAnswer = { readonly build: string; } | { readonly problem: string; };

/**
 Asks the origin once which build it serves.

 @param url - Address of the origin's build manifest

 @param requestTimeoutMilliseconds - How long one request may take

 @returns The build, or the problem in words
 */
async function askOrigin(
  {
    url,
    requestTimeoutMilliseconds,
  }: {
    readonly url: string;
    readonly requestTimeoutMilliseconds: number;
  },
): Promise<OriginAnswer> {
  try {
    /**
     The origin's answer.
     */
    const response = await fetch(
      url,
      {
        headers: { 'cache-control': 'no-cache', },
        signal: AbortSignal.timeout(requestTimeoutMilliseconds,),
      },
    );
    if (!response.ok) {
      // An unread body keeps its connection, and with it the process, open.
      await response.body
        ?.cancel();
      return { problem: `HTTP ${response.status} for ${url}`, };
    }
    /**
     The build the manifest names, or nothing when it names none.
     */
    const build = jsonAt({
      value: await response.json() as unknown,
      keys: ['build',],
    },);
    return (typeof build) === 'string'
      ? { build, }
      : { problem: `${url} answered without a build field`, };
  }
  catch (error) {
    return { problem: `${url} could not be read: ${String(error,)}`, };
  }
}

/**
 Waits until the origin serves a build.

 @param url - Address of the origin's build manifest

 @param build - Build to wait for

 @param pollIntervalMilliseconds - Time between one answer and the next request

 @param deadlineMilliseconds - How long the whole wait may last

 @param requestTimeoutMilliseconds - How long one request may take

 @param report - Receives each line the wait has to say

 @throws {@link OriginBehindError} When the deadline passes before the origin serves the build

 @example
 ```ts
 await waitForOriginBuild({ url, build, pollIntervalMilliseconds, deadlineMilliseconds, requestTimeoutMilliseconds, report: say, },);
 ```
 */
export async function waitForOriginBuild(
  {
    url,
    build,
    pollIntervalMilliseconds,
    deadlineMilliseconds,
    requestTimeoutMilliseconds,
    report,
  }: {
    readonly url: string;
    readonly build: string;
    readonly pollIntervalMilliseconds: number;
    readonly deadlineMilliseconds: number;
    readonly requestTimeoutMilliseconds: number;
    readonly report: (line: string,) => void;
  },
): Promise<void> {
  /**
   The instant after which the origin is given up on.
   */
  const deadline = Date.now() + deadlineMilliseconds;
  /**
   What the origin said each time it did not serve the build, the last of which the refusal states.
   */
  const heard: string[] = [];
  while (Date.now() < deadline) {
    /**
     What this request told.
     */
    // oxlint-disable-next-line no-await-in-loop -- each request follows the previous answer and its wait.
    const answer = await askOrigin({
      url,
      requestTimeoutMilliseconds,
    },);
    if (('build' in answer) && (answer.build === build)) {
      report(`${url} answers build ${build}, so the origin serves this publish.`,);
      return;
    }
    /**
     Why this answer does not end the wait.
     */
    const notYet = 'build' in answer ? `${url} answers build ${answer.build}, not ${build}` : answer.problem;
    heard.push(notYet,);
    report(notYet,);
    /**
     What is left of the deadline.
     */
    const remaining = deadline - Date.now();
    if (remaining <= 0)
      break;
    // oxlint-disable-next-line no-await-in-loop -- the wait between two requests is the point of the loop.
    await wait(Math.min(
      pollIntervalMilliseconds,
      remaining,
    ),);
    // A timer may fire a moment early by the clock, and then the loop would ask once more after its last wait.
    if (remaining <= pollIntervalMilliseconds)
      break;
  }
  throw new OriginBehindError({
    build,
    deadlineMilliseconds,
    lastAnswer: heard.at(-1,) ?? 'no answer was read',
  },);
}
