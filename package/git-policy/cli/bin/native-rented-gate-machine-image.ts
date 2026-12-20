/**
 The image a rented gate's machine is made from, why it is that image rather than the recipe's own default, and the one
 read that says which kernel the machine it made actually boots.

 A gate's suite runs in containers on the machine's own kernel, so the machine's image decides what the crate's controls
 can ask of a kernel at all. Six controls of the issue this module answers read three things of it: `NS_GET_ID` on a
 namespace's own entry (the taskless walk), a procfs of a PID namespace's own (the forced act's pin, the stale reference
 lock's writer and the service commit), and `statmount(2)`'s source of a mount (the standing-mount sweep). Measured on
 2026-12-02 by one round, one small machine per image, with `three-kernel-reads.py`'s three reads:

 - the catalogue's `Ubuntu 22.04.5` booted `5.15.0-186-generic`, which answered `ENOTTY` to `NS_GET_ID` and reported no
   unique mount number at all, so nothing could even ask `statmount(2)`;
 - the recipe's own `Ubuntu 24.04.4` booted `6.8.0-136-generic`, which answered `ENOTTY` to `NS_GET_ID`, and answered
   `statmount(2)` without the source field the sweep reads (mask `0x8`, where the newer kernel answers `0x208`);
 - the catalogue's `Ubuntu 26.04 LTS` booted `7.0.0-28-generic`, which answered an id to `NS_GET_ID` and answered
   `statmount(2)` with the mount's root and its own source.

 So an OVHcloud gate's machine is made from the catalogue's `Ubuntu 26.04`. Beam and libvirt have no such catalogue
 name: they boot their own default Ubuntu 24.04 image, and the call prints the kernel release the machine answers so a
 reader knows what its containers ran on. The four everyday actions keep the recipe's default: a crate's build and its
 controls are what they run, and none of their controls reads the three calls, so moving their machine would change a
 measured preparation for no answer it lacks. The lines behind each image are in
 `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`, "The whole gate runs on a rented machine".

 The word is the provider's own catalogue name, never a template: the recipe takes it as `--guest-image`, which names a
 cloud backend's catalogue image and not the custom template `--image` names.

 OVHcloud moves a catalogue image without asking, so the image's name is what a round chooses and the machine's kernel is
 what it reads: `readTheMachinesKernelRelease` asks the machine, and the call prints the release it answered beside the
 image it was made from.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import type {
  GuestBackend,
} from './mvm-guest-backend.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import {
  HOST_COMMAND_TIMEOUT_MS,
} from './mvm-guest-bounds.ts';
import {
  captureHostCommand,
} from './mvm-guest-step-command.ts';
import {
  gateMachineSizeWords,
} from './native-rented-gate-machine-size.ts';

/**
 The image a rented gate's machine is made from: the provider's own catalogue name, whose kernel answered the three calls
 the gate's six kernel controls read.
 */
export const RENTED_GATE_GUEST_IMAGE = 'Ubuntu 26.04';

/**
 The image family a Google Cloud gate machine boots when the run names no image: `mvm`'s default
 (`package/mvm/cli/src/backend/gcloud/config.ts`, `GCLOUD_DEFAULT_IMAGE_FAMILY`), which is the Ubuntu 24.04 release the
 recipe prepares.
 */
export const RENTED_GATE_GCLOUD_GUEST_IMAGE = 'ubuntu-2404-lts-amd64';

/**
 The words the guest recipe's `create` step is given so the machine it makes boots the gate's image and is made at the
 gate's size.

 OVHcloud's catalogue names the image, which the recipe reads as `--guest-image`; Beam, Google Cloud, the virtual provider
 and libvirt take their own default Ubuntu 24.04 image, so no image word is given there, because a catalogue name is no
 registry image reference or template any of them boots. Google Cloud's default is the
 {@link RENTED_GATE_GCLOUD_GUEST_IMAGE} family from `ubuntu-os-cloud`, and the virtual provider's chosen provider picks
 its own default, so the line {@link gateMachineImageLineOf} prints names the image each turns to. The size words are
 the floors a backend without named sizes takes, which the recipe forwards to `mvm create` beside the image word.

 @param backend - the backend this call resolves, whose kind decides the image and size words

 @returns the image and size words, in the order the recipe reads them

 @example
 ```ts
 gateMachineCreateWords({ backend: GUEST_BACKENDS.ovh }); // ['--guest-image', 'Ubuntu 26.04']
 gateMachineCreateWords({ backend: GUEST_BACKENDS.beam }); // ['--vcpus', '4', '--memory', '16']
 ```
 */
export function gateMachineCreateWords({ backend, }: { readonly backend: GuestBackend; },): readonly string[] {
  return [
    ...((backend.kind === 'ovh')
      ? [
        '--guest-image',
        RENTED_GATE_GUEST_IMAGE,
      ]
      : []),
    ...gateMachineSizeWords({ backend, },),
  ];
}

/**
 The line a gate call prints for the image it makes its machine from, and why that image.

 The line is printed for every call, and not only the call that made the machine: a second call on a standing machine is
 still a call whose containers run on that machine's kernel, so the choice is stated either way. The kernel the machine
 it meets actually boots is the other line {@link gateMachineKernelLineOf} prints.

 OVHcloud's catalogue names the gate's image and its kernel answers the six controls' three calls; Beam, Google Cloud,
 the virtual provider and libvirt boot an Ubuntu 24.04 image, and the kernel line printed after preparation says what
 their containers actually run on.

 @param name - the machine this call drives

 @param backend - the backend this call drives, whose kind decides which image the machine boots

 @returns the line, naming the image and what it was chosen for

 @example
 ```ts
 gateMachineImageLineOf({ backend: GUEST_BACKENDS.ovh, name: 'zh-r1' });
 ```
 */
export function gateMachineImageLineOf({
  backend,
  name,
}: {
  readonly backend: GuestBackend;
  readonly name: string;
},): string {
  if (backend.kind === 'ovh') {
    return `git-policy rented gate: '${name}' is made from the catalogue's ${RENTED_GATE_GUEST_IMAGE}, the image whose kernel answers NS_GET_ID and statmount(2)'s source; its procfs rule still refuses a procfs of a namespace's own (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)`;
  }
  if (backend.kind === 'beam') {
    return `git-policy rented gate: '${name}' is made from Beam's own default Ubuntu 24.04 image, and its containers run on the guest kernel this call reads and prints below; controls that need a filesystem the kernel lacks are named as not run in the verdict (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)`;
  }
  if (backend.kind === 'gcloud') {
    return `git-policy rented gate: '${name}' is made from Google Cloud's ${RENTED_GATE_GCLOUD_GUEST_IMAGE} Ubuntu 24.04 image family, and its containers run on the guest kernel this call reads and prints below; controls that need a filesystem the kernel lacks are named as not run in the verdict (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)`;
  }
  if (backend.kind === 'local-beam-gcloud') {
    return `git-policy rented gate: '${name}' is made from the Ubuntu 24.04 image of the provider the virtual provider chooses: libvirt's default, Beam's own default, or Google Cloud's ${RENTED_GATE_GCLOUD_GUEST_IMAGE} family, and its containers run on the guest kernel this call reads and prints below; controls that need a filesystem the kernel lacks are named as not run in the verdict (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)`;
  }
  return `git-policy rented gate: '${name}' is made from the libvirt default Ubuntu 24.04 image, and its containers run on the guest kernel this call reads and prints below`;
}

/**
 The line a gate call prints for the kernel release the machine it made boots.

 The provider moves a catalogue image without asking, so this is the read that says what the machine a round actually got
 answers, rather than what the image's name promised.

 @param release - the release the machine answered

 @returns the line, naming the release and what reads it

 @example
 ```ts
 gateMachineKernelLineOf({ release: '7.0.0-28-generic' });
 ```
 */
export function gateMachineKernelLineOf({ release, }: { readonly release: string; },): string {
  return `git-policy rented gate: the machine boots kernel ${release}, which is the kernel its containers run on and the one the gate's controls ask`;
}

/**
 The kernel release the machine boots, read from the machine itself.

 @param chosen - the machine the call drives

 @param backend - the backend this call drives, whose words select the machine on every `mvm`

 @returns the release `uname --kernel-release` answered, or empty text when the machine answered none

 @example
 ```ts
 const release = await readTheMachinesKernelRelease({ chosen, backend });
 ```
 */
export async function readTheMachinesKernelRelease({
  chosen,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
},): Promise<string> {
  return (await captureHostCommand({
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      'uname',
      '--kernel-release',
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },)).trim();
}
