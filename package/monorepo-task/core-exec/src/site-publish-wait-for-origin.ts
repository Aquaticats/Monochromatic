#!/usr/bin/env node

/**
 The "Wait for the origin to answer the new build" step of `.github/workflows/site-publish.yml`: the origin's manifest is
 asked every 20 seconds for up to 20 minutes.

 Reads `BUILD`, and `ORIGIN_BUILD_URL` when the manifest to ask is not the origin's own.

 Imports only `node:` modules and sibling files that do, because the step runs on the runner's own Node.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/site-publish-wait-for-origin.ts
 ```
 */

import {
  runStep,
  say,
} from './github-actions-step-support.ts';
import { waitForOriginBuild, } from './site-publish-origin-wait.ts';

/**
 The origin's build manifest.
 */
const DEFAULT_ORIGIN_BUILD_URL = 'https://aquati.cat/site-build.json';

/**
 Time between one answer and the next request.
 */
const POLL_INTERVAL_MILLISECONDS = 20_000;

/**
 How long the whole wait may last: 20 minutes.
 */
const DEADLINE_MILLISECONDS = 1_200_000;

/**
 How long one request may take.
 */
const REQUEST_TIMEOUT_MILLISECONDS = 10_000;

await runStep(async function waitForSiteOrigin(): Promise<void> {
  await waitForOriginBuild({
    url: process.env
      .ORIGIN_BUILD_URL
      ?? DEFAULT_ORIGIN_BUILD_URL,
    build: process.env
      .BUILD
      ?? '',
    pollIntervalMilliseconds: POLL_INTERVAL_MILLISECONDS,
    deadlineMilliseconds: DEADLINE_MILLISECONDS,
    requestTimeoutMilliseconds: REQUEST_TIMEOUT_MILLISECONDS,
    report: say,
  },);
},);
