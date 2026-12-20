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
 (`package/mvm/cli/src/backend/ovh/config.ts`, `validateOvhName`), and it has no share at all. A guest step that names
 any of those four facts itself is a step that only ever worked on one backend.

 Why the guest steps and not the drivers' arms only: the recipe is what makes a guest, prepares it and takes it away, so
 the facts above are the recipe's, and this file is where a second backend is answered.
 */

//region Kinds and the record

/**
 The backends this recipe can drive a guest on.
 Not every backend `mvm` knows: a backend belongs here once the recipe's steps run on it, and `mvm`'s own registry
 carries the rest (`package/mvm/cli/src/backend/registry.ts`).
 */
export type GuestBackendKind = 'beam' | 'libvirt' | 'ovh';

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
   Whether the guest is made from an image this package bakes, whose kernel release is pinned here.
   A backend that boots the provider's own catalogue image answers its own release instead.
   */
  readonly imageIsBaked: boolean;
  /**
   The command a guest runs to make {@link pushedFolder}, or nothing when the backend mounts it there already.
   */
  readonly makesThePushedFolder: readonly string[] | undefined;
  /**
   The image a run that names none is made from, or nothing when `mvm`'s own default is the recipe's Ubuntu 24.04.
   A cloud backend's catalogue names its images, so the recipe names the release it prepares against instead of taking
   whatever the provider published last.
   */
  readonly defaultGuestImage: string | undefined;
};

/**
 The environment variable `mvm` reads when no `--backend` word is given
 (`package/mvm/cli/src/backend/registry.ts`, `BACKEND_ENV_VAR`).
 */
export const GUEST_BACKEND_ENV_VAR = 'MVM_BACKEND';

/**
 The account an OVHcloud Ubuntu image logs in as.
 The image's own `user` field names it (`package/mvm/cli/README.md`, "The login account is the image's own"), and every
 `scp` and `ssh` this backend runs uses it.
 */
const OVH_ACCOUNT = 'ubuntu';

/**
 The path `mvm`'s own guest agent sees a pushed file at, and the guest sees the virtiofs share at
 (`package/mvm/cli/src/config.ts`, `GUEST_MOUNT_POINT`).
 */
const LIBVIRT_SHARED_FOLDER = '/mnt/shared';

/**
 What this recipe's guest needs from a machine: its own kernel and kernel modules, which only a virtual machine gives the ZFS binding's kernel-facing work.
 */
const GUEST_VM_NEED_WORDS: readonly string[] = ['--needs-vm', 'kernel-modules',];

/**
 Every backend this recipe can drive, keyed by kind.
 */
export const GUEST_BACKENDS: Record<GuestBackendKind, GuestBackend> = {
  libvirt: {
    kind: 'libvirt',
    mvmArgumentWords: ['--backend', 'libvirt',],
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    // `mvm`'s cloud-init seed sets the guest's hostname to the name the run gave it.
    hostnameOf: (name: string,): string => name,
    // The guest agent runs as root, so a step that must be root asks for nothing.
    rootWords: [],
    // The share keeps only the file name, so the word names one file and no directory.
    pushDestinationOf: (file: string,): string => `/shared/${file}`,
    pushedFolder: LIBVIRT_SHARED_FOLDER,
    // `mvm create` mounts the virtiofs share at that folder, so nothing has to make it.
    makesThePushedFolder: undefined,
    // `mvm`'s own default image is the Ubuntu 24.04 the recipe prepares.
    defaultGuestImage: undefined,
    powerCycles: true,
    imageIsBaked: true,
  },
  beam: {
    kind: 'beam',
    mvmArgumentWords: ['--backend', 'beam',],
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    // Beam names the machine `mvm-<name>` and its own hostname is the VM's name, measured on a live run on 2026-12-16.
    hostnameOf: (name: string,): string => `mvm-${name}`,
    // `beam vm exec` runs commands as root, measured on the same run (`id -un` answered `root`).
    rootWords: [],
    // A push writes the absolute path it is given through `beam vm exec`, so the word is the file's whole path.
    pushDestinationOf: (file: string,): string => `${LIBVIRT_SHARED_FOLDER}/${file}`,
    // The same folder a libvirt guest mounts its share at, so every script that names it runs on either backend.
    pushedFolder: LIBVIRT_SHARED_FOLDER,
    // Owned by the account the recipe's delegated arms run as, reached with `runuser` from the root command.
    makesThePushedFolder: [
      'install',
      '--directory',
      '--owner',
      OVH_ACCOUNT,
      '--group',
      OVH_ACCOUNT,
      '--mode',
      '0755',
      LIBVIRT_SHARED_FOLDER,
    ],
    // `mvm`'s own Beam default is Beam's Ubuntu 24.04 image, which is the release the recipe prepares.
    defaultGuestImage: undefined,
    // `mvm` never stops, pauses, shelves or resumes a Beam machine, so nothing can power-cycle one.
    powerCycles: false,
    // The guest boots Beam's own Ubuntu image, whose kernel Beam moves without asking.
    imageIsBaked: false,
  },
  ovh: {
    kind: 'ovh',
    mvmArgumentWords: ['--backend', 'ovh',],
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    // OVHcloud turns an instance name into its hostname, and mvm names the instance `mvm-<name>`.
    hostnameOf: (name: string,): string => `mvm-${name}`,
    // The command runs over SSH as the image's own account, which the Ubuntu image lets sudo without a password.
    rootWords: ['sudo', '--non-interactive', '--',],
    // A push writes the absolute path it is given over `scp`, so the word is the file's whole path in that folder.
    pushDestinationOf: (file: string,): string => `${LIBVIRT_SHARED_FOLDER}/${file}`,
    // The same folder a libvirt guest mounts its share at, so every script that names it runs on either backend.
    pushedFolder: LIBVIRT_SHARED_FOLDER,
    // Owned by the account every `scp` and `ssh` of this backend runs as, so a push can write into it and a pull can
    // read what a root command copied there.
    makesThePushedFolder: [
      'install',
      '--directory',
      '--owner',
      OVH_ACCOUNT,
      '--group',
      OVH_ACCOUNT,
      '--mode',
      '0755',
      LIBVIRT_SHARED_FOLDER,
    ],
    // The catalogue's own name of the release the recipe's packages and kernel pin are written for.
    defaultGuestImage: 'Ubuntu 24.04',
    // `mvm` never stops, pauses, shelves or resumes an OVHcloud instance (`package/mvm/cli/README.md`,
    // "OVHcloud Public Cloud backend"), so nothing can power-cycle one.
    powerCycles: false,
    // The guest boots the catalogue image the run names, whose kernel OVHcloud moves without asking.
    imageIsBaked: false,
  },
};

//endregion Kinds and the record

//region Resolution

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

 @param raw - the word the run gave `--backend`, or `undefined` when the run gave none

 @param env - the environment to read the variable from

 @returns the backend every step of the run drives

 @throws Error when nothing names a backend, naming both ways of naming one and the backends this recipe can drive

 @throws Error naming the word and the backends this recipe can drive

 @example
 ```ts
 resolveGuestBackend({ raw: undefined, env: { MVM_BACKEND: 'ovh' } }).kind; // 'ovh'
 resolveGuestBackend({ raw: undefined, env: {} }); // throws: no backend named
 ```
 */
export function resolveGuestBackend({
  raw,
  env,
}: {
  readonly raw?: string | undefined;
  readonly env: Readonly<Record<string, string | undefined>>;
},): GuestBackend {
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
  if (!POWER_CYCLE_STEPS.includes(step,) || backend.powerCycles) {
    return;
  }
  throw new Error(
    `step '${step}' reboots the guest or cuts its power, and backend '${backend.kind}' cannot power-cycle a machine: mvm never stops, pauses, shelves or resumes an instance on it, so a guest that did not come back could be neither reset nor inspected`,
  );
}

//endregion Steps that need a power cycle
