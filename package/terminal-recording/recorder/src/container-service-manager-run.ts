/**
 Running a recording inside a container whose first process is systemd.

 The container starts detached, waits until `systemctl` answers ready, runs the
 scenario's pre-recording commands and then runs the recorder bundle as the
 invented user through `podman exec`. The container is removed on every exit.
 */

import { setTimeout as delay, } from 'node:timers/promises';

import {
  INVENTED_CONTAINER_GID,
  INVENTED_CONTAINER_UID,
} from './environment-arguments.ts';
import {
  runPodman,
  type ProcessResult,
} from './environment-process.ts';
import { RecordingEnvironmentError, } from './errors.ts';
import {
  buildPreparationExecArguments,
  buildRecorderExecArguments,
} from './container-service-manager-commands.ts';
import type {
  ContainerPreparationStep,
} from './container-service-manager-requirements.ts';
import {
  removeRecordingContainer,
} from './recording-container-removal.ts';

/**
 Deadline for the systemd container's own process to answer ready.

 Measured boot of the recording image with `--systemd=always` was 1.6 s on
 2026-12-27; the step deadline of 30 s leaves room for a slow host.
 */
const SYSTEMD_READY_DEADLINE_MS = 30_000;

/**
 Pause between readiness questions to the systemd container.

 200 ms keeps the check cheap while a boot of about 1.6 s finishes, so a
 recording does not start before the service socket can answer.
 */
const SYSTEMD_READY_POLL_MS = 200;

/**
 Text of the invented user's uid and gid inside the container.

 @returns `uid:gid` text passed to `podman exec --user`
 */
function recordedUserText(): string {
  return `${String(INVENTED_CONTAINER_UID,)}:${String(INVENTED_CONTAINER_GID,)}`;
}

/**
 Waits until the systemd container reports running or degraded.

 `degraded` is accepted because the recording image carries no network
 services; systemd still manages the recorded units in that state.

 @param containerName - running container name

 @param signal - replay abort signal, when supplied

 @throws RecordingEnvironmentError when the container does not become ready
   before the deadline
 */
async function waitForServiceManagerReady({
  containerName,
  signal,
}: {
  readonly containerName: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  /**
   Time this wait began, in milliseconds since the epoch.
   */
  const startedAt = Date.now();
  /**
   Last detail read from the container while it was not ready.
   */
  const observation = { lastDetail: '', };
  while ((Date.now() - startedAt) < SYSTEMD_READY_DEADLINE_MS) {
    /**
     Answer of `systemctl is-system-running` inside the container.
     */
    // oxlint-disable-next-line no-await-in-loop -- each readiness question waits for the previous answer.
    const state = await runPodman({
      args: [
        'exec',
        '--user',
        '0:0',
        containerName,
        '/usr/bin/systemctl',
        'is-system-running',
      ],
      ...signal === undefined ? {} : { signal, },
    },);
    /**
     Trimmed state word printed by systemctl.
     */
    const word = state.stdout
      .trim();
    if ((word === 'running') || (word === 'degraded'))
      return;
    observation.lastDetail = state.stderr
      .trim()
      || word
      || `exited ${String(state.code,)}`;
    // oxlint-disable-next-line no-await-in-loop -- the next readiness question waits for this pause.
    await delay(SYSTEMD_READY_POLL_MS,);
  }
  throw new RecordingEnvironmentError(
    `the service manager in ${containerName} was not ready after ${String(SYSTEMD_READY_DEADLINE_MS,)} ms: ${observation.lastDetail}`,
  );
}

/**
 Runs the pre-recording commands inside the systemd container.

 @param containerName - running container name

 @param steps - validated pre-recording commands

 @param recordedUser - `uid:gid` text of the invented user

 @param signal - replay abort signal, when supplied

 @throws RecordingEnvironmentError when a command ends nonzero
 */
async function runPreparationCommands({
  containerName,
  steps,
  recordedUser,
  signal,
}: {
  readonly containerName: string;
  readonly steps?: readonly ContainerPreparationStep[];
  readonly recordedUser: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  for (const step of steps ?? []) {
    /**
     Result of one `podman exec` of a pre-recording command.
     */
    // oxlint-disable-next-line no-await-in-loop -- the pre-recording commands run one after another in declared order.
    const result = await runPodman({
      args: buildPreparationExecArguments({
        containerName,
        step,
        recordedUser,
      },),
      ...signal === undefined ? {} : { signal, },
    },);
    if (result.code === 0)
      continue;
    /**
     Diagnostic text of the failed pre-recording command.
     */
    const detail = result.stderr
      .trim()
      || result.stdout
        .trim()
      || 'no output';
    throw new RecordingEnvironmentError(
      `the pre-recording command ${step.program} exited ${String(result.code,)}: ${detail}`,
    );
  }
}

/**
 Starts the systemd recording container, prepares it and runs the recorder
 inside it through `podman exec`.

 @param args - complete `podman run --detach` argument list

 @param containerName - container name derived from the staging folder

 @param castFileName - cast file name in the output folder

 @param preparationSteps - commands to run before recording starts

 @param signal - replay abort signal, when supplied

 @returns the recorder process result inside the container

 @throws RecordingEnvironmentError when preparation fails

 @example
 ```ts
 const result = await runSystemdRecordingContainer({
   args,
   containerName: 'terminal-recording-staging',
   castFileName: 'demo.cast',
 });
 ```
 */
export async function runSystemdRecordingContainer({
  args,
  containerName,
  castFileName,
  preparationSteps,
  signal,
}: {
  readonly args: readonly string[];
  readonly containerName: string;
  readonly castFileName: string;
  readonly preparationSteps?: readonly ContainerPreparationStep[];
  readonly signal?: AbortSignal;
},): Promise<ProcessResult> {
  try {
    return await runSystemdRecordingContainerBody({
      args,
      containerName,
      castFileName,
      ...preparationSteps === undefined ? {} : { preparationSteps, },
      ...signal === undefined ? {} : { signal, },
    },);
  }
  catch (error) {
    await removeRecordingContainer(containerName,);
    throw error;
  }
}

/**
 Runs the steps inside an already expected systemd container.

 @param args - complete `podman run --detach` argument list

 @param containerName - container name derived from the staging folder

 @param castFileName - cast file name in the output folder

 @param preparationSteps - commands to run before recording starts

 @param signal - replay abort signal, when supplied

 @returns the recorder process result when every step succeeded

 @throws RecordingEnvironmentError when preparation fails
 */
async function runSystemdRecordingContainerBody({
  args,
  containerName,
  castFileName,
  preparationSteps,
  signal,
}: {
  readonly args: readonly string[];
  readonly containerName: string;
  readonly castFileName: string;
  readonly preparationSteps?: readonly ContainerPreparationStep[];
  readonly signal?: AbortSignal;
},): Promise<ProcessResult> {
  /**
   Result of starting the detached systemd container.
   */
  const started = await runPodman({
    args,
    ...signal === undefined ? {} : { signal, },
  },);
  if (started.code !== 0) {
    await removeRecordingContainer(containerName,);
    return started;
  }
  await waitForServiceManagerReady({
    containerName,
    ...signal === undefined ? {} : { signal, },
  },);
  /**
   User text for the recorded process inside the container.
   */
  const recordedUser = recordedUserText();
  await runPreparationCommands({
    containerName,
    ...preparationSteps === undefined ? {} : { steps: preparationSteps, },
    recordedUser,
    ...signal === undefined ? {} : { signal, },
  },);
  /**
   Result of the recorder inside the container.
   */
  const result = await runPodman({
    args: buildRecorderExecArguments({
      containerName,
      castFileName,
      recordedUser,
    },),
    ...signal === undefined ? {} : { signal, },
  },);
  await removeRecordingContainer(containerName,);
  return result;
}
