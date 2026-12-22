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
  NO_MISSING_CONTAINER_REQUIREMENT,
  readMissingContainerRequirementReport,
} from './container-requirement-report.ts';
import {
  buildPodmanRunArguments,
  DEFAULT_CONTAINER_LIMITS,
  DEFAULT_RECORDING_IMAGE,
  type EnvironmentRecordingResult,
  type RecordingEnvironment,
} from './environment-arguments.ts';
import {
  resolveImageReference,
  runPodman,
  stageInputs,
} from './environment-process.ts';
import {
  MissingContainerRequirementError,
  RecordingEnvironmentError,
} from './errors.ts';

export {
  buildPodmanRunArguments,
  DEFAULT_CONTAINER_LIMITS,
  DEFAULT_RECORDING_IMAGE,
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
  resolveImageReference,
} from './environment-process.ts';

/**
 Creates the Podman container recording environment.

 @param image - image name or reference; defaults to the built recording image
 
 @param limits - container memory, CPU and process bounds

 @returns a {@link RecordingEnvironment} that runs recordings in Podman

 @example
 ```ts
 const environment = createPodmanRecordingEnvironment();
 const result = await environment.recordScenario(request);
 ```
 */
export function createPodmanRecordingEnvironment({
  image = DEFAULT_RECORDING_IMAGE,
  limits = DEFAULT_CONTAINER_LIMITS,
}: {
  readonly image?: string;
  readonly limits?: ContainerLimits;
} = {},): RecordingEnvironment {
  return {
    name: 'podman-container',
    async recordScenario(request,): Promise<EnvironmentRecordingResult> {
      if ((process.platform !== 'linux') || (process.arch !== 'x64')) {
        throw new RecordingEnvironmentError(
          `terminal recordings run only on Linux x64, as the node-pty vet requires; this host is ${process.platform} ${process.arch}`,
        );
      }
      /**
       Image name selected by the request or the environment default.
       */
      const imageName = request.image ?? image;
      /**
       Digest-qualified image reference recorded in the cast header.
       */
      const imageReference = await resolveImageReference(imageName,);
      await stageInputs(request,);
      /**
       Container rights requested by the scenario, absent when none.
       */
      const { container: scenarioContainer, } = request.scenario;
      /**
       System files and writable folders requested by the scenario.
       */
      const { systemPaths: declaredSystemPaths, } = request.scenario;
      /**
       Checked system paths, or an empty list when the scenario declared none.
       */
      const scenarioSystemPaths = declaredSystemPaths ?? [];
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
        systemPaths: scenarioSystemPaths,
      },);
      /**
       Result of running the throwaway recording container.
       */
      const result = await runPodman({
        args,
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
