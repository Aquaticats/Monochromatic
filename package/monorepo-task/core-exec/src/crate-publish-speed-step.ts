#!/usr/bin/env node

/**
 The step program of the `speed-crate` job of `.github/workflows/cargo-publish.yml`: runs every speed task of one crate
 and writes the record the publish and release jobs require when all passed. A red speed task ends the step red and
 writes no record, so that crate alone is withheld.

 It reads the job's matrix entry from `LEG`.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/crate-publish-speed-step.ts
 ```
 */

import { speedTasksRedReasonOf, } from './crate-publish-speed-tasks.ts';
import {
  legText,
  readLeg,
} from './crate-release-leg.ts';
import { writeSpeedRecord, } from './crate-tested-record.ts';
import {
  runStep,
  say,
  sayOnStandardError,
  StepExitError,
} from './github-actions-step-support.ts';

await runStep(async function cratePublishSpeedStep() {
  /**
   The job's facts.
   */
  const leg = readLeg();
  /**
   The crate under test.
   */
  const crate = legText({
    leg,
    key: 'crate',
  },);
  /**
   The red speed task and why, or an empty text.
   */
  const reason = await speedTasksRedReasonOf({
    folder: legText({
      leg,
      key: 'directory',
    },),
    cwd: process.cwd(),
  },);
  if (reason !== '') {
    sayOnStandardError(`::error::${reason}, so nothing of it is attested, uploaded or released in this run.`,);
    throw new StepExitError(1,);
  }
  await writeSpeedRecord({ crate, },);
  say(`The speed tasks of ${crate} passed in this run.`,);
},);
