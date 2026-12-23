#!/usr/bin/env node
/**
 Windows desktop video command: record a scenario into an H.264 video.
 */
import { resolve, } from 'node:path';

import {
  interruptedExitStatus,
  replaySignalAbort,
} from '@monochromatic-dev/terminal-recording-recorder/ts/replay-signal-abort.ts';

import {
  LIMITS,
  createRealEnvironment,
} from '../src/host.ts';
import { recordScenarioToVideo, } from '../src/recording.ts';
import { loadScenarioFile, } from '../src/scenario.ts';

/**
 Usage text printed for `--help` and usage mistakes.
 */
const USAGE = 'Usage: windows-desktop-video record <scenario.ts> --out <file.mp4> [--still <seconds>]\nRecord checks scenario sentences, boots a windows-desktop guest and muxes an H.264 video.';

/**
 Runs the record command.

 @param signal - abort signal stopping the recording

 @returns process exit status
 */
async function run(signal: AbortSignal,): Promise<number> {
  /**
   Standard error writer.
   */
  const err = process.stderr;
  /**
   Process argv list.
   */
  const { argv, } = process;
  /**
   Positional scenario and option arguments in order.
   */
  const [command, scenarioArg, outFlag, outArg, stillFlag, stillArg, ...extra] = argv.slice(2,);
  if ((command !== 'record')
    || (scenarioArg === undefined)
    || (outFlag !== '--out')
    || (outArg === undefined)
    || (extra.length > 0)
    || ((stillFlag !== undefined) && ((stillFlag !== '--still') || (stillArg === undefined)))) {
    err.write(`${USAGE}\n`,);
    return 1;
  }
  /**
   Still time in milliseconds when `--still` was given.
   */
  const stillAtMs = stillArg === undefined
    ? undefined
    : Math.round(Number(stillArg,) * LIMITS.millisecondsPerSecond,);
  if ((stillAtMs !== undefined) && ((!Number.isFinite(stillAtMs,)) || (stillAtMs < 0))) {
    err.write(`--still must be a non-negative number of seconds, not "${stillArg}"\n`,);
    return 1;
  }
  try {
    /**
     Finished recording.
     */
    const result = await recordScenarioToVideo({
      scenario: await loadScenarioFile(resolve(scenarioArg,),),
      scenarioPath: resolve(scenarioArg,),
      outputPath: resolve(outArg,),
      repositoryRoot: process.cwd(),
      ...stillAtMs === undefined ? {} : { stillAtMs, },
      environment: createRealEnvironment(),
      signal,
    },);
    err.write(`wrote ${result.outputPath} (${String(result.frames,)} pictures)\n`,);
    return 0;
  }
  catch (error) {
    if ((!signal.aborted) && Error.isError(error,)) {
      err.write(`${error.message}\n`,);
    }
    return 1;
  }
}

/**
 Abort signal and interruption reader for this process.
 */
using abort = replaySignalAbort();
/**
 Process exit status of the record command.
 */
const status = await run(abort.signal,);
/**
 Signal that interrupted the command, when one did.
 */
const { signalName, } = abort.interruption();
process.exitCode = signalName === undefined ? status : interruptedExitStatus(signalName,);
