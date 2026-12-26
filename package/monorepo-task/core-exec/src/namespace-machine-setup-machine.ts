/**
 The rest of what `.github/actions/namespace-machine-setup` gives a Namespace machine: a runtime folder, the Ubuntu
 packages a GitHub machine has, and the TUN device the container jobs need.

 Imports only `node:` modules and sibling files that do, because the action runs right after checkout with the runner's
 Node and no installed dependencies.

 @module
 */

import {
  appendToRunnerFile,
  runProgram,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';

//region What a GitHub machine has and what containers need

/**
 Ubuntu packages a GitHub machine has and this Namespace image lacks for the jobs this action prepares. The sound library
 of the music player builds for Windows only where `ninja` answers: its build script then hands CMake that generator, and
 CMake looks for Visual Studio otherwise (run 51965926356).
 */
const BASE_APT_PACKAGES: readonly string[] = [
  'ninja-build',
  'strace',
];

/**
 Ubuntu packages the container features need: Podman, its runtime and filesystem layers, its user namespace helper and
 its network helpers. Podman build asks for slirp4netns unless a privilege makes another helper usable (run 52000722095).
 */
const CONTAINER_APT_PACKAGES: readonly string[] = [
  'podman',
  'crun',
  'fuse-overlayfs',
  'uidmap',
  'passt',
  'slirp4netns',
];

/**
 Major number of the universal TUN/TAP device, as the kernel's device table gives it (`Documentation/admin-guide/devices.txt`).
 */
const TUN_MAJOR = '10';

/**
 Minor number of the universal TUN/TAP device in the kernel's device table.
 */
const TUN_MINOR = '200';

/**
 Mode the TUN device gets so every account in the job's container can open it.
 */
const TUN_MODE = '0666';

/**
 The Namespace feature label that lets a container create a TUN device and start bubblewrap or a container build.
 */
const PRIVILEGED_CONTAINER_LABEL = 'namespace-features:container.privileged=true';

//endregion

/**
 Gives the job a runtime folder when `XDG_RUNTIME_DIR` is unset, as GitHub's machines do and Namespace's does not, and
 publishes the variable to the later steps through `GITHUB_ENV`.

 @param identity - The runner's account and group identifiers

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With the status of the failed `install` or when `GITHUB_ENV` is unset

 @example
 ```ts
 await giveRuntimeFolder({ identity: userInfo(), cwd: process.cwd(), },);
 ```
 */
export async function giveRuntimeFolder({
  identity,
  cwd,
}: {
  readonly identity: {
    readonly uid: number;
    readonly gid: number;
  };
  readonly cwd: string;
},): Promise<void> {
  /**
   The runtime folder variable the job already has, empty when it has none.
   */
  const existingRuntime = process.env
    .XDG_RUNTIME_DIR
    ?? '';
  if (existingRuntime !== '') return;
  /**
   The runtime folder of the job's account.
   */
  const runtime = `/run/user/${String(identity.uid,)}`;
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'install',
      '--directory',
      `--owner=${String(identity.uid,)}`,
      `--group=${String(identity.gid,)}`,
      '--mode=0700',
      runtime,
    ],
    cwd,
  },);
  await appendToRunnerFile({
    variable: 'GITHUB_ENV',
    text: `XDG_RUNTIME_DIR=${runtime}\n`,
  },);
  say(`namespace-machine-setup: set XDG_RUNTIME_DIR=${runtime} for the later steps of this job`,);
}

/**
 Installs the Ubuntu packages the Namespace image lacks: the base ones every prepared job gets, and the container ones
 when the job asks for containers.

 @param containers - Whether the job builds or runs containers

 @param cwd - The checkout the step runs in

 @throws {@link StepExitError} With `apt-get`'s own status when the update or install fails

 @example
 ```ts
 await installUbuntuPackages({ containers: true, cwd: process.cwd(), },);
 ```
 */
export async function installUbuntuPackages({
  containers,
  cwd,
}: {
  readonly containers: boolean;
  readonly cwd: string;
},): Promise<void> {
  /**
   Every package this job asked the step to install.
   */
  const packages = [
    ...BASE_APT_PACKAGES,
    ...(containers ? CONTAINER_APT_PACKAGES : []),
  ];
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      'update',
    ],
    cwd,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      'install',
      '--yes',
      '--no-install-recommends',
      ...packages,
    ],
    cwd,
  },);
  say(`namespace-machine-setup: installed Ubuntu packages ${packages.join(' ',)}`,);
}

/**
 Says in one line that the containers this job asked for cannot work without the Namespace feature label.

 @example
 ```ts
 sayContainersNeedTheLabel();
 ```
 */
function sayContainersNeedTheLabel(): void {
  say(`::warning::namespace-machine-setup: this job asks for containers, but /dev/net/tun could not be created or made writable, so bwrap and podman build cannot work; give the job the label ${PRIVILEGED_CONTAINER_LABEL}`,);
}

/**
 Makes `/dev/net/tun` ready for the job's containers: the device is created character-device major 10 minor 200 and made
 writable by every account. When the machine lacks the feature label, the one line names that label and the two programs
 that will not work.

 @param cwd - The checkout the step runs in

 @example
 ```ts
 await makeTunDevice({ cwd: process.cwd(), },);
 ```
 */
export async function makeTunDevice({ cwd }: { readonly cwd: string; },): Promise<void> {
  /**
   Whether creating the folder failed.
   */
  const folder = await runProgram({
    file: 'sudo',
    args: [
      'mkdir',
      '--parents',
      '/dev/net',
    ],
    cwd,
  },);
  if (folder.status !== 0) {
    sayContainersNeedTheLabel();
    return;
  }
  /**
   Whether the device is already a character device.
   */
  const present = await runProgram({
    file: 'sudo',
    args: [
      'test',
      '-c',
      '/dev/net/tun',
    ],
    captureStdout: true,
    captureStderr: true,
    cwd,
  },);
  if (present.status !== 0) {
    /**
     Whether creating the device failed.
     */
    const created = await runProgram({
      file: 'sudo',
      args: [
        'mknod',
        `--mode=${TUN_MODE}`,
        '/dev/net/tun',
        'c',
        TUN_MAJOR,
        TUN_MINOR,
      ],
      cwd,
    },);
    if (created.status !== 0) {
      sayContainersNeedTheLabel();
      return;
    }
  }
  /**
   Whether making the device world-writable failed.
   */
  const writable = await runProgram({
    file: 'sudo',
    args: [
      'chmod',
      TUN_MODE,
      '/dev/net/tun',
    ],
    cwd,
  },);
  if (writable.status !== 0) {
    sayContainersNeedTheLabel();
    return;
  }
  say('namespace-machine-setup: /dev/net/tun is ready for containers',);
}
