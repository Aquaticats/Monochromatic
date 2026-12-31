/**
 The recording-environment seam and its Podman implementation.

 A recording environment takes a committed scenario and a built CLI, runs
 them in a throwaway place whose user, host name and home folder are invented,
 and returns the `.cast` asciinema wrote there plus the image it used. Later
 work can add stand-in services, sample hardware and virtual machines behind
 the same {@link RecordingEnvironment} interface; this module builds only the
 Podman container environment.

 The `node-pty` vet condition fixes Linux x64 only, so this file refuses any
 other host platform before starting a container
 (`doc/audit/tech-node-pty-vet-2026-12-21.md`, "Result and conditions").
 */

import { join, } from 'node:path';

import type { ContainerLimits, } from '@monochromatic-dev/container-limit-core/ts';

import {
  isAbortSignalAborted,
} from './abort-signal-state.ts';

import {
  NO_MISSING_CONTAINER_REQUIREMENT,
  readMissingContainerRequirementReport,
} from './container-requirement-report.ts';
import {
  buildPodmanRunArguments,
  DEFAULT_CONTAINER_LIMITS,
  type EnvironmentRecordingResult,
  type RecordingEnvironment,
} from './environment-arguments.ts';
import {
  runSystemdRecordingContainer,
} from './container-service-manager-run.ts';
import {
  runPodman,
  stageInputs,
  type ProcessResult,
} from './environment-process.ts';
import {
  MissingContainerRequirementError,
  RecordingEnvironmentError,
  RecordingInterruptedError,
} from './errors.ts';
import {
  recordingContainerName,
} from './recording-container-name.ts';
import {
  removeRecordingContainer,
} from './recording-container-removal.ts';
import {
  defaultRecordingImage,
} from './recording-image.ts';
import {
  resolveImageReference,
} from './recording-image-reference.ts';

/**
 Runs one recording container and removes it when an interruption arrives.

 @param args - complete Podman run argument list

 @param signal - replay abort signal, when supplied

 @param containerName - unique container name for this recording

 @param castFileName - staged cast file name named in an interruption error

 @returns the finished Podman run result

 @throws RecordingInterruptedError when the abort signal fired during the run

 @throws RecordingEnvironmentError when an interrupted container cannot be removed
 */
async function runRecordingContainer({
  args,
  signal,
  containerName,
  castFileName,
}: {
  readonly args: readonly string[];
  readonly signal?: AbortSignal;
  readonly containerName: string;
  readonly castFileName: string;
},): Promise<ProcessResult> {
  try {
    /**
     Result of running the throwaway recording container.
     */
    const result = await runPodman({
      args,
      ...signal === undefined ? {} : { signal, },
    },);
    if (isAbortSignalAborted(signal,)) {
      await removeRecordingContainer(containerName,);
      throw new RecordingInterruptedError(
        `recording ${castFileName} was interrupted; its container was removed`,
      );
    }
    return result;
  }
  catch (error) {
    if (!isAbortSignalAborted(signal,))
      throw error;
    await removeRecordingContainer(containerName,);
    if (error instanceof RecordingInterruptedError)
      throw error;
    throw new RecordingInterruptedError(
      `recording ${castFileName} was interrupted; its container was removed`,
      { cause: error, },
    );
  }
}

export {
  buildPodmanRunArguments,
  DEFAULT_CONTAINER_LIMITS,
  INVENTED_CONTAINER_GID,
  INVENTED_CONTAINER_UID,
  INVENTED_IDENTITY,
  INVENTED_PROMPT,
  INVENTED_RUNTIME_DIRECTORY,
  isSafeCommandName,
  type EnvironmentRecordingRequest,
  type EnvironmentRecordingResult,
  type RecordingEnvironment,
} from './environment-arguments.ts';
export {
  createStagingDirectory,
} from './environment-process.ts';
export {
  resolveImageReference,
} from './recording-image-reference.ts';

/**
 Creates the Podman container recording environment.

 @param image - image name or reference; defaults to the image built from this checkout's inputs
 
 @param limits - container memory, CPU and process bounds

 @returns a {@link RecordingEnvironment} that runs recordings in Podman

 @example
 ```ts
 const environment = createPodmanRecordingEnvironment();
 const result = await environment.recordScenario(request);
 ```
 */
export function createPodmanRecordingEnvironment({
  image,
  limits = DEFAULT_CONTAINER_LIMITS,
}: {
  readonly image?: string;
  readonly limits?: ContainerLimits;
} = {},): RecordingEnvironment {
  return {
    name: 'podman-container',
    async recordScenario(request,): Promise<EnvironmentRecordingResult> {
      if (isAbortSignalAborted(request.signal,)) {
        throw new RecordingInterruptedError(
          `recording ${request.castFileName} was interrupted before its container started`,
        );
      }
      if ((process.platform !== 'linux') || (process.arch !== 'x64')) {
        throw new RecordingEnvironmentError(
          `terminal recordings run only on Linux x64, as the node-pty vet requires; this host is ${process.platform} ${process.arch}`,
        );
      }
      /**
       Image name selected by the request, the environment or this checkout's inputs.
       */
      const imageName = request.image
        ?? image
        ?? await defaultRecordingImage();
      /**
       Digest-qualified image reference recorded in the cast header.
       */
      const imageReference = await resolveImageReference(imageName,);
      if (isAbortSignalAborted(request.signal,)) {
        throw new RecordingInterruptedError(
          `recording ${request.castFileName} was interrupted before its container started`,
        );
      }
      await stageInputs(request,);
      if (isAbortSignalAborted(request.signal,)) {
        throw new RecordingInterruptedError(
          `recording ${request.castFileName} was interrupted before its container started`,
        );
      }
      /**
       Container rights requested by the scenario, absent when none.
       */
      const {
        container: scenarioContainer,
        shell: scenarioShell,
      } = request.scenario;
      /**
       Complete podman run argument list for this recording.
       */
      const args = buildPodmanRunArguments({
        image: imageName,
        imageReference,
        stagingDirectory: request.stagingDirectory,
        castFileName: request.castFileName,
        limits: request.limits ?? limits,
        ...scenarioContainer === undefined
          ? {}
          : { container: scenarioContainer, },
        ...scenarioShell === undefined
          ? {}
          : { shell: scenarioShell, },
      },);
      /**
       Podman container name for this recording, derived from its unique staging folder.
       */
      const containerName = recordingContainerName(request.stagingDirectory,);
      /**
       Result of running the throwaway recording container.
       */
      const result = scenarioContainer?.serviceManager === 'systemd'
        ? await runSystemdRecordingContainer({
          args,
          containerName,
          castFileName: request.castFileName,
          ...scenarioContainer.beforeRecording === undefined
            ? {}
            : { preparationSteps: scenarioContainer.beforeRecording, },
          ...request.signal === undefined ? {} : { signal: request.signal, },
        },)
        : await runRecordingContainer({
          args,
          containerName,
          castFileName: request.castFileName,
          ...request.signal === undefined ? {} : { signal: request.signal, },
        },);
      if (result.code !== 0) {
        /**
         Missing-requirement report written by the container, when present.
         */
        const requirement = await readMissingContainerRequirementReport(join(
          request.stagingDirectory,
          'output',
        ),);
        if (requirement !== NO_MISSING_CONTAINER_REQUIREMENT) {
          throw new MissingContainerRequirementError({
            kind: requirement.kind,
            name: requirement.name,
            detail: requirement.detail,
          },);
        }
        /**
         Diagnostic text from the failed container run.
         */
        const detail = result.stderr
          .trim()
          || result.stdout
            .trim();
        /**
         How the container process ended.
         */
        const ending = result.signal === ''
          ? `exited ${String(result.code,)}`
          : `ended on ${result.signal}`;
        throw new RecordingEnvironmentError(
          `the recording container ${ending}: ${detail}`,
        );
      }
      return {
        castPath: join(
          request.stagingDirectory,
          'output',
          request.castFileName,
        ),
        imageReference,
      };
    },
  };
}
