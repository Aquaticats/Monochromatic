/**
 Which mvm backends keep an image and can be used on this machine.

 A backend that keeps an image is one whose `mvm update` renews a local image or
 removes an expired cloud image: libvirt, Podman, Google Cloud and Beam. A
 backend is left out with one line when this machine cannot use it: the wrong
 platform, a missing executable, no `/dev/kvm`, or no stored CLI credentials.

 @module
 */

import {
  defaultImageBackendProbe,
  hasStoredCredentials,
  type ImageBackendProbe,
  type ImageKeepingBackend,
  KVM_DEVICE_PATH,
  resolveBackendCommand,
} from './daily-update-image-machine-probe.ts';

export {
  defaultImageBackendProbe,
  executableOnPath,
  type ImageBackendProbe,
  type ImageKeepingBackend,
  KVM_DEVICE_PATH,
} from './daily-update-image-machine-probe.ts';

//region Constants

/**
 Backends whose `mvm update` keeps or renews an image, in the order the daily
 update runs them.
 */
export const IMAGE_KEEPING_BACKENDS: readonly ImageKeepingBackend[] = [
  'libvirt',
  'podman',
  'gcloud',
  'beam',
];

/**
 A backend and whether this machine can use it, with one plain sentence when it cannot.
 */
export type BackendUsability = {
  /**
   Backend kind named after `mvm --backend`.
   */
  readonly backend: ImageKeepingBackend;
  /**
   Whether this machine can run its update.
   */
  readonly usable: boolean;
  /**
   Why this machine cannot use it, empty while usable.
   */
  readonly reason: string;
};

//endregion Constants

//region Usability

/**
 Checks one backend against this machine.

 @param backend - backend kind to check
 
 @param probe - machine probe

 @returns whether the backend is usable and why not when it is not

 @example
 ```ts
 await backendUsability({ backend: 'libvirt', probe, },);
 ```
 */
async function backendUsability({
  backend,
  probe,
}: {
  readonly backend: ImageKeepingBackend;
  readonly probe: ImageBackendProbe;
},): Promise<BackendUsability> {
  if (((backend === 'libvirt') || (backend === 'podman'))
    && (probe.platform !== 'linux')) {
    return {
      backend,
      reason: `the platform is ${probe.platform} and ${backend} runs only on Linux`,
      usable: false,
    };
  }
  if (backend === 'libvirt') {
    /**
     Whether `virsh` resolves.
     */
    const virsh = await resolveBackendCommand({
      name: 'virsh',
      probe,
      variable: 'MVM_VIRSH_COMMAND',
    },);
    if (!virsh.ok) {
      return {
        backend,
        reason: virsh.reason,
        usable: false,
      };
    }
    /**
     Whether `qemu-img` resolves.
     */
    const qemuImg = await resolveBackendCommand({
      name: 'qemu-img',
      probe,
      variable: 'MVM_QEMU_IMG_COMMAND',
    },);
    if (!qemuImg.ok) {
      return {
        backend,
        reason: qemuImg.reason,
        usable: false,
      };
    }
    if (!(await probe.kvmUsable())) {
      return {
        backend,
        reason: `${KVM_DEVICE_PATH} is missing or not usable`,
        usable: false,
      };
    }
    return {
      backend,
      reason: '',
      usable: true,
    };
  }
  /**
   Default executable name of the backend's CLI.
   */
  const commandName = backend === 'podman'
    ? 'podman'
    : backend === 'gcloud' ? 'gcloud' : 'beam';
  /**
   Default environment variable naming the backend's CLI command.
   */
  const variable = backend === 'podman'
    ? 'MVM_PODMAN_COMMAND'
    : backend === 'gcloud' ? 'MVM_GCLOUD_COMMAND' : 'MVM_BEAM_COMMAND';
  /**
   Whether the backend's command resolves.
   */
  const command = await resolveBackendCommand({
    name: commandName,
    probe,
    variable,
  },);
  if (!command.ok) {
    return {
      backend,
      reason: command.reason,
      usable: false,
    };
  }
  /**
   Whether stored credentials are present for a cloud backend.
   */
  const credentials = await hasStoredCredentials({
    kind: backend,
    probe,
  },);
  if (!credentials.ok) {
    return {
      backend,
      reason: credentials.reason,
      usable: false,
    };
  }
  return {
    backend,
    reason: '',
    usable: true,
  };
}

/**
 Checks every image-keeping backend, in the order the daily update runs them.

 @param probe - machine probe

 @returns one answer per backend, usable or not

 @example
 ```ts
 const answers = await imageBackendUsability();
 ```
 */
export async function imageBackendUsability(
  probe: ImageBackendProbe = defaultImageBackendProbe(),
): Promise<readonly BackendUsability[]> {
  /**
   One answer per backend, in backend order.
   */
  const answers: BackendUsability[] = [];
  for (const backend of IMAGE_KEEPING_BACKENDS) {
    // oxlint-disable-next-line no-await-in-loop -- one backend checked after the other keeps the journal lines in order
    answers.push(await backendUsability({
      backend,
      probe,
    },),);
  }
  return answers;
}

//endregion Usability
