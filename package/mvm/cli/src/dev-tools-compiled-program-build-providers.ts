/**
 The providers that build a compiled dev-tools program in a container of the
 target image's base: a Google Cloud machine with Podman, and Beam's container
 sandbox when Google Cloud built nothing.

 This module is loaded only when a real build runs, never when the cache module
 loads, so it cannot join the import cycle between the recipe and the backends.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { beamBaseImageId, } from './backend/beam-container/cachyos-plain-image.ts';
import { beamContainerCreateFromImageId, } from './backend/beam-container/create.ts';
import {
  beamContainerExec,
  beamContainerPull,
} from './backend/beam-container/exec.ts';
import { beamContainerDestroy, } from './backend/beam-container/lifecycle.ts';
import { gcloudCreate, } from './backend/gcloud/create.ts';
import { gcloudDestroy, } from './backend/gcloud/destroy-and-list.ts';
import {
  gcloudPull,
  gcloudPush,
} from './backend/gcloud/scp.ts';
import { gcloudExec, } from './backend/gcloud/ssh.ts';
import type { BackendKind, } from './backend/types.ts';
import { compiledProgramArchivePathOf, } from './dev-tools-compiled-program-build-script.ts';
import type { DevToolsCompiledProgramInput, } from './dev-tools-compiled-program-key.ts';

/**
 One provider that makes a build container or machine, runs the build script,
 fetches the finished archive and destroys it.
 */
export type CompiledProgramBuildProvider = {
  /**
   Backend kind named in a machine-may-still-stand sentence.
   */
  readonly kind: BackendKind;
  /**
   Provider word for failure messages.
   */
  readonly name: string;
  /**
   Makes a fresh container or machine of the exact base image.
   */
  readonly create: (input: {
    readonly baseImage: string;
    readonly name: string;
    readonly program: DevToolsCompiledProgramInput;
  },) => Promise<void>;
  /**
   Runs the build script inside the base container and leaves the archive at
   the program's archive path.
   */
  readonly build: (input: {
    readonly baseImage: string;
    readonly name: string;
    readonly program: DevToolsCompiledProgramInput;
    readonly script: string;
    readonly scriptPath: string;
  },) => Promise<void>;
  /**
   Fetches the finished archive bytes.
   */
  readonly fetch: (input: {
    readonly name: string;
    readonly program: DevToolsCompiledProgramInput;
  },) => Promise<Buffer>;
  /**
   Destroys the container or machine and answers only when it is gone.
   */
  readonly destroy: (input: { readonly name: string; },) => Promise<void>;
};

//region Constants

/**
 Logger root for this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Virtual CPUs each build container or machine gets, so a whole Git or OpenSSH
 build finishes in the least price times time.
 */
const BUILD_VCPUS = 8;

/**
 Memory in gibibytes each build container or machine gets.
 */
const BUILD_MEMORY_GIB = 8;

/**
 Bounds of the build container on a machine rented for it alone: everything the
 machine was asked to have, since nothing else runs there.

 @returns the option words of `podman run`

 @example
 ```ts
 limitArgumentsOnARentedMachine(); // ['--cpus', '8', '--memory', '8g']
 ```
 */
function limitArgumentsOnARentedMachine(): readonly string[] {
  return [
    '--cpus',
    String(BUILD_VCPUS,),
    '--memory',
    `${String(BUILD_MEMORY_GIB,)}g`,
  ];
}

/**
 Script a Google Cloud machine runs before its build container to install
 Podman when it is missing.
 */
const INSTALL_PODMAN_SCRIPT = [
  'set -eu',
  'if ! command -v podman >/dev/null 2>&1; then',
  '  sudo --non-interactive -- apt-get --option Acquire::Retries=2 update -qq',
  '  sudo --non-interactive -- env DEBIAN_FRONTEND=noninteractive apt-get --option Acquire::Retries=2 --yes --no-install-recommends install podman >/dev/null',
  'fi',
].join('\n',);

//endregion Constants

//region Helpers

/**
 Fails when a command run in a build container or machine ended nonzero.

 @param answer - exit code and both streams of the command

 @param program - program being built

 @param provider - provider whose command ran

 @throws Error naming the failed program and the command's error output
 */
function assertBuildCommandSucceeded({
  answer,
  program,
  provider,
}: {
  readonly answer: {
    readonly exitCode: number;
    readonly stderr: string;
    readonly stdout: string;
  };
  readonly program: DevToolsCompiledProgramInput;
  readonly provider: string;
},): void {
  if (answer.exitCode === 0)
    return;
  /**
   The command's own error output, trimmed.
   */
  const said = `${answer.stderr}${answer.stdout}`.trim();
  throw new Error(
    `${provider} could not build ${program.name} ${program.release}: the build command exited ${String(answer.exitCode,)}${(said === '') ? '' : `: ${said}`}`,
  );
}

//endregion Helpers

//region Providers

/**
 The Beam container provider: builds the base image at Beam, makes a sandbox
 from it, runs the script, pulls the archive with `beam container cp`, and stops
 the sandbox.
 */
const beamContainerBuildProvider: CompiledProgramBuildProvider = {
  kind: 'beam-container',
  name: 'beam-container',
  async create({
    baseImage,
    name,
    program,
  },) {
    /**
     Beam's ID of an image of the exact base image reference.
     */
    const imageId = await beamBaseImageId({ baseImage, },);
    await beamContainerCreateFromImageId({
      forOneCommand: true,
      imageId,
      memoryGiB: BUILD_MEMORY_GIB,
      name,
      vcpus: BUILD_VCPUS,
    },);
    tagged({
      tag: 'beamContainerBuildProvider.create',
      l,
    },)
      .info(`building ${program.name} ${program.release} in a Beam container of ${baseImage}`,);
  },
  async build({
    name,
    program,
    script,
  },) {
    /**
     Script encoded so the command line names no compiler word.
     */
    const encodedBytes = Buffer.from(
      script,
      'utf8',
    );
    /**
     Script encoded as base64 text.
     */
    const encoded = encodedBytes.toString('base64',);
    /**
     What the sandbox's build command answered.
     */
    const answer = await beamContainerExec({
      name,
      words: [
        'sh',
        '-c',
        `printf '%s' '${encoded}' | base64 --decode | sh -`,
      ],
    },);
    assertBuildCommandSucceeded({
      answer,
      program,
      provider: beamContainerBuildProvider.name,
    },);
  },
  async fetch({
    name,
    program,
  },) {
    return await beamContainerPull({
      guestPath: compiledProgramArchivePathOf(program.name,),
      name,
    },);
  },
  async destroy({ name, },) {
    await beamContainerDestroy({ word: name, },);
  },
};

/**
 The provider asked first, a Google Cloud machine with Podman: makes a Google Cloud
 machine, pushes the build script, runs it in a Podman container of the exact
 base image, copies the archive out with `podman cp`, pulls it with
 `gcloudPull`, and destroys the machine.
 */
const gcloudPodmanBuildProvider: CompiledProgramBuildProvider = {
  kind: 'gcloud',
  name: 'gcloud machine with podman',
  async create({
    name,
    program,
  },) {
    await gcloudCreate({
      forOneCommand: true,
      memoryGiB: BUILD_MEMORY_GIB,
      name,
      vcpus: BUILD_VCPUS,
    },);
    /**
     What installing Podman answered.
     */
    const installed = await gcloudExec({
      name,
      words: [
        'sh',
        '-c',
        INSTALL_PODMAN_SCRIPT,
      ],
    },);
    assertBuildCommandSucceeded({
      answer: installed,
      program,
      provider: gcloudPodmanBuildProvider.name,
    },);
    tagged({
      tag: 'gcloudPodmanBuildProvider.create',
      l,
    },)
      .info(`building ${program.name} ${program.release} in a Podman container on a Google Cloud machine`,);
  },
  async build({
    baseImage,
    name,
    program,
    scriptPath,
  },) {
    await gcloudPush({
      guestPath: '/home/ubuntu/mvm-compiled-build.sh',
      hostPath: scriptPath,
      name,
    },);
    /**
     Name of the Podman container the build runs in, kept so its archive can be
     copied out before the machine ends.
     */
    const containerName = 'mvm-compiled-build';
    /**
     Words that run the build script in a container of the base image.
     */
    const buildInContainer = [
      'podman',
      'run',
      ...limitArgumentsOnARentedMachine(),
      '--name',
      containerName,
      '--volume',
      '/home/ubuntu/mvm-compiled-build.sh:/mvm-compiled-build.sh:ro',
      baseImage,
      'sh',
      '/mvm-compiled-build.sh',
    ];
    /**
     What running the build container answered.
     */
    const ran = await gcloudExec({
      name,
      words: [
        'sudo',
        '--non-interactive',
        '--',
        ...buildInContainer,
      ],
    },);
    assertBuildCommandSucceeded({
      answer: ran,
      program,
      provider: gcloudPodmanBuildProvider.name,
    },);
    /**
     Copies the archive from the container into the login account's home.
     */
    const copyScript = [
      'set -eu',
      'mkdir --parents /home/ubuntu/mvm-compiled-out',
      `podman cp ${containerName}:${compiledProgramArchivePathOf(program.name,)} /home/ubuntu/mvm-compiled-out/archive.tar.gz`,
      'chmod --recursive a+rX /home/ubuntu/mvm-compiled-out',
    ].join('\n',);
    /**
     What copying the archive out answered.
     */
    const copied = await gcloudExec({
      name,
      words: [
        'sudo',
        '--non-interactive',
        '--',
        'sh',
        '-c',
        copyScript,
      ],
    },);
    assertBuildCommandSucceeded({
      answer: copied,
      program,
      provider: gcloudPodmanBuildProvider.name,
    },);
  },
  async fetch({ name, },) {
    return await gcloudPull({
      guestPath: '/home/ubuntu/mvm-compiled-out/archive.tar.gz',
      name,
    },);
  },
  async destroy({ name, },) {
    await gcloudDestroy({ word: name, },);
  },
};

/**
 The providers a build tries, in order: a Google Cloud machine with Podman, then
 Beam's container sandbox.

 @returns build providers in the order tried

 @example
 ```ts
 const providers = compiledProgramBuildProviders();
 ```
 */
export function compiledProgramBuildProviders(): readonly CompiledProgramBuildProvider[] {
  return [
    gcloudPodmanBuildProvider,
    beamContainerBuildProvider,
  ];
}

//endregion Providers
