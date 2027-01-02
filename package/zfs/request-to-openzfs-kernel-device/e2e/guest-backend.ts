/**
 The one place this recipe takes the machine its guest lives on from, and what each backend offers in place of a libvirt
 domain.

 `mvm` itself resolves a backend from `--backend`, then from `MVM_BACKEND`, and falls back to `libvirt`
 (`package/mvm/cli/src/backend/registry.ts`, `resolveBackendKind`). This module reads the same two inputs the same way,
 so the recipe and every `mvm` it starts agree without a word being repeated at a call site, and it refuses a run that
 names neither. The owner decided on 2026-11-28 that a guest starts only when its backend is named
 (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
 "The guest recipe refuses to start when no backend is named"), after a round whose script had not set the variable made
 a guest on the project's own machine: neither a local guest nor a rented machine starts by omission.

 What differs between the backends is not only a word on a command line. A libvirt guest is a domain this host owns:
 `mvm exec` reaches it through the QEMU guest agent, which runs as root, its files arrive in a virtiofs share mounted at
 `/mnt/shared`, and its own hostname is the name the run gave it. An OVHcloud instance is a machine reached over SSH as
 the account its image names (`package/mvm/cli/README.md`, "The login account is the image's own, never `root`"), its
 files arrive over `scp` at the path the caller names, its hostname is the instance's name with `mvm`'s prefix
 (`package/mvm/cli/src/backend/ovh/config.ts`, `validateOvhName`), and it has no share at all. A Google Compute Engine
 instance is reached the same way over SSH as the `ubuntu` account its image accepts
 (`package/mvm/cli/src/backend/gcloud/config.ts`, `GCLOUD_GUEST_ACCOUNT`), and its hostname is the instance's name with
 `mvm`'s prefix. The virtual provider `auto` lands on any of the three, so its hostname comes from the
 provider record `mvm` writes for the machine. A guest step that names any of those four facts itself is a step that
 only ever worked on one backend.

 Why the guest steps and not the drivers' arms only: the recipe is what makes a guest, prepares it and takes it away, so
 the facts above are the recipe's, and this file is where a second backend is answered.
 */

import {
  readFileSync,
} from 'node:fs';
import {
  homedir,
  hostname,
} from 'node:os';
import {
  join,
} from 'node:path';

import {
  assertThisMachineIsAThrowawayGitHubRunner,
} from './this-machine-guest.ts';

//region Kinds and the record

/**
 The backends this recipe can drive a guest on.
 Not every backend `mvm` knows: a backend belongs here once the recipe's steps run on it, and `mvm`'s own registry
 carries the rest (`package/mvm/cli/src/backend/registry.ts`).
 */
export type GuestBackendKind = 'beam' | 'gcloud' | 'libvirt' | 'auto' | 'ovh';

/**
 One backend, as every step of the recipe needs it.
 */
export type GuestBackend = {
  /**
   The kind this record answers for.
   */
  readonly kind: GuestBackendKind;
  /**
   The words that select this backend on every `mvm` command the recipe starts.
   */
  readonly mvmArgumentWords: readonly string[];
  /**
   The words that ask `mvm run-commit` to start the command again on another machine when the provider takes this one
   away, empty on a backend whose machines nobody takes away (`mvm` refuses the option there).
   */
  readonly againWhenTakenAwayWords: readonly string[];
  /**
   The words that declare the machine needs only a virtual machine meets, so the create runs on a virtual machine and never in a container.
   */
  readonly createMachineKindWords: readonly string[];
  /**
   The hostname a guest `mvm` made under `name` answers on.
   */
  readonly hostnameOf: (name: string) => string;
  /**
   What a guest command that must run as root is started with.
   Empty on a backend whose command already runs as root.
   */
  readonly rootWords: readonly string[];
  /**
   The path `mvm push` is given for one file.
   */
  readonly pushDestinationOf: (file: string) => string;
  /**
   The folder inside the guest every pushed file lands in and every pulled log is read from.
   */
  readonly pushedFolder: string;
  /**
   Whether this backend lets a step reboot its guest or cut its power.
   */
  readonly powerCycles: boolean;
  /**
   Whether the guest is this machine itself rather than an mvm machine.
   */
  readonly local?: boolean;
  /**
   The command a guest runs to make {@link pushedFolder}, or absent when the backend mounts it there already.
   */
  readonly makesThePushedFolder?: readonly string[];
  /**
   The image a run that names none is made from, or absent when `mvm`'s own default image is taken.
   A cloud backend's catalogue names its images, so the recipe names the release it prepares against instead of taking
   whatever the provider published last.
   */
  readonly defaultGuestImage?: string;
};

/**
 The environment variable `mvm` reads when no `--backend` word is given
 (`package/mvm/cli/src/backend/registry.ts`, `BACKEND_ENV_VAR`).
 */
export const GUEST_BACKEND_ENV_VAR = 'MVM_BACKEND';

/**
 The account a cloud Ubuntu image logs in as.
 The image's own `user` field names it (`package/mvm/cli/README.md`, "The login account is the image's own"), and every
 `scp` and `ssh` this backend runs uses it.
 */
const UBUNTU_ACCOUNT = 'ubuntu';

/**
 The path `mvm`'s own guest agent sees a pushed file at, and the guest sees the virtiofs share at
 (`package/mvm/cli/src/config.ts`, `GUEST_MOUNT_POINT`).
 */
const LIBVIRT_SHARED_FOLDER = '/mnt/shared';

/**
 What this recipe's guest needs from a machine: its own kernel and kernel modules, which only a virtual machine gives the ZFS binding's kernel-facing work.
 */
const GUEST_VM_NEED_WORDS: readonly string[] = [
  '--needs-vm',
  'kernel-modules',
];

/**
 The environment variable `mvm` reads to move the virtual provider's record folder
 (`package/mvm/cli/src/backend/provider-record-types.ts`, `PROVIDER_RECORDS_DIR_ENV`).
 */
const PROVIDER_RECORDS_DIR_ENV = 'MVM_PROVIDER_RECORDS_DIR';

/**
 The folders of the virtual provider's record folder below the home when the environment names no other
 (`package/mvm/cli/src/config.ts`, `DATA_DIR`).
 */
const PROVIDER_RECORDS_FOLDER_PARTS: readonly string[] = [
  '.local',
  'share',
  'mvm',
  'provider-records',
];

/**
 The concrete providers the virtual provider's record can name.
 */
const VIRTUAL_PROVIDERS: ReadonlySet<string> = new Set([
  'libvirt',
  'beam',
  'gcloud',
],);

/**
 What runs a guest command as root on a backend reached over SSH as the image's own account.
 */
const ROOT_WORDS_OVER_SSH: readonly string[] = [
  'sudo',
  '--non-interactive',
  '--',
];

/**
 The command a guest runs to make its pushed folder when the backend mounts none there.
 */
const MAKES_THE_PUSHED_FOLDER: readonly string[] = [
  'install',
  '--directory',
  '--owner',
  UBUNTU_ACCOUNT,
  '--group',
  UBUNTU_ACCOUNT,
  '--mode',
  '0755',
  LIBVIRT_SHARED_FOLDER,
];

/**
 The folder holding the virtual provider's records for this process, which `MVM_PROVIDER_RECORDS_DIR` moves and which
 otherwise sits under the account's own home.

 @returns the absolute path of the provider record folder
 */
function providerRecordsFolder(): string {
  /**
   The value the environment names, or empty text when it names none.
   */
  const override = (process.env[PROVIDER_RECORDS_DIR_ENV] ?? '').trim();
  if (override !== '')
    return override;
  return join(
    homedir(),
    ...PROVIDER_RECORDS_FOLDER_PARTS,
  );
}

/**
 Whether a caught value is the kernel saying a path is not there.

 @param error - the caught value

 @returns whether its `code` is `ENOENT`
 */
function isMissingPathError(error: unknown,): boolean {
  if (((typeof error) !== 'object') || (error === null))
    return false;
  /**
   The caught value's `code` property, if it has one.
   */
  const code: unknown = Reflect.get(
    error,
    'code',
  );
  return code === 'ENOENT';
}

/**
 The concrete provider a virtual machine's record names, or empty text when no readable record names one.

 @param name - the machine's name without `mvm`'s prefix

 @returns `libvirt`, `beam`, `gcloud` or empty text
 */
function recordedProviderOf(name: string,): string {
  /**
   The record file of this machine.
   */
  const path = join(
    providerRecordsFolder(),
    `${name}.json`,
  );
  try {
    /**
     The record's whole text.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-sync -- why: `hostnameOf` is synchronous and every guest step calls it while building a command; input: one small JSON record under mvm's data folder; config: only test and bench overrides turn no-sync off; why config is not enough: recorded in package/zfs/request-to-openzfs-kernel-device/doc/sync-read-of-the-virtual-provider-record.md
    const text = readFileSync(
      path,
      'utf8',
    );
    /**
     The parsed record value.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) !== 'object') || (parsed === null))
      return '';
    if (!('provider' in parsed))
      return '';
    /**
     The provider the record names.
     */
    const { provider, } = parsed;
    if (((typeof provider) === 'string') && VIRTUAL_PROVIDERS.has(provider,))
      return provider;
    return '';
  }
  catch (error) {
    if (isMissingPathError(error,))
      return '';
    console.error(`the virtual provider record ${path} could not be read: ${String(error,)}`,);
    return '';
  }
}

/**
 Whether a machine the virtual provider made is a local one, whose pushed folder is a folder of the host.

 Making the folder there changes the owner of the host's folder, and the host's next push into it is refused.

 @param backend - the backend the machine was made on

 @param name - the machine's name without `mvm`'s prefix

 @returns true when the machine's record names libvirt

 @example
 ```ts
 mountsTheHostsFolder({ backend, name: 'wrapper-01' });
 ```
 */
export function mountsTheHostsFolder({
  backend,
  name,
}: {
  readonly backend: GuestBackend;
  readonly name: string;
},): boolean {
  return (backend.kind === 'auto') && (recordedProviderOf(name,) === 'libvirt');
}

/**
 The hostname a guest made by the virtual provider answers on, from the concrete provider its record names.

 @param name - the machine's name without `mvm`'s prefix

 @param provider - the concrete provider from the virtual provider's record, or empty text when none is known

 @returns the hostname the guest answers on
 */
function virtualGuestHostnameOf({
  name,
  provider,
}: {
  readonly name: string;
  readonly provider: string;
},): string {
  return (provider === 'libvirt') ? name : `mvm-${name}`;
}

/**
 The hostname a libvirt guest `mvm` made under `name` answers on.

 @param name - the name the run gave the machine, which the cloud-init seed sets as the guest's hostname

 @returns the name itself
 */
function libvirtGuestHostnameOf(name: string,): string {
  return name;
}

/**
 The hostname a guest `mvm` names with its own prefix answers on.

 @param name - the name the run gave the machine

 @returns `mvm-` followed by the name, which is the instance's hostname on a prefixed backend
 */
function prefixedGuestHostnameOf(name: string,): string {
  return `mvm-${name}`;
}

/**
 The hostname a guest the virtual provider made answers on, from the provider its record names.

 @param name - the name the run gave the machine

 @returns the hostname of the concrete provider the virtual provider landed on
 */
function virtualProviderGuestHostnameOf(name: string,): string {
  return virtualGuestHostnameOf({
    name,
    provider: recordedProviderOf(name,),
  },);
}

/**
 The path `mvm push` names a file at in the libvirt share, which keeps only the file's own name.

 @param file - the file's name

 @returns the path inside the guest where that file lands
 */
function libvirtShareFileNameOf(file: string,): string {
  return `/shared/${file}`;
}

/**
 The path `mvm push` names a file at in the folder every backend's guest shares.

 @param file - the file's name

 @returns the file's absolute path inside the guest
 */
function sharedFolderFilePathOf(file: string,): string {
  return `${LIBVIRT_SHARED_FOLDER}/${file}`;
}

/**
 Every backend this recipe can drive, keyed by kind.
 */
export const GUEST_BACKENDS: Record<GuestBackendKind, GuestBackend> = {
  libvirt: {
    kind: 'libvirt',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      '--backend',
      'libvirt',
    ],
    againWhenTakenAwayWords: [],
    // `mvm`'s cloud-init seed sets the guest's hostname to the name the run gave it.
    hostnameOf: libvirtGuestHostnameOf,
    // The guest agent runs as root, so a step that must be root asks for nothing.
    rootWords: [],
    // The share keeps only the file name, so the word names one file and no directory.
    pushDestinationOf: libvirtShareFileNameOf,
    pushedFolder: LIBVIRT_SHARED_FOLDER,
    // No `makesThePushedFolder`: `mvm create` mounts the virtiofs share at that folder, so nothing has to make it.
    // No `defaultGuestImage`: `mvm`'s own default image is Ubuntu 26.04, the release the suite runs on at GitHub too.
    powerCycles: true,
  },
  beam: {
    kind: 'beam',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      '--backend',
      'beam',
    ],
    againWhenTakenAwayWords: [
      '--again-when-taken-away',
    ],
    // Beam names the machine `mvm-<name>` and its own hostname is the VM's name, measured on a live run on 2026-12-16.
    hostnameOf: prefixedGuestHostnameOf,
    // `beam vm exec` runs commands as root, measured on the same run (`id -un` answered `root`).
    rootWords: [],
    // A push writes the absolute path it is given through `beam vm exec`, so the word is the file's whole path.
    pushDestinationOf: sharedFolderFilePathOf,
    // The same folder a libvirt guest mounts its share at, so every script that names it runs on either backend.
    pushedFolder: LIBVIRT_SHARED_FOLDER,
    // Owned by the account the recipe's delegated arms run as, reached with `runuser` from the root command.
    makesThePushedFolder: MAKES_THE_PUSHED_FOLDER,
    // `mvm` never stops, pauses, shelves or resumes a Beam machine, so nothing can power-cycle one.
    powerCycles: false,
    // No `defaultGuestImage`: `mvm`'s own Beam default is Beam's Ubuntu 24.04 image, which is the release the recipe
    // prepares, and the guest boots that image, whose kernel Beam moves without asking.
  },
  ovh: {
    kind: 'ovh',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      '--backend',
      'ovh',
    ],
    againWhenTakenAwayWords: [],
    // OVHcloud turns an instance name into its hostname, and mvm names the instance `mvm-<name>`.
    hostnameOf: prefixedGuestHostnameOf,
    // The command runs over SSH as the image's own account, which the Ubuntu image lets sudo without a password.
    rootWords: ROOT_WORDS_OVER_SSH,
    // A push writes the absolute path it is given over `scp`, so the word is the file's whole path in that folder.
    pushDestinationOf: sharedFolderFilePathOf,
    // The same folder a libvirt guest mounts its share at, so every script that names it runs on either backend.
    pushedFolder: LIBVIRT_SHARED_FOLDER,
    // Owned by the account every `scp` and `ssh` of this backend runs as, so a push can write into it and a pull can
    // read what a root command copied there.
    makesThePushedFolder: MAKES_THE_PUSHED_FOLDER,
    // The catalogue's own name of the release the recipe's packages and kernel pin are written for.
    defaultGuestImage: 'Ubuntu 24.04',
    // `mvm` never stops, pauses, shelves or resumes an OVHcloud instance (`package/mvm/cli/README.md`,
    // "OVHcloud Public Cloud backend"), so nothing can power-cycle one.
    powerCycles: false,
    // The guest boots the catalogue image the run names, whose kernel OVHcloud moves without asking.
  },
  gcloud: {
    kind: 'gcloud',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      '--backend',
      'gcloud',
    ],
    againWhenTakenAwayWords: [
      '--again-when-taken-away',
    ],
    // Compute Engine names the instance `mvm-<name>`, which is the hostname its Ubuntu image answers with.
    hostnameOf: prefixedGuestHostnameOf,
    // `gcloud compute ssh` connects as the image's own `ubuntu` account, which the image lets sudo without a password.
    rootWords: ROOT_WORDS_OVER_SSH,
    // A push writes the absolute path it is given over `gcloud compute scp`, so the word is the file's whole path.
    pushDestinationOf: sharedFolderFilePathOf,
    // The same folder a libvirt guest mounts its share at, so every script that names it runs on either backend.
    pushedFolder: LIBVIRT_SHARED_FOLDER,
    // Owned by the `ubuntu` account every `gcloud compute scp` and `ssh` of this backend runs as.
    makesThePushedFolder: MAKES_THE_PUSHED_FOLDER,
    // `mvm` never stops, pauses, shelves or resumes a Google Cloud instance, so nothing can power-cycle one.
    powerCycles: false,
    // No `defaultGuestImage`: `mvm`'s gcloud default is the `ubuntu-2604-lts-amd64` family from `ubuntu-os-cloud`, which
    // is Ubuntu 26.04; the guest boots that family, whose kernel Google moves without asking.
  },
  'auto': {
    kind: 'auto',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      '--backend',
      'auto',
    ],
    againWhenTakenAwayWords: [
      '--again-when-taken-away',
    ],
    // The virtual provider lands on libvirt, Beam or Google Cloud; the record it writes names which, and so the hostname.
    hostnameOf: virtualProviderGuestHostnameOf,
    // Whichever concrete provider the create landed on is reached over SSH as `ubuntu` or already runs as root, and
    // `sudo --non-interactive --` reaches root on all three.
    rootWords: ROOT_WORDS_OVER_SSH,
    // A push writes the absolute path it is given through whichever `mvm` provider the machine stands on.
    pushDestinationOf: sharedFolderFilePathOf,
    // The same folder a libvirt guest mounts its share at, so every script that names it runs on either backend.
    pushedFolder: LIBVIRT_SHARED_FOLDER,
    // Owned by the `ubuntu` account every SSH-backed provider of the chain pushes as. A machine that landed on libvirt has
    // the host's own folder there, so `mountsTheHostsFolder` keeps this command off it.
    makesThePushedFolder: MAKES_THE_PUSHED_FOLDER,
    // The virtual provider can land on a machine `mvm` never stops, pauses, shelves or resumes, so none is power-cycled.
    powerCycles: false,
    // No `defaultGuestImage`: every provider in the chain boots the Ubuntu image `mvm`'s
    // default names, and the guest boots whichever image the chosen provider serves, whose kernel moves without asking.
  },
};

//endregion Kinds and the record

//region Resolution

/**
 The backend whose guest is the throwaway GitHub runner this process already runs on.
 */
const THIS_MACHINE_BACKEND: GuestBackend = {
  kind: 'libvirt',
  createMachineKindWords: [],
  mvmArgumentWords: [],
  againWhenTakenAwayWords: [],
  hostnameOf: function thisMachineHostname(): string {
    return hostname();
  },
  // The GitHub runner's user has passwordless sudo and the script runs as root on the machine itself; sudo resets PATH,
  // so the sbin directories the distribution and built OpenZFS tools live in are put back for every guest script.
  rootWords: [
    ...ROOT_WORDS_OVER_SSH,
    'env',
    'PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin',
  ],
  pushDestinationOf: function thisMachinePushDestination(file: string,): string {
    return `/opt/zfs-add-tests-shared/${file}`;
  },
  pushedFolder: '/opt/zfs-add-tests-shared',
  powerCycles: false,
  local: true,
};

/**
 Whether `value` names a backend this recipe can drive.

 @param value - candidate word

 @returns whether the word names one of {@link GUEST_BACKENDS}

 @example
 ```ts
 isGuestBackendKind('ovh'); // true
 isGuestBackendKind('hetzner'); // false
 ```
 */
export function isGuestBackendKind(value: string,): value is GuestBackendKind {
  return Object.hasOwn(
    GUEST_BACKENDS,
    value,
  );
}

/**
 The backend a run's own word and its environment resolve to.

 The precedence is `mvm`'s own: an explicit `--backend` word wins over {@link GUEST_BACKEND_ENV_VAR}, and an empty word
 falls through to the variable. A run that names neither refuses here, and so does a word naming a backend this recipe
 cannot drive: both name what the recipe can drive, rather than at the first step that reaches the guest.

 @param raw - the word the run gave `--backend`, or absent when the run gave none

 @param env - the environment to read the variable from

 @returns the backend every step of the run drives

 @throws Error when nothing names a backend, naming both ways of naming one and the backends this recipe can drive

 @throws Error naming the word and the backends this recipe can drive

 @example
 ```ts
 resolveGuestBackend({ env: { MVM_BACKEND: 'ovh' } }).kind; // 'ovh'
 resolveGuestBackend({ env: {} }); // throws: no backend named
 ```
 */
export async function resolveGuestBackend({
  raw,
  env,
}: {
  readonly raw?: string;
  readonly env: Readonly<NodeJS.ProcessEnv>;
},): Promise<GuestBackend> {
  /**
   The word that decides: the run's own when it gave one, and otherwise the environment's.
   */
  const word = ((raw === undefined) || (raw === '')) ? env[GUEST_BACKEND_ENV_VAR] : raw;
  /**
   The kinds this recipe drives, as one refusal lists them.
   */
  const kinds = Object.keys(GUEST_BACKENDS,)
    .join(', ',);
  if ((word === undefined) || (word === '')) {
    throw new Error(
      `no backend named: the guest recipe drives ${kinds}, and ${GUEST_BACKEND_ENV_VAR} or --backend must name one of those`,
    );
  }
  if (word === 'this-machine') {
    await assertThisMachineIsAThrowawayGitHubRunner({ env, },);
    return THIS_MACHINE_BACKEND;
  }
  if (!isGuestBackendKind(word,)) {
    throw new Error(
      `unknown backend '${word}': the guest recipe drives ${kinds}, and ${GUEST_BACKEND_ENV_VAR} or --backend must name one of those`,
    );
  }
  return GUEST_BACKENDS[word];
}

//endregion Resolution

//region Steps that need a power cycle

/**
 The steps whose subject is the guest's own reboot or its power cut, or which run those steps.
 A backend that cannot stop and start its guest can neither, so these refuse before a guest is made.
 */
export const POWER_CYCLE_STEPS: readonly string[] = [
  'zfs-add',
  'zfs-add-boot-before',
  'zfs-add-boot-reboot',
  'zfs-add-boot-plant',
  'zfs-add-boot-after',
  'zfs-add-power-before',
  'zfs-add-power-after',
  'zfs-add-log-draft-before',
  'zfs-add-log-draft-after',
];

/**
 Refuse a step whose subject is a reboot or a power cut on a backend that cannot power-cycle its guest.

 Said before anything is created: the step names itself, the backend and what stands in the way, so a run that cannot
 run it never leaves a machine behind.

 @param backend - the backend this run resolved

 @param step - the step the run named

 @throws Error naming the step, the backend and the reason

 @example
 ```ts
 refuseAStepThatNeedsAPowerCycle({ backend: GUEST_BACKENDS.ovh, step: 'zfs-add-boot-reboot' }); // throws
 refuseAStepThatNeedsAPowerCycle({ backend: GUEST_BACKENDS.ovh, step: 'zfs-attach-arm' }); // returns
 ```
 */
export function refuseAStepThatNeedsAPowerCycle({
  backend,
  step,
}: {
  readonly backend: GuestBackend;
  readonly step: string;
}): void {
  if ((!POWER_CYCLE_STEPS.includes(step,)) || backend.powerCycles) {
    return;
  }
  throw new Error(
    `step '${step}' reboots the guest or cuts its power, and backend '${backend.kind}' cannot power-cycle a machine: mvm never stops, pauses, shelves or resumes an instance on it, so a guest that did not come back could be neither reset nor inspected`,
  );
}

//endregion Steps that need a power cycle
