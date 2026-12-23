/**
 Recording a scenario into an H.264 video and an optional still picture.
 */

import {
  copyFile,
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  WindowsDesktopVideoError,
} from './errors.ts';
import {
  captureFrames,
} from './frames.ts';
import {
  GUEST_NAME_PREFIX,
  type CapturedFrame,
  type RecordedVideo,
  type RecordScenarioOptions,
  type RecordingEnvironment,
} from './recording-types.ts';
import {
  DEFAULT_WAIT_TIMEOUT_MS,
} from './scenario.ts';
import {
  checkScenarioSentences,
  describeSentenceCheck,
  scenarioFolderOf,
} from './source-check.ts';
import {
  isAborted,
  pause,
  runStep,
  waitForCommandAnswer,
} from './steps.ts';
import {
  prepareTerminal,
} from './prepare-terminal.ts';

/**
 Milliseconds between polls while waiting for the first captured frame.
 */
const FIRST_FRAME_PAUSE_MS = 10;

/**
 Builds the path printed for a scenario in a check result.

 @param repositoryRoot - absolute repository root

 @param scenarioPath - scenario path from the caller

 @returns repository-relative path when inside, else the given or absolute path
 */
function printedScenarioPath({
  repositoryRoot,
  scenarioPath,
}: {
  readonly repositoryRoot: string;
  readonly scenarioPath: string;
},): string {
  if (!isAbsolute(scenarioPath,))
    return scenarioPath;
  /**
   Scenario path relative to the repository root.
   */
  const fromRoot = relative(
    repositoryRoot,
    resolve(scenarioPath,),
  );
  return ((fromRoot === '..') || fromRoot.startsWith(`..${sep}`,))
    ? scenarioPath
    : fromRoot;
}

/**
 Records one scenario into an H.264 video, checking its sentences first.

 @param options - scenario, output, repository root, environment and signal

 @returns recorded paths and frame count

 @throws WindowsDesktopVideoError when source sentences are outdated, a guest exists, or recording fails


 @example
 ```ts
 await recordScenarioToVideo(options);
 ```
  */
export async function recordScenarioToVideo(
  options: RecordScenarioOptions,
): Promise<RecordedVideo> {
  /**
   Options unpacked for the recording.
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
    throw new WindowsDesktopVideoError({
      detail: `output path ${outputPath} must end in .mp4`,
    },);
  }
  /**
   Source sentence check for this scenario.
   */
  const check = await checkScenarioSentences({
    repositoryRoot,
    scenario,
    scenarioPath: printedScenarioPath({
      repositoryRoot,
      scenarioPath,
    },),
  },);
  if (check.kind === 'outdated') {
    throw new WindowsDesktopVideoError({
      detail: describeSentenceCheck(check,),
    },);
  }
  /**
   Guests mvm lists before starting a recording.
   */
  const existing = await environment.listGuestNames();
  /**
   Existing recording guest that blocks a new one.
   */
  const taken = existing.find(function prefix(name,): boolean {
    return name.startsWith(GUEST_NAME_PREFIX,);
  },);
  if (taken !== undefined) {
    throw new WindowsDesktopVideoError({
      detail: `a recording guest already exists (${taken}); destroy it before recording another video`,
    },);
  }
  /**
   Guest name this recording creates and destroys.
   */
  const guestName = `${GUEST_NAME_PREFIX}1`;
  /**
   Absolute output video path.
   */
  const absoluteOutput = resolve(outputPath,);
  await mkdir(
    dirname(absoluteOutput,),
    { recursive: true, },
  );
  /**
   Work folder holding pictures and the temporary video.
   */
  const workFolder = await mkdtemp(join(
    dirname(absoluteOutput,),
    '.windows-desktop-video-'
  ),);
  /**
   Whether the guest was created and must be destroyed on cleanup.
   */
  const guestState = { created: false, };
  /**
   Cleanup that removes the guest and the work folder when the scope ends.
   */
  const cleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (guestState.created)
        await environment.destroyGuest(guestName,);
      await rm(
        workFolder,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
  /**
   Scope resource that cleans up the guest and work folder.
   */
  await using _cleanup = cleanup;
  await environment.createGuest(guestName,);
  guestState.created = true;
  await environment.exec({
    command: "tzutil /s UTC; Set-TimeZone -Id 'UTC'",
    name: guestName,
  },);
  await waitForCommandAnswer({
    command: 'if (Get-Process explorer -ErrorAction SilentlyContinue) { exit 0 } else { exit 1 }',
    environment,
    guestName,
    timeoutMs: 60_000,
    ...signal === undefined ? {} : { signal, },
  },);
  for (const pushed of scenario.pushFiles ?? []) {
    /**
     Absolute host path of one pushed file.
     */
    const hostPath = resolve(
      scenarioFolderOf(scenarioPath,),
      pushed.hostPath,
    );
    // oxlint-disable-next-line no-await-in-loop -- pushed files are copied in order.
    await environment.pushFile({
      guestPath: pushed.guestPath,
      hostPath,
      name: guestName,
    },);
  }
  for (const command of scenario.commands ?? []) {
    /**
     Result of one preparation command.
     */
    // oxlint-disable-next-line no-await-in-loop -- preparation commands run in order.
    const result = await environment.exec({
      command,
      name: guestName,
    },);
    if (result.exitCode !== 0) {
      throw new WindowsDesktopVideoError({
        detail: `preparation command failed with exit code ${String(result.exitCode,)}: ${command}\n${result.stderr}`,
      },);
    }
  }
  await prepareTerminal({
    environment,
    guestName,
    ...signal === undefined ? {} : { signal, },
  },);
  /**
   Frames captured so far, newest last.
   */
  const frames: CapturedFrame[] = [];
  /**
   Capture state and failure holder shared with the background loop.
   */
  const captureState = { running: true, };
  /**
   Capture failure recorded by the background loop.
   */
  const captureFailure: { error?: Error; } = {};
  /**
   Background capture loop that stops when its scope ends.
   */
  const capture = captureFrames({
    environment,
    failure: captureFailure,
    frames,
    guestName,
    root: workFolder,
    state: captureState,
    ...signal === undefined ? {} : { signal, },
  },);
  {
    /**
     Scope whose end stops and awaits the capture loop.
     */
    const stopper = {
      async [Symbol.asyncDispose](): Promise<void> {
        captureState.running = false;
        await capture;
      },
    };
    /**
     Scope resource that stops and awaits the capture loop.
     */
    await using _stopper = stopper;
    /**
     Clock time after which the first frame is considered lost.
     */
    const firstFrameDeadline = environment.now() + DEFAULT_WAIT_TIMEOUT_MS;
    while (frames.length === 0) {
      if (captureFailure.error !== undefined)
        throw captureFailure.error;
      if (environment.now() >= firstFrameDeadline) {
        throw new WindowsDesktopVideoError({ detail: 'the first screen picture did not arrive in time', },);
      }
      // oxlint-disable-next-line no-await-in-loop -- the first picture is awaited before typing starts.
      await pause({
        environment,
        ms: FIRST_FRAME_PAUSE_MS,
        ...signal === undefined ? {} : { signal, },
      },);
    }
    for (const step of scenario.steps) {
      if (captureFailure.error !== undefined)
        throw captureFailure.error;
      // oxlint-disable-next-line no-await-in-loop -- scenario steps run in order.
      await runStep({
        environment,
        frames,
        guestName,
        scenario,
        step,
        ...signal === undefined ? {} : { signal, },
      },);
    }
    if (captureFailure.error !== undefined)
      throw captureFailure.error;
  }
  /**
   Time the recording ended, after all steps.
   */
  const endMs = environment.now();
  if (frames.length === 0) {
    throw new WindowsDesktopVideoError({ detail: 'no screen picture was captured', },);
  }
  if (isAborted(signal)) {
    throw new WindowsDesktopVideoError({ detail: 'recording was interrupted', },);
  }
  await environment.encodeVideo({
    frames,
    endMs,
    outputPath: absoluteOutput,
    workFolder,
    ...signal === undefined ? {} : { signal, },
  },);
  /**
   Optional outputs written beside the video.
   */
  const outputs: { stillPath?: string; } = {};
  if (stillAtMs !== undefined) {
    /**
     Frame at or before the requested still time, or the first frame.
     */
    const target = frames.findLast(function atOrBefore(frame,): boolean {
      return frame.timeMs <= stillAtMs;
    },) ?? frames[0];
    if (target === undefined)
      throw new WindowsDesktopVideoError({ detail: 'no frame is available for the still picture', },);
    outputs.stillPath = `${absoluteOutput.slice(
      0,
      -'.mp4'.length,
    )}.png`;
    await copyFile(
      target.path,
      outputs.stillPath,
    );
  }
  return {
    guestName,
    outputPath: absoluteOutput,
    frames: frames.length,
    ...outputs,
  };
}
