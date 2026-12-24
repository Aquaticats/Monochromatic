#!/usr/bin/env node

/**
 The step program for the `release` job of `.github/workflows/music-player-release.yml`: one subcommand per step the
 workflow shell rules moved out of YAML. It runs on the runner's own Node, with no dependency installed.

 - `verify-checksums`
 - `write-notes`
 - `create-release`

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-release-publish.ts write-notes
 ```
 */

import {
  failWith,
  runStep,
} from './github-actions-step-support.ts';
import { createRelease, } from './music-player-release-create.ts';
import { writeReleaseNotes, } from './music-player-release-notes.ts';
import { verifyReleaseChecksums, } from './music-player-release-verify-checksums.ts';

/**
 The subcommands of this program, one per step.
 */
const STEPS: Readonly<Record<string, () => Promise<void>>> = {
  'verify-checksums': verifyReleaseChecksums,
  'write-notes': writeReleaseNotes,
  'create-release': createRelease,
};

await runStep(async function musicPlayerReleasePublish() {
  /**
   The step name the workflow passes as the first argument.
   */
  const name = process.argv[2] ?? '';
  /**
   The work this subcommand runs, when the name is one of the steps.
   */
  const work = STEPS[name];
  if (work === undefined) {
    failWith({
      message: `::error::Unknown step "${name}". This program runs one of: ${Object.keys(STEPS,)
        .join(', ',)}.`,
      status: 1,
    },);
  }
  await work();
},);
