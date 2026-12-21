import {
  access,
  mkdir,
  readdir,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { assertLocalNameIsFree, } from './assert-a-local-name-is-free.ts';
import { checkGuestPlacement, } from './session-daemon-placement.ts';
import {
  createSeedIso,
  NO_SEED_ISO,
} from './cloud-init.ts';
import {
  SHARED_DIR_NAME,
  validateName,
  VMS_DIR,
} from './config.ts';
import { readyLine, } from './ready-line.ts';
import { domainXml, } from './domain-xml.ts';
import { guestAllocation, } from './guest-allocation.ts';
import {
  diskBusOf,
  fileTransferRouteFor,
} from './guest-family-devices.ts';
import { nameTheGuest, } from './name-the-guest.ts';
import { defaultScreenOf, } from './screen-mode.ts';
import {
  readVmMeta,
  writeVmMeta,
} from './meta.ts';
import {
  CUSTOM_GUEST_DEFAULTS,
  resolveImage,
} from './registry.ts';
import { qemuImg, } from './qemu-img.ts';
import { waitForGuestAgent, } from './virsh-wait.ts';
import {
  defineVm,
  startVm,
} from './virsh.ts';
import { removeMachineFolder, } from './vm-folder.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Clones an existing VM by copying its disk and creating a new cloud-init seed.
 The new instance-id in the seed ISO triggers cloud-init to re-run,
 updating the hostname on the cloned disk. Preserves the source VM's
 image identifier so the correct guest config is used for cloud-init.
 
 For Windows VMs, hostname is set via guest agent after boot instead of
 cloud-init since Windows does not support the NoCloud datasource.
 
 @param destination - Destination VM name
 
 @param source - Source VM name to clone from
 
 @throws Error when source disk is missing or clone fails
 
 @example
 ```ts
 await clone({ destination: 'dev-02', source: 'dev-01' });
 ```
 */
export async function clone(
  {
    destination,
    source,
  }: {
    readonly destination: string;
    readonly source: string;
  },
): Promise<void> {
  validateName(source,);
  validateName(destination,);
  /**
   Logger scoped to this clone call so step logs are namespaced.
   */
  const rl = tagged({
    tag: clone.name,
    l,
  },);

  /**
   Source VM directory; holds the disk and metadata that get copied.
   */
  const srcVmDir = join(
    VMS_DIR,
    source,
  );
  /**
   Destination VM directory; created below before the qemu-img copy.
   */
  const dstVmDir = join(
    VMS_DIR,
    destination,
  );

  rl.info(`cloning VM ${source} to ${destination}`,);
  await assertLocalNameIsFree({ name: destination, },);
  await checkGuestPlacement();

  /**
   How far this clone got, which decides what a clone that never finished ends:
   the folder it made for a machine it never defined, and nothing at all once the
   clone was ready.
   */
  const progress = {
    defined: false,
    ready: false,
  };
  /**
   Guard ending the folder a clone that never finished made, which also catches
   the clone refused below for a source that has no disk.
   */
  await using _failedClone = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (progress.ready)
        return;
      await discardAfterFailedClone({
        defined: progress.defined,
        name: destination,
        rl,
      },);
    },
  };
  await mkdir(
    dstVmDir,
    { recursive: true, },
  );

  /**
   Source qcow2 path; existence is checked next to detect a missing source VM.
   */
  const srcDiskPath = join(
    srcVmDir,
    'disk.qcow2',
  );
  /**
   Destination qcow2 path; `qemu-img convert` writes the cloned image here.
   */
  const dstDiskPath = join(
    dstVmDir,
    'disk.qcow2',
  );

  try {
    await access(srcDiskPath,);
  }
  catch (error) {
    /**
     Listing of {@link VMS_DIR} so the error message can surface known VM names to the user.
     */
    const entries = await readdir(VMS_DIR,);
    throw new Error(
      `source VM "${source}" not found (no disk at ${srcDiskPath}). Available VMs: ${
        entries.join(', ',)
      }`,
      { cause: error, },
    );
  }

  /**
   Source VM metadata; the image field is preserved so the clone inherits the same guest config.
   */
  const meta = await readVmMeta(srcVmDir,);
  if (meta.osFamily === 'reactos') {
    throw new Error(
      `VM ${source} is a ReactOS guest, which mvm does not clone: a ReactOS guest crashes as it shuts down, so mvm has no clean way to stop it, and a copy of one stopped by force started without its guest agent ever answering. Make a fresh guest instead: mvm --backend libvirt create --image reactos ${destination}`,
    );
  }

  rl.info('copying disk (this may take a moment)...',);
  await qemuImg({
    args: [
      'convert',
      '-O',
      'qcow2',
      srcDiskPath,
      dstDiskPath,
    ],
  },);

  /**
   Resolved image record; either a registry spec or a fall-through for custom images.
   */
  const resolved = await resolveImage(meta.image,);
  /**
   Guest config used for cloud-init seeding; defaults applied when the image isn't in the registry.
   */
  const guest = resolved.kind
    === 'registry'
    ? resolved.spec
    : CUSTOM_GUEST_DEFAULTS;

  /**
   How the clone's files will move: the virtiofs share, or the guest agent when libvirt finds no virtiofsd.
   Decided for this host now, not copied from the source VM.
   */
  const fileTransfer = await fileTransferRouteFor({
    osFamily: guest.osFamily,
    vmDir: dstVmDir,
  },);
  /**
   The source's screen setting, or the one its family had before mvm recorded it.
   */
  const screen = meta.screen ?? defaultScreenOf(guest.osFamily,);
  /**
   The source's processors and memory when its record holds them, so the clone
   keeps its source's size.
   */
  const allocation = guestAllocation({
    guest,
    ...((meta.memoryGiB === undefined) ? {} : { memoryGiB: meta.memoryGiB, }),
    ...((meta.vcpus === undefined) ? {} : { vcpus: meta.vcpus, }),
  },);
  /**
   Shared directory exposed to the guest via virtiofs; only created and attached when the share is used.
   */
  const sharedDir = join(
    dstVmDir,
    SHARED_DIR_NAME,
  );
  if (fileTransfer === 'virtiofs') {
    await mkdir(
      sharedDir,
      { recursive: true, },
    );
  }

  /**
   Generated NoCloud seed ISO with a new instance-id so cloud-init reruns on the clone; {@link NO_SEED_ISO} for Windows.
   */
  const seedIso = await createSeedIso({
    guest,
    name: destination,
    sharedMount: fileTransfer === 'virtiofs',
    vmDir: dstVmDir,
  },);
  /**
   Libvirt domain XML for the clone; attaches the cloned disk, seed ISO, and shared dir.
   */
  const xml = domainXml({
    diskBus: diskBusOf(guest.osFamily,),
    diskPath: dstDiskPath,
    memoryMiB: allocation.memoryMiB,
    name: destination,
    osFamily: guest.osFamily,
    screen,
    vcpus: allocation.vcpus,
    ...(fileTransfer === 'virtiofs' ? { sharedDir, } : {}),
    ...(seedIso !== NO_SEED_ISO ? { seedIsoPath: seedIso, } : {}),
  },);

  await defineVm({
    vmDir: dstVmDir,
    xml,
  },);
  progress.defined = true;
  // Written before the first guest command: exec reads the clone's metadata to pick the guest's shell.
  await writeVmMeta({
    fileTransfer,
    guest,
    image: meta.image,
    ...((meta.memoryGiB === undefined) ? {} : { memoryGiB: meta.memoryGiB, }),
    screen,
    vmDir: dstVmDir,
    ...((meta.vcpus === undefined) ? {} : { vcpus: meta.vcpus, }),
  },);
  await startVm({ name: destination, },);
  await waitForGuestAgent({ name: destination, },);

  // Windows and ReactOS guests do not use cloud-init; they are named through the guest agent
  await nameTheGuest({
    name: destination,
    osFamily: guest.osFamily,
  },);

  rl.info(readyLine({
    backend: 'libvirt',
    clonedFrom: source,
    name: destination,
    osFamily: guest.osFamily,
  },),);
  progress.ready = true;
}

/**
 Ends what a clone that failed leaves on this host, and says which command ends
 the rest.

 A clone makes its destination folder before it reads anything, so a source with
 no disk leaves an empty folder behind, and a copy that fails partway leaves a
 disk nothing defines. Before the domain is defined the folder goes with the
 clone; once it is defined the folder stays and the person is given the command
 that removes both.

 @param defined - whether libvirt holds a definition of the clone

 @param name - destination VM name without the mvm- prefix

 @param rl - tagged logger the outcome is reported through

 @example
 ```ts
 await discardAfterFailedClone({ defined: false, name: 'dev-02', rl });
 ```
 */
async function discardAfterFailedClone({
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
      `the failed clone left VM ${name} defined and its folder on disk; \`mvm --backend libvirt destroy ${name}\` removes both`,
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
    // The clone's own failure is the one a person has to read, so a folder that
    // could not be removed is reported instead of replacing that failure.
    rl.warn(
      `the failed clone could not remove its folder: ${String(error,)}`,
    );
  }
}
