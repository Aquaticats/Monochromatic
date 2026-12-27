/**
 PipeWire with a null sink for the desktop end-to-end release step: the daemons are started as the job user, and a
 null sink is created, made the default, and read back in the sink list from `pactl`.

 @module
 */

import {
  join,
} from 'node:path';

import {
  runProgram,
  say,
} from './github-actions-step-support.ts';
import {
  SetupFailedError,
  setupLineOf,
} from './music-player-desktop-e2e-job-archive.ts';
import {
  type BackgroundProgram,
  startInBackground,
  waitFor,
} from './music-player-flatpak-job-background.ts';

/**
 How long PipeWire and its PulseAudio bridge may take to answer `pactl info`, in milliseconds.
 */
const AUDIO_WAIT_MILLISECONDS = 30_000;

/**
 Milliseconds in one second, for the wait message.
 */
const MILLISECONDS_PER_SECOND = 1_000;

/**
 What {@link startAudio} returns: the running daemons and the cleanup that ends them.
 */
export type RunningAudio = {
  /**
   The daemons started, in start order.
   */
  readonly daemons: readonly BackgroundProgram[];
  /**
   Ends the daemons in reverse start order.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Whether a daemon has ended.

 @param daemon - One started daemon

 @returns True once the daemon ended

 @example
 ```ts
 daemonHasEnded(daemon,); // false while it runs
 ```
 */
function daemonHasEnded(daemon: BackgroundProgram,): boolean {
  return daemon.hasEnded();
}

/**
 Ends a wait for a condition that never ends by itself.

 @returns False always

 @example
 ```ts
 neverEnded(); // false
 ```
 */
function neverEnded(): boolean {
  return false;
}

/**
 The null sink this step creates before the suite starts, under a name no other step reuses.
 */
const RELEASE_SINK_NAME = 'music_player_e2e_release';

/**
 Starts PipeWire, its PulseAudio bridge and WirePlumber, and keeps what it started.

 @param out - Folder the daemons' logs go into

 @param env - Environment the daemons get

 @returns What was started, to end when the step ends

 @throws {@link SetupFailedError} When a daemon cannot be started

 @example
 ```ts
 const started = await startAudio({ out, env, },);
 ```
 */
export async function startAudio(
  {
    out,
    env,
  }: {
    readonly env: Readonly<Record<string, string>>;
    readonly out: string;
  },
): Promise<RunningAudio> {
  /**
   The daemons, in the order their sockets appear.
   */
  const daemons: readonly (readonly [
    string,
    string
  ])[] = [
    [
      'pipewire',
      'pipewire'
    ],
    [
      'pipewire-pulse',
      'pipewire-pulse'
    ],
    [
      'wireplumber',
      'wireplumber'
    ],
  ];
  /**
   What was started, ended by the caller when the step ends.
   */
  const started: BackgroundProgram[] = [];
  try {
    for (const [program, logName,] of daemons) {
      /**
       The daemon started in this pass.
       */
      // oxlint-disable-next-line eslint/no-await-in-loop -- daemons start in order, so a failure names the daemon that did not start
      const daemon = await startInBackground({
        command: [program,],
        env,
        log: join(
          out,
          `${logName}.log`,
        ),
      },);
      started.push(daemon,);
    }
  }
  catch (error) {
    for (const daemon of started.toReversed()) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- daemons end one at a time in reverse start order
      await daemon[Symbol.asyncDispose]();
    }
    throw error;
  }
  return {
    daemons: started,
    [Symbol.asyncDispose]: async function dispose(): Promise<void> {
      for (const daemon of started.toReversed()) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- daemons end one at a time in reverse start order
        await daemon[Symbol.asyncDispose]();
      }
    },
  };
}

/**
 Waits until `pactl info` answers, or says the audio stack never came up.

 @param daemons - The daemons started, to end the wait early when one dies

 @param env - Environment the probe gets

 @throws {@link SetupFailedError} When PipeWire does not answer in time

 @example
 ```ts
 await waitForAudio({ daemons, env, },);
 ```
 */
export async function waitForAudio(
  {
    daemons,
    env,
  }: {
    readonly daemons: readonly BackgroundProgram[];
    readonly env: Readonly<Record<string, string>>;
  },
): Promise<void> {
  /**
   Whether one of the daemons already ended, which ends the wait early.

   @returns True when any daemon has ended
   */
  function ended(): boolean {
    return daemons.some(daemonHasEnded,);
  }
  /**
   Whether `pactl info` answered with status 0.
   */
  const answers = await waitFor({
    holds: async function pactlAnswers(): Promise<boolean> {
      /**
       What one `pactl info` left.
       */
      const info = await runProgram({
        file: 'pactl',
        args: ['info',],
        captureStdout: true,
        captureStderr: true,
        cwd: process.cwd(),
        env,
        reportStartFailure: false,
      },);
      return info.status === 0;
    },
    ended,
    deadline: AUDIO_WAIT_MILLISECONDS,
  },);
  if (!answers) {
    throw new SetupFailedError(setupLineOf({
      stage: 'PipeWire',
      reason: `${ended() ? 'one of its daemons ended at once' : `pactl info did not answer within ${String(AUDIO_WAIT_MILLISECONDS / MILLISECONDS_PER_SECOND,)} seconds`}, so the null sink the app plays into cannot be created or read back; the daemons' logs are in the kept output folder.`,
    },),);
  }
}

/**
 Creates this step's null sink, makes it the default, and reads back that it is listed.

 @param env - Environment `pactl` gets

 @returns The sink name created

 @throws {@link SetupFailedError} When the sink cannot be created or is not listed

 @example
 ```ts
 const sink = await createReleaseSink({ XDG_RUNTIME_DIR: '/run/user/1000', },);
 ```
 */
export async function createReleaseSink(env: Readonly<Record<string, string>>,): Promise<string> {
  /**
   What loading the module left.
   */
  const loaded = await runProgram({
    file: 'pactl',
    args: [
      'load-module',
      'module-null-sink',
      `sink_name=${RELEASE_SINK_NAME}`,
      `sink_properties=device.description=${RELEASE_SINK_NAME}`,
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
    env,
  },);
  if (loaded.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the null sink',
      reason: `pactl load-module module-null-sink ended with status ${String(loaded.status,)}: ${loaded.stderr
        .trim()}`,
    },),);
  }
  /**
   What the last attempt to make it the default left.
   */
  const finalDefault = { detail: '', };
  /**
   Whether the sink became the default before the bound: PipeWire's Pulse bridge answers "Not supported" until
   WirePlumber has registered its default metadata, so the call is tried until it does.
   */
  const madeDefault = await waitFor({
    holds: async function defaultSinkAccepted(): Promise<boolean> {
      /**
       What one attempt left.
       */
      const attempt = await runProgram({
        file: 'pactl',
        args: [
          'set-default-sink',
          RELEASE_SINK_NAME,
        ],
        captureStdout: true,
        captureStderr: true,
        cwd: process.cwd(),
        env,
      },);
      finalDefault.detail = attempt.stderr
        .trim()
        || `exit ${String(attempt.status,)}`;
      return attempt.status === 0;
    },
    ended: neverEnded,
    deadline: 20_000,
  },);
  if (!madeDefault) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the null sink',
      reason: `pactl set-default-sink ${RELEASE_SINK_NAME} was not accepted within 20 seconds: ${finalDefault.detail}`,
    },),);
  }
  /**
   The sinks `pactl` lists, read back.
   */
  const listed = await runProgram({
    file: 'pactl',
    args: [
      'list',
      'short',
      'sinks',
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
    env,
  },);
  if ((listed.status !== 0) || (!listed.stdout
    .includes(RELEASE_SINK_NAME,))) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the null sink',
      reason: `pactl list short sinks does not name ${RELEASE_SINK_NAME} (exit ${String(listed.status,)}): ${listed.stdout
        .trim()
        || listed.stderr
          .trim()}.`,
    },),);
  }
  say(`null sink ${RELEASE_SINK_NAME} is listed by pactl`);
  return RELEASE_SINK_NAME;
}
