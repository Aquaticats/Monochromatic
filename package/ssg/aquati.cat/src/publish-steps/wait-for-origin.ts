#!/usr/bin/env node

/**
 The "Wait for the origin to answer the new build" step of `.github/workflows/site-publish.yml`.

 It asks the origin's public build manifest every 20 seconds for up to 20 minutes, and succeeds when that manifest names
 the build this run stamped. That answer is the proof the server's `systemd-sysupdate` has verified, unpacked and moved
 the `current` symlink, and it is what lets the mirrors be written only after the origin is ready
 (package/ssg/aquati.cat/DESIGN.site-update-of-2026-12.md, Part 3, "The order of a publish, and what makes each step
 visible").

 Reads `BUILD` from the environment. `ORIGIN_BUILD_URL` overrides the manifest's address, which is how the step is proved
 against a server this run starts: the address below is the only origin this workflow publishes to.

 @example
 ```bash
 BUILD=2026.12.03.041500-4f3a1b2c9d0e node package/ssg/aquati.cat/src/publish-steps/wait-for-origin.ts
 ```
 */

import { setTimeout as wait, } from 'node:timers/promises';

/**
 Where the origin publishes the build manifest.
 */
const DEFAULT_ORIGIN_BUILD_URL = 'https://aquati.cat/site-build.json';

/**
 How long to wait between two answers.
 */
const POLL_INTERVAL_MILLISECONDS = 20_000;

/**
 How long the whole wait lasts, which the design fixes at 20 minutes.
 */
const DEADLINE_MILLISECONDS = 20 * 60 * 1_000;

/**
 How long one request may take, so a hung connection cannot eat the deadline.
 */
const REQUEST_TIMEOUT_MILLISECONDS = 10_000;

/**
 Reads a variable the runner sets for every step.

 @param name - Environment variable name

 @returns Its value

 @throws Error When the variable is absent, naming the step's environment
 */
function requiredEnvironment(name: string,): string {
  const value = process.env[name];
  if (value === undefined || value === '')
    throw new Error(
      `The environment variable ${name} is unset, and this step cannot run without it. Set it in the env block of the workflow step that runs this program; GitHub itself sets only the GITHUB_* and RUNNER_* names.`,
    );
  return value;
}

/**
 Asks the origin which build it serves.

 @param address - The manifest's address

 @returns The build the manifest names, or a sentence saying what was answered instead

 @example
 ```ts
 const answer = await askOrigin('https://aquati.cat/site-build.json');
 ```
 */
async function askOrigin(address: string,): Promise<{ readonly build?: string; readonly problem?: string; }> {
  try {
    const response = await fetch(address, {
      headers: { 'cache-control': 'no-cache', },
      signal: AbortSignal.timeout(REQUEST_TIMEOUT_MILLISECONDS,),
    },);
    if (!response.ok)
      return { problem: `HTTP ${String(response.status,)} for ${address}`, };
    const manifest = await response.json() as { readonly build?: unknown; };
    if (typeof manifest.build !== 'string')
      return { problem: `${address} answered without a build field`, };
    return { build: manifest.build, };
  }
  catch (error) {
    return { problem: `${address} could not be read: ${String(error,)}`, };
  }
}

/**
 Waits for the origin to answer the stamped build, and reports every answer it read.

 @throws Error When the deadline passes without that answer, naming the last one read
 */
async function waitForOrigin(): Promise<void> {
  const build = requiredEnvironment('BUILD',);
  const address = process.env.ORIGIN_BUILD_URL ?? DEFAULT_ORIGIN_BUILD_URL;
  const deadline = Date.now() + DEADLINE_MILLISECONDS;
  let lastAnswer = 'no answer was read';
  while (Date.now() < deadline) {
    const answer = await askOrigin(address,);
    if (answer.build === build) {
      console.log(`${address} answers build ${build}, so the origin serves this publish.`,);
      return;
    }
    lastAnswer = answer.build === undefined
      ? answer.problem ?? 'no answer was read'
      : `${address} answers build ${answer.build}, not ${build}`;
    console.log(lastAnswer,);
    // The last wait is the shorter of an interval and what is left of the deadline, so the step never sleeps past it.
    const remaining = deadline - Date.now();
    if (remaining <= 0)
      break;
    await wait(Math.min(POLL_INTERVAL_MILLISECONDS, remaining,),);
  }
  throw new Error(
    `The origin did not answer build ${build} within ${String(DEADLINE_MILLISECONDS / 60_000,)} minutes, so no mirror was written. The last answer read was: ${lastAnswer}. A server that has not taken the release yet needs its timer's journal read (runbook step 4); a build that answers a different id means the release never reached \`releases/latest/download\`.`,
  );
}

await waitForOrigin();
