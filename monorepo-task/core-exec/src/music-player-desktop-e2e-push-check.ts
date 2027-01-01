#!/usr/bin/env node

/**
 The desktop player's keyboard end-to-end push check: it runs the job program in its Pants-task mode, which builds the
 program with the checkout's own task and brings up everything `package/music-player/desktop-e2e` needs on a GitHub
 runner.

 Reads `RUNNER_TEMP` from the environment. A red suite or a setup that did not come up ends the step with status 1 and
 prints its lines last, as the release step does.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-desktop-e2e-push-check.ts
 ```
 */

import {
  runStep,
} from './github-actions-step-support.ts';
import { runDesktopE2eStep, } from './music-player-desktop-e2e-job.ts';

await runStep(async function runDesktopE2ePushCheck() {
  await runDesktopE2eStep({ pantsTask: true, },);
},);
