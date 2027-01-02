/**
 Bakes the template of one ReactOS nightly build.

 The build's boot CD installs itself with no key pressed (`reactos-boot-iso.ts`),
 its first logon puts the guest agent, the serial driver and the answers for three
 quiet devices in place and shuts the machine down (`reactos-first-logon-cd.ts`).
 Then the installed disk is started once more, on a throwaway layer, with a
 guest's own devices, and the template is published only after a command came
 back through the agent there.

 Every bake runs under a machine name and a folder of its own, so two creates that
 both find a new build never end each other's install, and the template is
 published without replacing a file of the same name: a guest's disk may already
 name it as its backing file.

 @module
 */

import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  IMAGES_DIR,
  REACTOS_DISK_SIZE,
  VM_PREFIX,
} from './config.ts';
import { runGuestCommand, } from './guest-exec.ts';
import {
  downloadIfMissing,
  ensureVirtioWin,
} from './image.ts';
import {
  GUEST_PROGRESS_BYTES,
  GUEST_STALL_MS,
} from './guest-disk-writes.ts';
import { qemuImg, } from './qemu-img.ts';
import {
  pictureOfFailure,
  ReactosBakeError,
} from './reactos-bake-failure.ts';
import { prepareReactosBootIso, } from './reactos-boot-iso.ts';
import type { ReactosBuild, } from './reactos-builds.ts';
import { firstLogonCd, } from './reactos-first-logon-cd.ts';
import {
  type CarriedFile,
  ensureReactosAgentPackage,
  unpackReactosAgent,
  unpackSerialDriver,
} from './reactos-guest-files.ts';
import type { ReactosImageSpec, } from './registry.ts';
import {
  REACTOS_INSTALL_DEADLINE_MS,
  REACTOS_VERIFY_AGENT_TIMEOUT_MS,
  reactosInstallTemplateDefinition,
  reactosVerifyTemplateDefinition,
} from './template-definition.ts';
import { templateBakeMachine, } from './template-bake-machine.ts';
import { waitForGuestAgent, } from './virsh-wait.ts';
import {
  defineVm,
  destroyVm,
  startVm,
  undefineVm,
  virsh,
} from './virsh.ts';
import {
  DEFAULT_SHUTDOWN_WAIT_LIMITS,
  type ShutdownWaitLimits,
  waitForShutdown,
} from './wait-for-a-guest-to-shut-down.ts';
import { writeCacheFileIntoPlace, } from './write-cache-file-into-place.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region The bake

/**
 Minutes a ReactOS install may stay quiet before it is given up. The install took
 176.2 s on 2026-12-18, and the failed installs of 2026-12-31 and 2027-01-01
 wrote 1.5 to 13.4 MB over 20 minutes, under the bake rate, so two minutes at
 that rate gives a stopped guest up long before the hour bound.
 */
const REACTOS_INSTALL_QUIET_MINUTES = 2;

/**
 How a ReactOS install is waited for: its own two-minute quiet window at the
 bake rate, with no least wait because it has no systemd to force a power-off.
 */
export const REACTOS_INSTALL_SHUTDOWN_LIMITS: ShutdownWaitLimits = {
  ...DEFAULT_SHUTDOWN_WAIT_LIMITS,
  leastMs: 0,
  progressBytes: Math.round((GUEST_PROGRESS_BYTES * REACTOS_INSTALL_QUIET_MINUTES) / (GUEST_STALL_MS / MS_PER_MINUTE)),
  stallMs: REACTOS_INSTALL_QUIET_MINUTES * MS_PER_MINUTE,
};

/**
 Unpacks the agent from its checked package.

 @param folder - the bake's own folder

 @returns the agent's files

 @example
 ```ts
 const agent = await agentFilesFor('/vms/template-bake-reactos-pid4321-1f2e3d4c');
 ```
 */
async function agentFilesFor(folder: string,): Promise<readonly CarriedFile[]> {
  return await unpackReactosAgent({
    folder: join(
      folder,
      'agent',
    ),
    packagePath: await ensureReactosAgentPackage(),
  },);
}

/**
 Unpacks the serial driver from the cached `virtio-win.iso`.

 @param folder - the bake's own folder

 @returns the driver's files

 @example
 ```ts
 const driver = await driverFilesFor('/vms/template-bake-reactos-pid4321-1f2e3d4c');
 ```
 */
async function driverFilesFor(folder: string,): Promise<readonly CarriedFile[]> {
  return await unpackSerialDriver({
    folder: join(
      folder,
      'driver',
    ),
    virtioWinIsoPath: await ensureVirtioWin(),
  },);
}

/**
 Downloads a build's archive into the bake's folder and patches its boot CD.

 @param build - the build

 @param folder - the bake's own folder

 @returns the patched boot CD

 @example
 ```ts
 const bootIso = await bootIsoFor({ build, folder });
 ```
 */
async function bootIsoFor({
  build,
  folder,
}: {
  readonly build: ReactosBuild;
  readonly folder: string;
},): Promise<string> {
  return await prepareReactosBootIso({
    archivePath: await downloadIfMissing({
      destPath: join(
        folder,
        build.archiveName,
      ),
      refresh: false,
      tag: bootIsoFor.name,
      integrity: 'reactos-nightly',
      url: build.archiveUrl,
    },),
    folder,
  },);
}

/**
 Installs a build onto an empty disk and waits for its first logon to shut the
 machine down.

 @param build - the build

 @param folder - the bake's own folder

 @param name - the bake's machine name without the mvm- prefix

 @returns the installed disk

 @throws {@link ReactosBakeError} when the install does not end in time

 @example
 ```ts
 const disk = await install({ build, folder, name });
 ```
 */
async function install({
  build,
  folder,
  name,
}: {
  readonly build: ReactosBuild;
  readonly folder: string;
  readonly name: string;
},): Promise<string> {
  /**
   The patched boot CD, the agent and the driver, fetched at once.
   */
  const [bootIsoPath, agentFiles, driverFiles,] = await Promise.all([
    bootIsoFor({
      build,
      folder,
    },),
    agentFilesFor(folder,),
    driverFilesFor(folder,),
  ],);
  /**
   The CD the first logon reads.
   */
  const firstLogonIsoPath = join(
    folder,
    'first-logon.iso',
  );
  await writeFile(
    firstLogonIsoPath,
    await firstLogonCd({
      agentFiles,
      driverFiles,
    },),
  );
  /**
   The disk ReactOS installs onto.
   */
  const diskPath = join(
    folder,
    'disk.qcow2',
  );
  await qemuImg({ args: [
    'create',
    '-f',
    'qcow2',
    diskPath,
    REACTOS_DISK_SIZE,
  ], },);
  await defineVm({
    vmDir: folder,
    xml: reactosInstallTemplateDefinition({
      bootIsoPath,
      diskPath,
      firstLogonIsoPath,
      name,
    },),
  },);
  await startVm({ name, },);
  try {
    await waitForShutdown({
      deadlineMs: REACTOS_INSTALL_DEADLINE_MS,
      limits: REACTOS_INSTALL_SHUTDOWN_LIMITS,
      name,
    },);
  }
  catch (error) {
    throw new ReactosBakeError({
      build,
      cause: error,
      picturePath: await pictureOfFailure({
        build,
        name,
      },),
      stage: 'its install did not shut itself down',
    },);
  }
  await undefineVm({ name, },);
  return diskPath;
}

/**
 Starts the installed disk once more on a throwaway layer with a guest's devices,
 and checks that a command comes back through the agent.

 @param build - the build

 @param diskPath - the installed disk

 @param folder - the bake's own folder

 @param name - the bake's machine name without the mvm- prefix

 @throws {@link ReactosBakeError} when the agent does not answer or the command fails

 @example
 ```ts
 await prove({ build, diskPath, folder, name });
 ```
 */
async function prove({
  build,
  diskPath,
  folder,
  name,
}: {
  readonly build: ReactosBuild;
  readonly diskPath: string;
  readonly folder: string;
  readonly name: string;
},): Promise<void> {
  /**
   The throwaway layer.
   */
  const layerPath = join(
    folder,
    'proof.qcow2',
  );
  await qemuImg({ args: [
    'create',
    '-f',
    'qcow2',
    '-b',
    diskPath,
    '-F',
    'qcow2',
    layerPath,
    REACTOS_DISK_SIZE,
  ], },);
  await defineVm({
    vmDir: folder,
    xml: reactosVerifyTemplateDefinition({
      diskPath: layerPath,
      name,
    },),
  },);
  await startVm({ name, },);
  try {
    await waitForGuestAgent({
      name,
      timeoutMs: REACTOS_VERIFY_AGENT_TIMEOUT_MS,
    },);
    /**
     What `ver` answered.
     */
    const answer = await runGuestCommand({
      command: 'ver',
      domain: `${VM_PREFIX}${name}`,
      osFamily: 'reactos',
      shell: 'cmd.exe',
    },);
    if ((answer.exitCode !== 0) || (!answer.stdout
      .includes('ReactOS',))) {
      throw new Error(`\`ver\` answered status ${String(answer.exitCode,)} with ${JSON.stringify(answer.stdout,)}`,);
    }
  }
  catch (error) {
    throw new ReactosBakeError({
      build,
      cause: error,
      picturePath: await pictureOfFailure({
        build,
        name,
      },),
      stage: 'the installed system did not answer through the guest agent',
    },);
  }
  await destroyVm({ name, },);
  await undefineVm({ name, },);
}

/**
 Bakes one build's template and publishes it, keeping a template of the same name
 that is already there.

 @param build - the build

 @param spec - the ReactOS image

 @returns the template's path

 @throws {@link ReactosBakeError} when the build does not install or does not answer

 @throws Error when a download, an unpack or a host tool fails

 @example
 ```ts
 const template = await bakeReactosTemplate({ build, spec: IMAGES.reactos });
 ```
 */
export async function bakeReactosTemplate({
  build,
  spec,
}: {
  readonly build: ReactosBuild;
  readonly spec: ReactosImageSpec;
},): Promise<string> {
  /**
   Logger scoped to this bake.
   */
  const rl = tagged({
    tag: bakeReactosTemplate.name,
    l,
  },);
  /**
   This bake's own machine, stopped and removed however the bake ends.
   */
  await using machine = await templateBakeMachine({
    image: 'reactos',
    rl,
  },);
  /**
   The bake machine's name and its folder.
   */
  const {
    folder,
    name,
  } = machine;
  rl.info(`installing ReactOS build ${build.id} for a template in ${name}; one install took about three minutes on the machine it was measured on`,);
  /**
   The installed disk.
   */
  const diskPath = await install({
    build,
    folder,
    name,
  },);
  rl.info(`ReactOS build ${build.id} installed; starting it once with a guest's devices`,);
  await prove({
    build,
    diskPath,
    folder,
    name,
  },);
  /**
   Where the template is published.
   */
  const templatePath = join(
    IMAGES_DIR,
    `${spec.templateFilePrefix}${build.id}.qcow2`,
  );
  /**
   Whether this bake published it or found it already there.
   */
  const outcome = await writeCacheFileIntoPlace({
    destPath: templatePath,
    replace: false,
    write: async function convertInstalledDisk(temporaryPath,) {
      await qemuImg({ args: [
        'convert',
        '-O',
        'qcow2',
        diskPath,
        temporaryPath,
      ], },);
    },
  },);
  rl.info(
    (outcome === 'published')
      ? `ReactOS template saved to ${templatePath}`
      : `another create published ${templatePath} first, so this bake's copy was discarded`,
  );
  return templatePath;
}

//endregion The bake
