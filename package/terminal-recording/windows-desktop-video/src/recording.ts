/**
 Recording one scenario through QEMU keys and screenshots into a video.
 */

import {
  copyFile,
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import {
  dirname,
  resolve,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  RecordingEnvironmentError,
  RecordingInterruptedError,
  RecordingPathError,
  checkVideoScenarioSentences,
  describeReplayResult,
  isAbortSignalAborted,
} from '@monochromatic-dev/terminal-recording-recorder/ts';

import {
  type RecordingEnvironment,
  LIMITS,
  encodeVideo,
} from './host.ts';
import {
  namedKeyOf,
  typeKeyOf,
} from './keys.ts';
import type {
  Scenario,
} from './scenario.ts';

/**
 Records one scenario into an H.264 video and an optional still PNG.

 @param options - scenario, output, repository root, environment and signal

 @returns recorded paths and picture count

 @throws RecordingEnvironmentError when the check fails, a guest exists or recording fails

 @internal
 */
export async function recordScenarioToVideo(options: {
  readonly scenario: Scenario;
  readonly scenarioPath: string;
  readonly outputPath: string;
  readonly repositoryRoot: string;
  readonly stillAtMs?: number;
  readonly environment: RecordingEnvironment;
  readonly signal?: AbortSignal;
},): Promise<{
  readonly guestName: string;
  readonly outputPath: string;
  readonly stillPath?: string;
  readonly frames: number;
}> {
  /**
   Options unpacked for this recording.
   */
  const {
    environment,
    outputPath,
    repositoryRoot,
    scenario,
    scenarioPath,
    signal,
    stillAtMs,
  } = options;
  if (!outputPath.endsWith('.mp4',)) {
    throw new RecordingPathError(`output path ${outputPath} must end in .mp4`,);
  }
  /**
   Folder holding the scenario and its pushed files.
   */
  const scenarioFolder = dirname(scenarioPath,);
  /**
   Recorder sentence check result for this scenario.
   */
  const check = await checkVideoScenarioSentences({
    repositoryRoot,
    scenarioPath,
  },);
  if (check.kind !== 'match') {
    throw new RecordingEnvironmentError(describeReplayResult(check,),);
  }
  for (const name of await environment.listGuestNames()) {
    if (name.startsWith(LIMITS.guestPrefix,)) {
      throw new RecordingEnvironmentError(`guest ${name} is left over; destroy it with: mvm --backend libvirt destroy ${name}`,);
    }
  }
  /**
   Absolute output video path.
   */
  const output = resolve(outputPath,);
  await mkdir(
    dirname(output,),
    { recursive: true, },
  );
  /**
   Work folder holding screenshots and encoding files.
   */
  const work = await mkdtemp(`${dirname(output,)}/.windows-desktop-video-`,);
  /**
   Run state shared by cleanup and capture.
   */
  const state = {
    created: false,
    running: true,
  };
  /**
   Capture failure recorded by the background loop.
   */
  const failure: { error?: Error } = {};
  /**
   Captured frames in order.
   */
  const frames: {
    readonly path: string;
    readonly timeMs: number
  }[] = [];
  /**
   Cleanup removing the guest and work folder after the run.
   */
  await using _cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (state.created) {
        await environment.destroyGuest();
      }
      await rm(
        work,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Waits a duration with the recording abort signal.

   @param ms - milliseconds to wait
   */
  async function pause(ms: number,): Promise<void> {
    await delay(
      ms,
      undefined,
      signal === undefined ? undefined : { signal, },
    );
  }
  /**
   Waits until a guest command exits zero.

   @param command - PowerShell command
   */
  async function waitFor(command: string,): Promise<void> {
    for (let waited = 0; waited < LIMITS.setupTimeoutMs; waited += LIMITS.pollPauseMs) {
      // oxlint-disable-next-line no-await-in-loop -- polling waits for the command answer.
      if ((await environment.exec(command,)).exitCode === 0) {
        return;
      }
      // oxlint-disable-next-line no-await-in-loop -- polling waits between attempts.
      await pause(LIMITS.pollPauseMs,);
    }
    throw new RecordingEnvironmentError(`guest command did not answer: ${command}`,);
  }
  await environment.createGuest();
  state.created = true;
  /**
   Host UTC time in epoch seconds written into the guest.
   */
  const epoch = Math.floor(Date.now() / LIMITS.millisecondsPerSecond,);
  await environment.exec(`Set-TimeZone -Id 'UTC'; Set-Date -Date ([DateTimeOffset]::FromUnixTimeSeconds(${String(epoch,)}).LocalDateTime)`,);
  await waitFor(`if ((Get-Process explorer -ErrorAction SilentlyContinue) -and ((Get-TimeZone).Id -eq 'UTC') -and ([Math]::Abs(((Get-Date).ToUniversalTime() - [DateTimeOffset]::FromUnixTimeSeconds(${String(epoch,)}).UtcDateTime).TotalSeconds) -lt ${String(LIMITS.clockToleranceSeconds,)})) { exit 0 } else { exit 1 }`,);
  await pause(LIMITS.settlePauseMs,);
  for (const pushed of scenario.pushFiles ?? []) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- files are pushed in order.
    await environment.pushFile({
      guestPath: pushed.guestPath,
      hostPath: resolve(
        scenarioFolder,
        pushed.hostPath,
      ),
    },);
  }
  for (const command of scenario.commands ?? []) {
    /**
     Result of one preparation command.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- preparation commands run in order.
    const result = await environment.exec(command,);
    if (result.exitCode !== 0) {
      throw new RecordingEnvironmentError(`preparation command failed with exit code ${String(result.exitCode,)}: ${command}\n${result.stdout}${result.stderr}`,);
    }
  }
  await environment.sendKey('meta_l-r',);
  await pause(LIMITS.settlePauseMs,);
  await environment.sendKey('w',);
  await environment.sendKey('t',);
  await environment.sendKey('ret',);
  await waitFor('if (Get-Process WindowsTerminal -ErrorAction SilentlyContinue) { exit 0 } else { exit 1 }',);
  await pause(LIMITS.settlePauseMs,);
  await environment.sendKey('meta_l-up',);
  await pause(LIMITS.windowActionPauseMs,);
  for (let zoom = 0; zoom < LIMITS.terminalZoomPresses; zoom += 1) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- each zoom key press changes the font once.
    await environment.sendKey('ctrl-equal',);
    // oxlint-disable-next-line eslint/no-await-in-loop -- each zoom key press gets time to repaint.
    await pause(LIMITS.zoomPauseMs,);
  }
  for (const character of 'cls') {
    // oxlint-disable-next-line no-await-in-loop -- characters are typed in order.
    await environment.sendKey(typeKeyOf(character,),);
    // oxlint-disable-next-line no-await-in-loop -- characters keep a viewing pace.
    await pause(LIMITS.typeIntervalMs,);
  }
  await environment.sendKey('ret',);
  await pause(LIMITS.windowActionPauseMs,);
  /**
   Takes repeated screenshots until stopped.
   */
  async function captureFrames(): Promise<void> {
    for (let index = 1; state.running && (!isAbortSignalAborted(signal,)); index += 1) {
      /**
       Picture file written by this capture.
       */
      const file = `${work}/frame-${String(index,)}.png`;
      /**
       Time the picture was requested.
       */
      const timeMs = Date.now();
      try {
        // oxlint-disable-next-line no-await-in-loop -- pictures are taken one after another.
        await environment.screenshot(file,);
        frames.push({
          path: file,
          timeMs,
        },);
      }
      catch (error) {
        failure.error = Error.isError(error,) ? error : new RecordingEnvironmentError(caughtValueText(error,),);
        return;
      }
    }
  }
  frames.push({
    path: `${work}/frame-0.png`,
    timeMs: Date.now(),
  },);
  await environment.screenshot(`${work}/frame-0.png`,);
  /**
   Running background capture loop.
   */
  const capture = captureFrames();
  {
    /**
     Stops and awaits the capture loop when its scope ends.
     */
    await using _stopper = {
      async [Symbol.asyncDispose](): Promise<void> {
        state.running = false;
        await capture;
      },
    };
    for (const step of scenario.steps) {
      if (failure.error !== undefined) {
        throw failure.error;
      }
      if (step.kind === 'type') {
        for (const character of step.text) {
          // oxlint-disable-next-line no-await-in-loop -- characters are typed in order.
          await environment.sendKey(typeKeyOf(character,),);
          // oxlint-disable-next-line no-await-in-loop -- characters keep a viewing pace.
          await pause(LIMITS.typeIntervalMs,);
        }
        // oxlint-disable-next-line no-await-in-loop -- scenario steps run in order.
        await pause(LIMITS.enterPauseMs,);
        // oxlint-disable-next-line no-await-in-loop -- scenario steps run in order.
        await environment.sendKey('ret',);
      }
      else if (step.kind === 'key') {
        // oxlint-disable-next-line no-await-in-loop -- scenario steps run in order.
        await environment.sendKey(namedKeyOf(step.key,),);
      }
      else {
        // oxlint-disable-next-line no-await-in-loop -- scenario steps run in order.
        await pause(step.ms,);
      }
    }
    if (failure.error !== undefined) {
      throw failure.error;
    }
  }
  await encodeVideo({
    frames,
    endMs: Date.now(),
    outputPath: output,
    workFolder: work,
    ...signal === undefined ? {} : { signal, },
  },);
  /**
   Still output path when requested.
   */
  const still = stillAtMs === undefined ? undefined : `${output.slice(
    0,
    -'.mp4'.length,
  )}.png`;
  if (still !== undefined) {
    /**
     Frame at or before the requested still time, or the first frame.
     */
    const target = frames.findLast(function atOrBefore(frame,): boolean {
      return frame.timeMs <= (stillAtMs ?? 0);
    },) ?? frames[0];
    if (target === undefined) {
      throw new RecordingEnvironmentError('no frame is available for the still picture',);
    }
    await copyFile(
      target.path,
      still,
    );
  }
  return {
    guestName: LIMITS.guestName,
    outputPath: output,
    frames: frames.length,
    ...still === undefined ? {} : { stillPath: still, },
  };
}
