/**
 The invented recording identity and the container arguments built from it.

 Kept apart from the Podman process runner so tests can check every boundary
 rule (no network, invented variables, fixed paths) without starting a
 container, and so later environments share the same invented identity.
 */

import { join, } from 'node:path';

import {
  containerLimitArguments,
  type ContainerLimits,
} from '@monochromatic-dev/container-limit-core/ts';

import {
  containerRequirementArguments,
  type ContainerRequirements,
} from './container-requirements.ts';
import {
  SYSTEMD_CONTAINER_PODMAN_ARGUMENTS,
  SYSTEMD_CONTAINER_START_COMMAND,
} from './container-service-manager-commands.ts';
import {
  INVENTED_IDENTITY,
  INVENTED_RUNTIME_DIRECTORY,
} from './invented-recording-identity.ts';
import {
  recordingContainerName,
} from './recording-container-name.ts';
import {
  recordedShellOf,
  type RecordedShellName,
} from './recorded-shell.ts';
import type { Scenario, } from './scenario.ts';

export {
  INVENTED_IDENTITY,
  INVENTED_RUNTIME_DIRECTORY,
} from './invented-recording-identity.ts';

/**
 Default container bounds.

 Bounded per repository rule HXR. The sample recording's cast events totalled
 about 0.11 s (package README), so 1 GiB and two CPUs leave room for Node,
 asciinema and the shell while keeping a runaway recording bounded. The
 process limit counts threads too: systemd, Node and PowerShell together
 reached 256 on 2026-12-31 while recording `secret-store`.
 */
export const DEFAULT_CONTAINER_LIMITS: ContainerLimits = {
  memory: '1g',
  cpus: 2,
  pidsLimit: 1_024,
};

/**
 Container user id the image creates for the invented user.

 The rootless container runs with `--userns=keep-id:uid=1000,gid=1000`, so this
 container id owns the host's staging output folder and matches the image's
 `recorder` account.
 */
export const INVENTED_CONTAINER_UID = 1_000;

/**
 Container group id paired with {@link INVENTED_CONTAINER_UID}.
 */
export const INVENTED_CONTAINER_GID = 1_000;

/**
 Executable mode for the staged CLI copy inside the recording input folder.
 */
export const STAGED_COMMAND_MODE = 0o755;

/**
 What the recorder asks an environment to record.

 `stagingDirectory` is a host folder the environment may fill: it stages the
 scenario, the built recorder bundle and the built CLI for read-only mounting,
 and receives the `.cast` in a writable folder.
 */
export type EnvironmentRecordingRequest = {
  readonly scenario: Scenario;
  readonly scenarioFilePath: string;
  readonly cliExecutablePath: string;
  readonly commandName: string;
  readonly commandAliases?: readonly string[];
  readonly castFileName: string;
  readonly stagingDirectory: string;
  readonly recorderBundlePath: string;
  readonly image?: string;
  readonly limits?: ContainerLimits;
  readonly installInHome?: boolean;
  readonly stagePackageSource?: boolean;
  readonly signal?: AbortSignal;
  /**
   Built `async-prompt` staged beside the recorded program; defaults to the one
   of the checkout that holds the recorder bundle.
   */
  readonly promptProgramPath?: string;
};

/**
 What an environment returns after a recording finishes.
 */
export type EnvironmentRecordingResult = {
  readonly castPath: string;
  readonly imageReference: string;
};

/**
 The seam later environments (stand-in services, sample hardware, virtual
 machines) implement beside the Podman container environment.
 */
export type RecordingEnvironment = {
  readonly name: string;
  readonly recordScenario: (
    request: EnvironmentRecordingRequest,
  ) => Promise<EnvironmentRecordingResult>;
};

/**
 Whether a value is a safe single command name (no path separator).

 @param name - candidate command name

 @returns whether the name can be staged as one file in the input bin folder

 @example
 ```ts
 isSafeCommandName('terminal-recorder'); // true
 isSafeCommandName('../escape'); // false
 ```
 */
export function isSafeCommandName(name: string,): boolean {
  if (name.length === 0)
    return false;
  for (const character of name) {
    /**
     Whether this character may appear in a staged command file name.
     */
    const safe = ((character >= 'a') && (character <= 'z'))
      || ((character >= 'A') && (character <= 'Z'))
      || ((character >= '0') && (character <= '9'))
      || (character === '-')
      || (character === '_')
      || (character === '.');
    if (!safe)
      return false;
  }
  return (name !== '.') && (name !== '..');
}

/**
 Builds the `podman run` arguments for one recording.

 Kept pure so tests can check every boundary rule without starting a
 container: no network, a read-only root, the invented identity, only
 invented environment variables, the input mounted read-only and the output
 mounted writable at invented paths.

 @param image - image name passed to Podman
 
 @param imageReference - digest-qualified image reference recorded in the cast
 
 @param stagingDirectory - host staging folder holding input and output
 
 @param castFileName - cast file name written in the output folder
 
 @param limits - container memory, CPU and process bounds

 @param container - extra rights the scenario asks for, absent for none

 @param shell - shell the scenario names, or absent for bash

 @returns the complete argument list after the `podman` program name

 @example
 ```ts
 const args = buildPodmanRunArguments({ image, imageReference, stagingDirectory, castFileName, limits });
 ```
 */
export function buildPodmanRunArguments({
  image,
  imageReference,
  stagingDirectory,
  castFileName,
  limits,
  container,
  shell,
}: {
  readonly image: string;
  readonly imageReference: string;
  readonly stagingDirectory: string;
  readonly castFileName: string;
  readonly limits: ContainerLimits;
  readonly container?: ContainerRequirements;
  readonly shell?: RecordedShellName;
},): readonly string[] {
  /**
   Executable path the recorded shell uses, also exported as SHELL.
   */
  /**
   Shell entry the scenario names, or the default bash entry.
   */
  const recordedShell = recordedShellOf(shell,);
  /**
   Executable path recorded as the container's SHELL variable.
   */
  const shellExecutable = recordedShell.executable;
  /**
   Host input folder mounted read-only inside the container.
   */
  const inputDirectory = join(
    stagingDirectory,
    'input',
  );
  /**
   Host output folder mounted writable inside the container.
   */
  const outputDirectory = join(
    stagingDirectory,
    'output',
  );
  /**
   Container user specification matching the image account.
   */
  const containerUser =
    `${String(INVENTED_CONTAINER_UID,)}:${String(INVENTED_CONTAINER_GID,)}`;
  /**
   Rootless user namespace mapping keeping the container uid equal to the account.
   */
  const userNamespace =
    `--userns=keep-id:uid=${String(INVENTED_CONTAINER_UID,)},gid=${String(INVENTED_CONTAINER_GID,)}`;
  /**
   Writable home mount for the throwaway invented home.
   */
  const homeMount = `${INVENTED_IDENTITY.home}:rw,mode=1777`;
  /**
   Read-only input mount path inside the container.
   */
  const inputMount = `${inputDirectory}:/recording/input:ro`;
  /**
   Writable output mount path inside the container.
   */
  const outputMount = `${outputDirectory}:/recording/output:rw`;
  /**
   Options shared by both container modes after the user choice.
   */
  const sharedOptions: readonly string[] = [
    '--hostname',
    INVENTED_IDENTITY.hostname,
    ...containerLimitArguments(limits,),
    '--env',
    `HOME=${INVENTED_IDENTITY.home}`,
    '--env',
    `USER=${INVENTED_IDENTITY.user}`,
    '--env',
    `LOGNAME=${INVENTED_IDENTITY.user}`,
    '--env',
    `SHELL=${shellExecutable}`,
    '--env',
    `XDG_RUNTIME_DIR=${INVENTED_RUNTIME_DIRECTORY}`,
    '--env',
    'TERM=xterm-256color',
    '--env',
    'LANG=C.UTF-8',
    '--env',
    'PATH=/recording/input/bin:/usr/local/bin:/usr/bin:/bin',
    '--env',
    `RECORDING_IMAGE=${imageReference}`,
    // bat shows a sample file in the terminal's own colors, without its frame and without a pager.
    '--env',
    'BAT_THEME=ansi',
    '--env',
    'BAT_STYLE=plain',
    '--env',
    'BAT_PAGER=',
    '--tmpfs',
    homeMount,
    '--tmpfs',
    '/tmp:rw,mode=1777',
    '--volume',
    inputMount,
    '--volume',
    outputMount,
    '--workdir',
    INVENTED_IDENTITY.home,
  ];
  if (container?.serviceManager === 'systemd') {
    return [
      'run',
      '--detach',
      '--rm',
      '--name',
      recordingContainerName(stagingDirectory,),
      '--network=none',
      ...SYSTEMD_CONTAINER_PODMAN_ARGUMENTS,
      ...containerRequirementArguments(container,),
      userNamespace,
      '--user',
      '0:0',
      ...sharedOptions,
      '--entrypoint',
      '/bin/sh',
      image,
      '-c',
      SYSTEMD_CONTAINER_START_COMMAND,
    ];
  }
  return [
    'run',
    '--rm',
    '--name',
    recordingContainerName(stagingDirectory,),
    '--network=none',
    '--read-only',
    ...containerRequirementArguments(container,),
    userNamespace,
    '--user',
    containerUser,
    ...sharedOptions,
    image,
    '/usr/local/bin/node',
    '/recording/input/recorder.mjs',
    'run-in-container',
    '--scenario',
    '/recording/input/scenario.ts',
    '--cast',
    `/recording/output/${castFileName}`,
  ];
}
