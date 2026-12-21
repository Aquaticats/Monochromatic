/**
 The one place a guest driver takes the machine its guest lives on from, and what each backend offers in place of a
 libvirt domain.

 `mvm` resolves a backend from `--backend`, then from `MVM_BACKEND`, and falls back to `libvirt`
 (`package/mvm/cli/src/backend/registry.ts`, `resolveBackendKind`). This module reads the same two inputs the same way, so
 a driver and every `mvm` it starts agree without a word being repeated at a call site, and it refuses a run that names
 neither. The owner decided on 2026-11-28 that a guest starts only when its backend is named
 (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
 "The guest recipe refuses to start when no backend is named"), after a round whose script had not set the variable made
 a guest on the project's own machine: neither a local guest nor a rented machine starts by omission.

 What a driver needs to know is not the word alone. A libvirt guest is a domain this host owns: `mvm exec` reaches it
 through the QEMU guest agent, which runs as root, `mvm push` lands a file in a virtiofs share the guest mounts at
 `/mnt/shared` under the file's own name, and the guest's hostname is the name the run gave it. An OVHcloud instance is a
 machine reached over SSH as the account its image names (`package/mvm/cli/README.md`, "The login account is the image's
 own, never `root`"), `mvm push` writes the absolute path it is given over `scp`, its hostname is the instance's name with
 `mvm`'s prefix (`package/mvm/cli/src/backend/ovh/config.ts`, `validateOvhName`), and it has no share at all. A Google
 Compute Engine instance is reached the same way over SSH as the `ubuntu` account its image accepts
 (`package/mvm/cli/src/backend/gcloud/config.ts`, `GCLOUD_GUEST_ACCOUNT`), and its hostname is the instance's name with
 `mvm`'s prefix. The virtual provider `local-beam-gcloud` lands on any of the three, so its hostname is read from the
 provider record `mvm` writes for that machine: a libvirt guest answers the name the run gave it and a Beam or Google
 Cloud guest answers the name with `mvm`'s prefix.

 The folder is the same `/mnt/shared` on every backend: libvirt mounts its share there, and a backend without a share
 has the folder made once, owned by the account its pushes and pulls run as ({@link GuestBackend.makesTheSharedFolder}).
 So the arm scripts, which name `/mnt/shared` themselves, run on every backend without a change of their own, and the
 one mechanism that moves their files in and out is the one every driver already used.
 */

import {
  readFileSync,
} from 'node:fs';
import {
  homedir,
} from 'node:os';
import {
  join,
} from 'node:path';

import {
  flagWord,
  runArguments,
} from './mvm-guest-options.ts';

//region Kinds and the record

/**
 The backends a guest driver can drive a machine on.
 Not every backend `mvm` knows: a kind belongs here once this package's steps run on it.
 */
export type GuestBackendKind = 'beam' | 'gcloud' | 'libvirt' | 'local-beam-gcloud' | 'ovh';

/**
 One backend, as every guest step of this package needs it.
 */
export type GuestBackend = {
  /**
   The kind this record answers for.
   */
  readonly kind: GuestBackendKind;
  /**
   The words that select this backend on every `mvm` a driver starts.
   */
  readonly mvmArgumentWords: readonly string[];
  /**
   The words that declare the guest needs only a virtual machine meets, so a create runs on a virtual machine and never in a container.
   */
  readonly createMachineKindWords: readonly string[];
  /**
   The hostname a guest `mvm` made under `name` answers on.
   */
  readonly hostnameOf: (name: string) => string;
  /**
   What a guest command that must run as root is started with, empty on a backend whose command already runs as root.
   */
  readonly rootWords: readonly string[];
  /**
   The folder inside the guest every pushed file lands in and every pulled log is read from.
   */
  readonly guestSharedFolder: string;
  /**
   The path `mvm push` is given for one file, whose base name is what the guest reads.
   */
  readonly pushDestinationOf: (file: string) => string;
  /**
   The command a guest runs to make that folder, absent when the backend already mounts it there.
   A libvirt guest's folder is the virtiofs share `mvm create` mounts; a guest reached over `ssh` has no share, so the
   folder is made once, owned by the account every push and pull runs as.
   */
  readonly makesTheSharedFolder?: readonly string[];
  /**
   Whether every guest command already starts as root, so dropping to the account is `runuser` alone and the launcher
   and step file can stay root while only the action script drops.
   */
  readonly commandsRunAsRoot?: boolean;
  /**
   Words that run one command as the machine's account when they differ from the words that start the launcher and step
   file, as they do on a backend whose commands already start as root; absent when `rootWords` serves both.
   */
  readonly actionWords?: readonly string[];
};

/**
 The environment variable `mvm` reads when no `--backend` word is given
 (`package/mvm/cli/src/backend/registry.ts`, `BACKEND_ENV_VAR`).
 */
export const GUEST_BACKEND_ENV_VAR = 'MVM_BACKEND';

/**
 The word a driver's own command line gives the backend on.
 */
const BACKEND_FLAG = '--backend';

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
 The home of the account a cloud Ubuntu image logs in as.
 `/root` is not writable by that account, so a pushed file and a copied-out log live here.
 */
const UBUNTU_ACCOUNT = 'ubuntu';

/**
 The folder inside the guest every pushed file lands in, and the one a libvirt guest mounts its virtue share at.
 */
const SHARED_FOLDER = '/mnt/shared';

/**
 What a guest of this package needs from a machine: a kernel of its own and its kernel modules, which only a virtual machine gives a package's kernel-facing tests.
 */
const GUEST_VM_NEED_WORDS: readonly string[] = [
  '--needs-vm',
  'kernel-modules',
];

/**
 What runs a guest command as root on a backend reached over SSH as the image's own account.
 */
const ROOT_WORDS_OVER_SSH: readonly string[] = [
  'sudo',
  '--non-interactive',
  '--',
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
 The command a guest runs to make its shared folder when the backend mounts none there.
 */
const MAKES_SHARED_FOLDER: readonly string[] = [
  'install',
  '--directory',
  '--owner',
  UBUNTU_ACCOUNT,
  '--group',
  UBUNTU_ACCOUNT,
  '--mode',
  '0755',
  SHARED_FOLDER,
];

/**
 The folder holding the virtual provider's records for this process, which `MVM_PROVIDER_RECORDS_DIR` moves and which
 otherwise sits under the account's own home.

 @returns the absolute path of the provider record folder

 @example
 ```ts
 providerRecordsFolder();
 ```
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

 @example
 ```ts
 isMissingPathError({ code: 'ENOENT' }); // true
 ```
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

 The virtual provider `local-beam-gcloud` records which of the three providers made each machine under the account's
 `mvm` data folder (`package/mvm/cli/README.md`, "The virtual provider"). A guest step needs the concrete provider only
 to know the hostname the guest answers on; a record that is missing or unreadable is read as naming none, and the
 guest hostname falls back to the cloud form.

 @param name - the machine's name without `mvm`'s prefix

 @param recordsDirectory - the folder holding the records, the process's own when no caller names one

 @returns `libvirt`, `beam`, `gcloud` or empty text

 @example
 ```ts
 recordedProviderOf({ name: 'dev-01' }); // 'libvirt' when mvm's record says the machine is local
 ```
 */
export function recordedProviderOf({
  name,
  recordsDirectory = providerRecordsFolder(),
}: {
  readonly name: string;
  readonly recordsDirectory?: string;
},): string {
  /**
   The record file of this machine.
   */
  const path = join(
    recordsDirectory,
    `${name}.json`,
  );
  try {
    /**
     The record's whole text.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-sync -- why: `hostnameOf` is synchronous and every guest step calls it while building a command; input: one small JSON record under mvm's data folder; config: only test and bench overrides turn no-sync off; why config is not enough: recorded in package/git-policy/cli/doc/sync-read-of-the-virtual-provider-record.md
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
 The hostname a guest made by the virtual provider answers on, from the concrete provider its record names.

 A libvirt guest's cloud-init names it the way the run named it; a Beam or Google Cloud guest answers the instance name
 `mvm-<name>`. An unknown provider falls back to the cloud form, which is the answer a record that has not been written
 yet or cannot be read leaves.

 @param name - the machine's name without `mvm`'s prefix

 @param provider - the concrete provider from the virtual provider's record, or empty text when none is known

 @returns the hostname the guest answers on

 @example
 ```ts
 virtualGuestHostnameOf({ name: 'dev-01', provider: 'libvirt' }); // 'dev-01'
 virtualGuestHostnameOf({ name: 'dev-01', provider: 'beam' }); // 'mvm-dev-01'
 ```
 */
export function virtualGuestHostnameOf({
  name,
  provider,
}: {
  readonly name: string;
  readonly provider: string;
},): string {
  return (provider === 'libvirt') ? name : `mvm-${name}`;
}

/**
 The provider a machine's backend names for a line a person reads: the concrete backend's own kind, or the concrete
 provider the virtual provider's record names when the backend is `local-beam-gcloud` and its record is readable.

 @param backend - the backend the call drives

 @param name - the machine's name without `mvm`'s prefix

 @returns the provider word to print

 @example
 ```ts
 machineProviderNameOf({ backend: GUEST_BACKENDS.ovh, name: 'dev-01' }); // 'ovh'
 ```
 */
export function machineProviderNameOf({
  backend,
  name,
}: {
  readonly backend: GuestBackend;
  readonly name: string;
},): string {
  if (backend.kind !== 'local-beam-gcloud')
    return backend.kind;
  return recordedProviderOf({ name, },) || backend.kind;
}

/**
 Every backend a guest driver can drive, keyed by kind.
 */
export const GUEST_BACKENDS: Record<GuestBackendKind, GuestBackend> = {
  libvirt: {
    kind: 'libvirt',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      BACKEND_FLAG,
      'libvirt',
    ],
    // `mvm`'s cloud-init seed sets the guest's hostname to the name the run gave it.
    hostnameOf(name: string,): string {
      return name;
    },
    // The guest agent runs as root, so a step that must be root asks for nothing.
    rootWords: [],
    // The folder `mvm create` mounts the virtiofs share at, so nothing has to make it.
    guestSharedFolder: '/mnt/shared',
    // The share keeps only the file name, so the word names one file and no directory.
    pushDestinationOf(file: string,): string {
      return `/shared/${file}`;
    },
  },
  beam: {
    kind: 'beam',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      BACKEND_FLAG,
      'beam',
    ],
    // Beam names the machine `mvm-<name>` and its own hostname was measured as the VM's name in a live run on
    // 2026-12-16 (issue 6977), so the guest answers on the name mvm gave it.
    hostnameOf(name: string,): string {
      return `mvm-${name}`;
    },
    // `beam vm exec` runs commands as root (measured on the same run, `id -un` answered `root`), so a root step asks
    // for nothing; the account is reached with `runuser` by `asTheAccount`.
    rootWords: [],
    // The same folder the libvirt share is mounted at, made once by `makesTheSharedFolder`.
    guestSharedFolder: SHARED_FOLDER,
    // A push writes the absolute path it is given through `beam vm exec`, so the word is the file's whole path there.
    pushDestinationOf(file: string,): string {
      return `${SHARED_FOLDER}/${file}`;
    },
    // Owned by the account the crate's controls run as; `runuser --user ubuntu` needs it writable and readable.
    makesTheSharedFolder: MAKES_SHARED_FOLDER,
    // `beam vm exec` starts every command as root, so the action script needs `runuser` while the launcher stays root.
    commandsRunAsRoot: true,
  },
  ovh: {
    kind: 'ovh',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      BACKEND_FLAG,
      'ovh',
    ],
    // OVHcloud turns an instance name into its hostname, and mvm names the instance `mvm-<name>`.
    hostnameOf(name: string,): string {
      return `mvm-${name}`;
    },
    // The command runs over SSH as the image's own account, which the Ubuntu image lets sudo without a password.
    rootWords: ROOT_WORDS_OVER_SSH,
    // The same folder the share is mounted at on libvirt, made once by `makesTheSharedFolder`, so a guest script that
    // names `/mnt/shared` runs on either backend.
    guestSharedFolder: SHARED_FOLDER,
    // A push writes the absolute path it is given over `scp`, so the word is the file's whole path in that folder.
    pushDestinationOf(file: string,): string {
      return `${SHARED_FOLDER}/${file}`;
    },
    // Owned by the account every `scp` and `ssh` of this backend runs as, so a push can write into it and a pull can
    // read what a root command copied there.
    makesTheSharedFolder: MAKES_SHARED_FOLDER,
  },
  gcloud: {
    kind: 'gcloud',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      BACKEND_FLAG,
      'gcloud',
    ],
    // Compute Engine names the instance `mvm-<name>`, which is the hostname its Ubuntu image answers with.
    hostnameOf(name: string,): string {
      return `mvm-${name}`;
    },
    // `gcloud compute ssh` connects as the image's own `ubuntu` account, which the image lets sudo without a password.
    rootWords: ROOT_WORDS_OVER_SSH,
    // The same folder the libvirt share is mounted at, made once by `makesTheSharedFolder`.
    guestSharedFolder: SHARED_FOLDER,
    // A push writes the absolute path it is given over `gcloud compute scp`, so the word is the file's whole path.
    pushDestinationOf(file: string,): string {
      return `${SHARED_FOLDER}/${file}`;
    },
    // Owned by the `ubuntu` account every `gcloud compute scp` and `ssh` of this backend runs as.
    makesTheSharedFolder: MAKES_SHARED_FOLDER,
  },
  'local-beam-gcloud': {
    kind: 'local-beam-gcloud',
    createMachineKindWords: GUEST_VM_NEED_WORDS,
    mvmArgumentWords: [
      BACKEND_FLAG,
      'local-beam-gcloud',
    ],
    // The virtual provider lands on libvirt, Beam or Google Cloud; the record it writes names which, and so the hostname.
    hostnameOf(name: string,): string {
      return virtualGuestHostnameOf({
        name,
        provider: recordedProviderOf({ name, },),
      },);
    },
    // Whichever concrete provider the create landed on is reached over SSH as `ubuntu` or already runs as root, and
    // `sudo --non-interactive --` reaches root on all three.
    rootWords: ROOT_WORDS_OVER_SSH,
    // The same folder the libvirt share is mounted at, made once by `makesTheSharedFolder`.
    guestSharedFolder: SHARED_FOLDER,
    // A push writes the absolute path it is given through whichever `mvm` provider the machine stands on.
    pushDestinationOf(file: string,): string {
      return `${SHARED_FOLDER}/${file}`;
    },
    // Owned by the `ubuntu` account every SSH-backed provider of the chain pushes as, and harmless on libvirt.
    makesTheSharedFolder: MAKES_SHARED_FOLDER,
    // The launcher runs through `sudo` as root whichever provider the chain chose (libvirt and Beam already run as root
    // and the SSH-backed providers let `ubuntu` sudo without a password), so only the action script drops to the account:
    // an extra `sudo` inside the launcher as `ubuntu`, which Beam's image refuses without a password, started no step.
    commandsRunAsRoot: true,
  },
};

//endregion Kinds and the record

//region Resolution

/**
 Whether `value` names a backend a guest driver can drive.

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
 falls through to the variable. A run that names neither refuses here, and so does a word naming a backend this package
 cannot drive: both name what a driver can drive, rather than at the first step that reaches a guest.

 @param raw - the word the run gave `--backend`, absent when the run gave none

 @param env - the environment to read the variable from

 @returns the backend every step of the run drives

 @throws Error when nothing names a backend, naming both ways of naming one and the backends a driver can drive

 @throws Error naming the word and the backends a driver can drive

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
  readonly raw?: string;
  readonly env: Readonly<NodeJS.ProcessEnv>;
},): GuestBackend {
  /**
   The word that decides: the run's own when it gave one, and otherwise the environment's.
   */
  const word = ((raw === undefined) || (raw === '')) ? env[GUEST_BACKEND_ENV_VAR] : raw;
  /**
   The kinds a driver can drive, as one refusal lists them.
   */
  const kinds = Object.keys(GUEST_BACKENDS,)
    .join(', ',);
  if ((word === undefined) || (word === '')) {
    throw new Error(
      `no backend named: a guest driver drives ${kinds}, and ${GUEST_BACKEND_ENV_VAR} or ${BACKEND_FLAG} must name one of those`,
    );
  }
  if (!isGuestBackendKind(word,)) {
    throw new Error(
      `unknown backend '${word}': a guest driver drives ${kinds}, and ${GUEST_BACKEND_ENV_VAR} or ${BACKEND_FLAG} must name one of those`,
    );
  }
  return GUEST_BACKENDS[word];
}

/**
 The backend word a driver's own command line gives, empty when it gives none.

 A driver's command line is its step and the flags after it (`./mvm-guest-options.ts`), so `--backend ovh` after the
 step is the word this process names its backend with, as `MVM_BACKEND` is in its environment.

 @param argv - the words after the script's path, as `process.argv.slice(2)` gives them

 @returns the word the line gave `--backend`, or empty text

 @example
 ```ts
 guestBackendWordOf({ argv: ['create', '--backend', 'ovh'] }); // 'ovh'
 guestBackendWordOf({ argv: ['create', '--name', 'guest-a'] }); // ''
 ```
 */
export function guestBackendWordOf({
  argv,
}: {
  readonly argv: readonly string[];
},): string {
  return flagWord({
    read: runArguments({ argv, },),
    flag: BACKEND_FLAG,
    fallback: '',
  },);
}

/**
 The backend this process runs under, read once from its own command line and {@link GUEST_BACKEND_ENV_VAR}.

 A driver's helpers call this where they build a command, so this process's word decides and no step carries a backend
 of its own. A helper that takes a `backend` parameter is handed one instead, so a control drives the backend it names.

 @returns the backend of this process

 @throws Error when neither the command line nor the environment names a backend

 @example
 ```ts
 guestBackend().mvmArgumentWords; // ['--backend', 'ovh'] in a run whose command line named ovh
 ```
 */
export function guestBackend(): GuestBackend {
  return resolveGuestBackend({
    raw: guestBackendWordOf({ argv: process.argv
      .slice(2,), },),
    env: process.env,
  },);
}

//endregion Resolution
