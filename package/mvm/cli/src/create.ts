import { mkdir, } from 'node:fs/promises';
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { assertLocalNameIsFree, } from './assert-a-local-name-is-free.ts';
import {
  createSeedIso,
  NO_SEED_ISO,
} from './cloud-init.ts';
import {
  SHARED_DIR_NAME,
  validateName,
  VMS_DIR,
} from './config.ts';
import { domainXml, } from './domain-xml.ts';
import { exec, } from './exec.ts';
import {
  describeGuestAllocation,
  guestAllocation,
  guestOfImage,
} from './guest-allocation.ts';
import { chooseFileTransferRoute, } from './file-transfer-route.ts';
import { writeVmMeta, } from './meta.ts';
import type { NetworkMode, } from './network-mode.ts';
import {
  DEFAULT_IMAGE,
  resolveImage,
} from './registry.ts';
import type { CreatedMachine, } from './backend/types.ts';
import { qemuImg, } from './qemu-img.ts';
import { ensureTemplate, } from './template.ts';
import { waitForGuestAgent, } from './virsh-wait.ts';
import {
  defineVm,
  startVm,
} from './virsh.ts';
import {
  MACHINE_DISK_FILE_NAME,
  removeMachineFolder,
} from './vm-folder.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Windows post-boot provisioning

/**
 Sets the hostname on a running Windows VM via the QEMU guest agent.
 Windows VMs do not use cloud-init, so hostname must be configured
 after boot using PowerShell via guest-exec.
 
 @param hostname - Desired hostname
 
 @param name - VM name for guest agent addressing
 
 @example
 ```ts
 await setWindowsHostname({ name: 'win-01', hostname: 'win-01' });
 ```
 */
async function setWindowsHostname({
  hostname,
  name,
}: {
  readonly hostname: string;
  readonly name: string;
},): Promise<void> {
  /**
   Logger scoped to this helper so the rename invocation is namespaced.
   */
  const rl = tagged({
    tag: setWindowsHostname.name,
    l,
  },);
  rl.info(`setting Windows hostname to ${hostname}`,);
  /**
   Result of the `Rename-Computer` invocation; non-zero exit codes are logged but not fatal.
   */
  const result = await exec({
    name,
    words: [`Rename-Computer -NewName '${hostname}' -Force`,],
  },);
  if (result.exitCode
    !== 0) {
    rl.info(
      `hostname change returned exit code ${String(result.exitCode,)}: ${result.stderr}`,
    );
  }
}

//endregion Windows post-boot provisioning

//region Create

/**
 Creates a new VM from a template image and starts it.
 Resolves the image identifier through the built-in registry or custom template lookup.
 Registry images go through the download-and-template-bake pipeline;
 custom templates are used as backing files directly.
 
 For Linux guests, a cloud-init seed ISO configures hostname and autologin.
 For Windows guests, the hostname is set via guest agent after boot.
 
 @param image - Image identifier (defaults to `ubuntu`)

 @param memoryGiB - Memory the guest gets, in gibibytes, or omitted for the default
 
 @param name - VM name (alphanumeric, hyphens, underscores)
 
 @param network - Whether the guest gets a network device: `user` for QEMU user-mode
 networking, or `none` for a guest with no network device at all; omitted for today's
 user-mode interface
 
 @param vcpus - Virtual CPUs the guest gets, or omitted for the default

 @returns the line naming what the guest was allocated

 @throws Error on invalid name, unknown image, or disk creation failure

 @example
 ```ts
 await create({ name: 'dev-01' });
 await create({ image: 'fedora', name: 'build-box' });
 await create({ image: 'windows', name: 'win-test' });
 await create({ image: 'my-custom', name: 'special' });
 await create({ memoryGiB: 8, name: 'big', vcpus: 4 });
 await create({ name: 'isolated', network: 'none' });
 ```
 */
export async function create({
  image = DEFAULT_IMAGE,
  memoryGiB,
  name,
  network,
  vcpus,
}: {
  readonly image?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: NetworkMode;
  readonly vcpus?: number;
},): Promise<CreatedMachine> {
  validateName(name,);
  /**
   Logger scoped to this create call so step logs are namespaced.
   */
  const rl = tagged({
    tag: create.name,
    l,
  },);
  await assertLocalNameIsFree({ name, },);
  /**
   Per-VM scratch directory under {@link VMS_DIR}; holds disk, seed ISO, and shared dir.
   */
  const vmDir = join(
    VMS_DIR,
    name,
  );

  /**
   Resolved image record from registry or custom-template lookup; drives the rest of the pipeline.
   */
  const resolved = await resolveImage(image,);
  rl.info(`creating VM ${name} (image: ${image})`,);
  await mkdir(
    vmDir,
    { recursive: true, },
  );
  /**
   How far this create got, which decides what a create that never finished ends:
   nothing kept for a machine this create made and never defined, and nothing at
   all once the machine was ready.
   */
  const progress = {
    defined: false,
    ready: false,
  };
  /**
   Guard ending what a create that never finished leaves on this host.
   */
  await using _failedCreate = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (progress.ready)
        return;
      await discardAfterFailedCreate({
        defined: progress.defined,
        name,
        rl,
      },);
    },
  };

  /**
   Backing template path; registry images go through the bake pipeline, custom ones are used directly.
   */
  const templateImage = resolved.kind
    === 'registry'
    ? await ensureTemplate(resolved.spec,)
    : resolved.customTemplatePath;

  /**
   Guest config (osFamily, shell, etc.); falls back to {@link CUSTOM_GUEST_DEFAULTS} for custom templates.
   */
  const guest = guestOfImage({ resolved, });

  /**
   New VM's qcow2 path; created with the resolved template as a backing file.
   */
  const diskPath = join(
    vmDir,
    MACHINE_DISK_FILE_NAME,
  );
  /**
   The numbers and the disk this guest is allocated, read from one place so the
   line below and the domain cannot disagree.
   */
  const allocation = guestAllocation({
    guest,
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  });
  rl.info(`this guest gets ${describeGuestAllocation({ allocation, },)}`,);

  rl.info('creating disk from template image...',);
  await qemuImg({
    args: [
      'create',
      '-f',
      'qcow2',
      '-b',
      templateImage,
      '-F',
      'qcow2',
      diskPath,
      allocation.diskSize,
    ],
  },);

  /**
   How this VM's files will move: the virtiofs share, or the guest agent when libvirt finds no virtiofsd.
   Decided before the domain is defined, because a domain with a share it cannot serve does not start.
   */
  const fileTransfer = await chooseFileTransferRoute(vmDir,);
  /**
   Shared directory exposed to the guest via virtiofs; only created and attached when the share is used.
   */
  const sharedDir = join(
    vmDir,
    SHARED_DIR_NAME,
  );
  if (fileTransfer === 'virtiofs') {
    await mkdir(
      sharedDir,
      { recursive: true, },
    );
  }

  /**
   NoCloud seed ISO carrying the user-data and meta-data files for first-boot cloud-init; {@link NO_SEED_ISO} for Windows.
   */
  const seedIso = await createSeedIso({
    guest,
    name,
    sharedMount: fileTransfer === 'virtiofs',
    vmDir,
  },);
  /**
   Libvirt domain XML wiring the disk, seed ISO, and shared dir into a new VM definition.
   */
  const xml = domainXml({
    diskPath,
    memoryMiB: allocation.memoryMiB,
    name,
    ...(network === undefined ? {} : { network, }),
    osFamily: guest.osFamily,
    vcpus: allocation.vcpus,
    ...(fileTransfer === 'virtiofs' ? { sharedDir, } : {}),
    ...(seedIso !== NO_SEED_ISO ? { seedIsoPath: seedIso, } : {}),
  },);

  await defineVm({
    vmDir,
    xml,
  },);
  progress.defined = true;
  await writeVmMeta({
    fileTransfer,
    guest,
    image,
    vmDir,
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  },);
  await startVm({ name, },);
  await waitForGuestAgent({ name, },);

  // Windows VMs do not use cloud-init; set hostname via guest agent
  if (guest.osFamily
    === 'windows') {
    await setWindowsHostname({
      hostname: name,
      name,
    },);
  }
  rl.info(`VM ${name} is ready. Connect with: mvm shell ${name}`,);
  progress.ready = true;
  return { sizeLine: describeGuestAllocation({ allocation, },), };
}

/**
 Ends what a create that failed leaves on this host, and says which command ends
 the rest.

 A create makes its folder before it makes anything else, so every failure after
 that point leaves a folder behind. Before the domain is defined nothing but this
 create refers to it, and it goes. Once the domain is defined the folder holds the
 disk that definition points at, so it stays and the person is given the one
 command that removes both.

 @param defined - whether libvirt holds a definition of the machine

 @param name - VM name without the mvm- prefix

 @param rl - tagged logger the outcome is reported through

 @example
 ```ts
 await discardAfterFailedCreate({ defined: false, name: 'dev-01', rl });
 ```
 */
async function discardAfterFailedCreate({
  defined,
  name,
  rl,
}: {
  readonly defined: boolean;
  readonly name: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<void> {
  if (defined) {
    rl.info(
      `the failed create left VM ${name} defined and its folder on disk; \`mvm --backend libvirt destroy ${name}\` removes both`,
    );
    return;
  }
  try {
    await removeMachineFolder({
      name,
      rl,
    },);
  }
  catch (error) {
    // The create's own failure is the one a person has to read, so a folder that
    // could not be removed is reported instead of replacing that failure.
    rl.info(
      `the failed create could not remove its folder: ${String(error,)}`,
    );
  }
}

//endregion Create
