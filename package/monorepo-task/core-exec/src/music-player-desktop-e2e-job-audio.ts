/**
 PipeWire with a null sink for the desktop end-to-end release step: the daemons are started as the job user, a null
 sink is created and made the default, and both its presence and the absence of any stream before the packed
 program starts are read back from `pactl`.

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
): Promise<readonly BackgroundProgram[]> {
  /**
   The daemons, in the order their sockets appear.
   */
  const daemons: readonly (readonly [string, string])[] = [
    ['pipewire', 'pipewire'],
    ['pipewire-pulse', 'pipewire-pulse'],
    ['wireplumber', 'wireplumber'],
  ];
  /**
   What was started, ended by the caller when the step ends.
   */
  const started: BackgroundProgram[] = [];
  try {
    for (const [program, logName,] of daemons) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one daemon at a time, so a start that fails names the daemon that failed
      const daemon = await startInBackground({
        command: [program,],
        env,
        log: join(out, `${logName}.log`,),
      },);
      started.push(daemon,);
    }
  }
  catch (error) {
    for (const daemon of [...started,].reverse())
      // oxlint-disable-next-line eslint/no-await-in-loop -- ended one at a time, in reverse start order
      await daemon[Symbol.asyncDispose]();
    throw error;
  }
  return started;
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
   */
  const ended = function ended(): boolean {
    return daemons.some(function isOver(daemon: BackgroundProgram,): boolean {
      return daemon.hasEnded();
    },);
  };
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
      reason: `${ended() ? 'one of its daemons ended at once' : `pactl info did not answer within ${String(AUDIO_WAIT_MILLISECONDS / 1000,)} seconds`}, so the null sink the app plays into cannot be created or read back; the daemons' logs are in the kept output folder.`,
    },),);
  }
}

/**
 Creates this step's null sink, makes it the default, and reads back that it is there and that nothing of ours plays yet.

 @param env - Environment `pactl` gets

 @returns The sink name created

 @throws {@link SetupFailedError} When the sink cannot be created, is not listed, or another stream already plays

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
      reason: `pactl load-module module-null-sink ended with status ${String(loaded.status,)}: ${loaded.stderr.trim()}`,
    },),);
  }
  /**
   What making it the default left.
   */
  const madeDefault = await runProgram({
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
  if (madeDefault.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the null sink',
      reason: `pactl set-default-sink ${RELEASE_SINK_NAME} ended with status ${String(madeDefault.status,)}: ${madeDefault.stderr.trim()}`,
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
  if ((listed.status !== 0) || (!listed.stdout.includes(RELEASE_SINK_NAME,))) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the null sink',
      reason: `pactl list short sinks does not name ${RELEASE_SINK_NAME} (exit ${String(listed.status,)}): ${listed.stdout.trim() || listed.stderr.trim()}. "It is silent" is read back, never only set.`,
    },),);
  }
  /**
   The output streams playing now, read back before the suite starts anything.
   */
  const inputs = await runProgram({
    file: 'pactl',
    args: [
      '--format=json',
      'list',
      'sink-inputs',
    ],
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
    env,
  },);
  if (inputs.status !== 0) {
    throw new SetupFailedError(setupLineOf({
      stage: 'the null sink',
      reason: `pactl list sink-inputs ended with status ${String(inputs.status,)}: ${inputs.stderr.trim()}. Nothing of this step may already be playing before the packed program starts.`,
    },),);
  }
  /**
   The streams, decoded. A stream of another program on a fresh runner is unexpected, so it is named by process number and program only.
   */
  let streams: readonly unknown[] = [];
  try {
    /**
     What `pactl` printed, decoded.
     */
    const decoded: unknown = JSON.parse(inputs.stdout,);
    if (Array.isArray(decoded,))
      streams = decoded;
  }
  catch {
    streams = [];
  }
  if (streams.length > 0) {
    /**
     Process numbers and program names only, never media names.
     */
    const owners = streams.map(function ownerOf(stream: unknown,): string {
      /**
       The stream's properties, when it has the shape `pactl` prints.
       */
      const record = (typeof stream === 'object') && (stream !== null) ? stream as Record<string, unknown> : {};
      /**
       The properties object inside it.
       */
      const props = (typeof record.properties === 'object') && (record.properties !== null)
        ? record.properties as Record<string, unknown>
        : {};
      return `pid=${String(props['application.process.id'] ?? '?')} program=${String(props['application.name'] ?? '?')}`;
    },);
    throw new SetupFailedError(setupLineOf({
      stage: 'the null sink',
      reason: `streams already play on the runner's sound server before the packed program starts (${owners.join(', ')}), so silence cannot be read back.`,
    },),);
  }
  say(`null sink ${RELEASE_SINK_NAME} is listed by pactl and no stream plays yet`);
  return RELEASE_SINK_NAME;
}
