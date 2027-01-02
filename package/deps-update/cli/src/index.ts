#!/usr/bin/env node

/**
 Runs `pnpm update --recursive --no-save`. When pnpm's strict
 `minimumReleaseAge` gate refuses it without naming a package, finds the
 blocked versions, when each passes the gate, and who pulls it in.

 Rationale: `doc/troubleshooting/pnpm-update-no-save-strict-release-age.md`.

 @example
 ```sh
 pants --no-pantsd export-codegen //package/deps-update/cli:deps.update
 ```
 */

import { resolve, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  describeUpdateFailure,
  type FailedUpdateOutcome,
  runUpdate,
  STRICT_REQUIRES_SAVE_CODE,
} from './update.ts';

// Keep tagged log records off standard output, where a failing run must leave it empty;
// an explicit MONOCHROMATIC_LOG_CONSOLE value still wins.
process.env
  .MONOCHROMATIC_LOG_CONSOLE ??= 'stderr';

/**
 Entry logger.
 */
const l = tagged({ tag: 'deps-update', },);

//region Errors

/**
 Thrown when pnpm's age gate blocks the update; message is the full report.
 */
export class ImmaturePicksError extends Error {
  /**
   Builds the error from the rendered report.

   @param report - diagnosis text shown to the user

   @example
   ```ts
   throw new ImmaturePicksError('pnpm update refused 1 version(s) ...');
   ```
   */
  constructor(report: string,) {
    super(report,);
    this.name = 'ImmaturePicksError';
  }
}

/**
 Thrown when pnpm update fails for a reason this task does not diagnose.
 */
export class PnpmUpdateError extends Error {
  /**
   Builds the error from the failed update outcome, naming how pnpm ended and what to do.

   @param failure - failed update outcome with pnpm's exit status, signal or spawn error

   @example
   ```ts
   throw new PnpmUpdateError({ ok: false, failure: 'exited', exitCode: 1, stderr: '' });
   ```
   */
  constructor(failure: FailedUpdateOutcome,) {
    super(describeUpdateFailure(failure,),);
    this.name = 'PnpmUpdateError';
  }
}

//endregion Errors

//region Main

/**
 Workspace root: mise runs root tasks from the repository root.
 */
const root = resolve('.',);

try {
  /**
   Result of the real update.
   */
  const outcome = await runUpdate({
    cwd: root,
    command: 'pnpm',
    commandArgs: [],
  },);

  if (!outcome.ok) {
    if (!outcome.stderr
      .includes(STRICT_REQUIRES_SAVE_CODE,))
      throw new PnpmUpdateError(outcome,);
    l.info(`${STRICT_REQUIRES_SAVE_CODE}: diagnosing which versions are too new`,);
    /**
     Diagnosis modules loaded only here, so a successful update does not load them.
     */
    const [
      { diagnoseImmaturePicks, },
      { formatImmatureReport, },
      { runPnpm, },
    ] = await Promise.all([
      import('./diagnose.ts',),
      import('./report.ts',),
      import('./pnpm.ts',),
    ],);
    /**
     Blocked picks and configured age.
     */
    const diagnosis = await diagnoseImmaturePicks({
      root,
      runPnpm,
      fetchImpl: fetch,
    },);
    throw new ImmaturePicksError(formatImmatureReport(diagnosis,),);
  }
}
catch (error) {
  /**
   Whether the caught error is one whose message is printed alone.
   */
  const isReportedError = (error instanceof PnpmUpdateError)
    || (error instanceof ImmaturePicksError);
  if (!isReportedError)
    throw error;
  process.stderr
    .write(`${error.message}\n`,);
  process.exitCode = 1;
}

//endregion Main
