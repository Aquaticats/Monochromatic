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
import {
  describeGuestAllocation,
  guestAllocation,
  guestOfImage,
  reactosMemoryNotes,
} from './guest-allocation.ts';
import {
  diskBusOf,
  fileTransferRouteFor,
} from './guest-family-devices.ts';
import { writeVmMeta, } from './meta.ts';
import { nameTheGuest, } from './name-the-guest.ts';
import type { NetworkMode, } from './network-mode.ts';
import {
  DEFAULT_IMAGE,
  type OsFamily,
  resolveImage,
} from './registry.ts';
import type { CreatedMachine, } from './backend/types.ts';
import { qemuImg, } from './qemu-img.ts';
import { checkGuestPlacement, } from './session-daemon-placement.ts';
import {
  defaultScreenOf,
  refuseReactosWithoutScreen,
  type ScreenMode,
} from './screen-mode.ts';
import { templateForCreate, } from './template.ts';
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

//region Create

/**
 Creates a new VM from a template image and starts it.
 Resolves the image identifier through the built-in registry or custom template lookup.
 Registry images go through the download-and-template-bake pipeline;
 custom templates are used as backing files directly.
 
 For Linux guests, a cloud-init seed ISO configures hostname and autologin.
 For Windows and ReactOS guests, the hostname is set via guest agent after boot
 (`name-the-guest.ts`). A ReactOS create first finds the newest nightly build of
 ReactOS's `master` and bakes its template when it is not here yet
 (`reactos-templates.ts`).
 
 @param backingTemplatePath - qcow2 template a caller already holds, used as the
 guest's backing file instead of the image's own resolved template

 @param image - Image identifier (defaults to `ubuntu`)

 @param memoryGiB - Memory the guest gets, in gibibytes, or omitted for the default
 
 @param name - VM name (alphanumeric, hyphens, underscores)
 
 @param network - Whether the guest gets a network device: `user` for QEMU user-mode
 networking, or `none` for a guest with no network device at all; omitted for today's
 user-mode interface
 
 @param screen - whether the guest gets a video card, or omitted for its family's
 default: on for Windows and ReactOS, off for Linux

 @param vcpus - Virtual CPUs the guest gets, or omitted for the default

 @returns the line naming what the guest was allocated, and for ReactOS the build
 it was made from and any build or list that failed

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
  backingTemplatePath,
  image = DEFAULT_IMAGE,
  memoryGiB,
  name,
  network,
  screen,
  vcpus,
}: {
  readonly backingTemplatePath?: string;
  readonly image?: string;
  readonly memoryGiB?: number;
  readonly name: string;
  readonly network?: NetworkMode;
  readonly screen?: ScreenMode;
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
  refuseReactosWithoutScreen({
    osFamily: guestOfImage({ resolved, },)
      .osFamily,
    ...((screen === undefined) ? {} : { screen, }),
  },);
  await checkGuestPlacement();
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
   Backing template path; registry images go through the bake pipeline, custom ones are used directly,
   and a caller that already holds its own qcow2 template, such as the local run-commit port, uses that.
   */
  const template = (backingTemplatePath === undefined)
    ? await templateForCreate(resolved,)
    : {
      notes: [],
      templatePath: backingTemplatePath,
    };
  for (const note of template.notes) {
    rl.info(note,);
  }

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
  /**
   What the create says about a ReactOS guest given more memory than its devices reach.
   */
  const memoryNotes = reactosMemoryNotes({
    allocation,
    osFamily: guest.osFamily,
  },);
  for (const note of memoryNotes) {
    rl.info(note,);
  }

  rl.info('creating disk from template image...',);
  await qemuImg({
    args: [
      'create',
      '-f',
      'qcow2',
      '-b',
      template.templatePath,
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
  const fileTransfer = await fileTransferRouteFor({
    osFamily: guest.osFamily,
    vmDir,
  },);
  /**
   Whether the guest gets a video card: what the create asked, or its family's default.
   */
  const screenMode = screen ?? defaultScreenOf(guest.osFamily,);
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
    diskBus: diskBusOf(guest.osFamily,),
    diskPath,
    memoryMiB: allocation.memoryMiB,
    name,
    ...(network === undefined ? {} : { network, }),
    osFamily: guest.osFamily,
    screen: screenMode,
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
    screen: screenMode,
    vmDir,
    ...((memoryGiB === undefined) ? {} : { memoryGiB, }),
    ...((vcpus === undefined) ? {} : { vcpus, }),
  },);
  await startVm({ name, },);
  await waitForGuestAgent({ name, },);

  // Windows and ReactOS guests do not use cloud-init; they are named through the guest agent
  await nameTheGuest({
    name,
    osFamily: guest.osFamily,
  },);
  rl.info(readyLine({
    name,
    osFamily: guest.osFamily,
  },),);
  progress.ready = true;
  return {
    notes: [
      ...template.notes,
      ...memoryNotes,
    ],
    provider: 'libvirt',
    providerName: name,
    sizeLine: describeGuestAllocation({ allocation, },),
  };
}

/**
 The line a finished create prints: how to reach the guest. A ReactOS guest has
 no serial console to attach to, so it is reached with `mvm exec`.

 @param name - the machine's name

 @param osFamily - the guest's family

 @returns the line

 @example
 ```ts
 readyLine({ name: 'dev-01', osFamily: 'linux' }); // => 'VM dev-01 is ready. Connect with: mvm shell dev-01'
 ```
 */
export function readyLine({
  name,
  osFamily,
}: {
  readonly name: string;
  readonly osFamily: OsFamily;
},): string {
  return (osFamily === 'reactos')
    ? `VM ${name} is ready. Run a command with: mvm --backend libvirt exec ${name} -- ver`
    : `VM ${name} is ready. Connect with: mvm shell ${name}`;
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
    readonly warn: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<void> {
  if (defined) {
    rl.warn(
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
    rl.warn(
      `the failed create could not remove its folder: ${String(error,)}`,
    );
  }
}

//endregion Create
