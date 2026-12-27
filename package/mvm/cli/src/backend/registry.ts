/**
 Static backend registry, selection, and platform guard.
 
 A plain `Record` maps each {@link BackendKind} to its metadata and a lazy
 loader. Lazy `import()` keeps platform-specific backend modules (and their
 dependencies) off the import graph until selected. Selection is resolved at
 call time, not through any dynamic discovery or plugin system.
 
 @module
 */

import { loadBackendCredentials, } from './credentials-from-the-store.ts';
import { refusingDeleteAfter, } from './delete-after.ts';
import {
  processOwnedBackend,
  refusingEndWithProcessOnBackend,
} from './end-with-process.ts';
import { isHostBackendKind, } from './host-backend-kind.ts';
import { isRecordProviderName, } from './provider-records.ts';
import { refusingWhatOnlyThisMachineMakes, } from './rented-machine-refusals.ts';
import {
  AUTO_BACKEND_KIND,
  type Backend,
  type BackendKind,
  type BackendMeta,
} from './types.ts';

//region Registry

/**
 One registry entry: static metadata plus a lazy module loader.
 
 @example
 ```ts
 const libvirt: BackendEntry = BACKENDS.libvirt;
 ```
 */
type BackendEntry = {
  /**
   Where the backend can run and what it is.
   */
  readonly meta: BackendMeta;
  /**
   Dynamically imports and returns the backend implementation.
   */
  readonly load: () => Promise<Backend>;
};

/**
 Environment variable that names the backend when `--backend` is absent.
 */
export const BACKEND_ENV_VAR = 'MVM_BACKEND';

/**
 The flag a command names its backend on.

The word lives here beside the variable so the refusal below cannot spell it another way than
 the command line strips it.
 */
export const BACKEND_FLAG = '--backend';

/**
 The word that named the virtual provider before 2026-12-25, refused with a
 sentence that names {@link AUTO_BACKEND_KIND} instead.
 */
export const RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND = 'local-beam-gcloud';

/**
 Registry of every supported backend, keyed by {@link BackendKind}.
 The `load` thunks `import()` lazily so a backend's module never loads on a
 platform that cannot use it.
 
 @example
 ```ts
 const backend = await BACKENDS.hetzner.load();
 ```
 */
export const BACKENDS: Record<BackendKind, BackendEntry> = {
  aws: {
    meta: {
      description: 'AWS machines driven through the aws command (any platform; uses the existing aws sign-in and Amazon\'s Session Manager plugin; spot or on demand by price; run-commit is built, run and clones are not built)',
      platforms: 'all',
    },
    load: async function loadAws(): Promise<Backend> {
      return (await import('./aws/index.ts')).awsBackend;
    },
  },
  beam: {
    meta: {
      description: 'Beam machines provisioned through the Beam CLI (any platform; spends spot first and falls back to shared or performance)',
      platforms: 'all',
    },
    load: async function loadBeam(): Promise<Backend> {
      return (await import('./beam/index.ts')).beamBackend;
    },
  },
  'beam-container': {
    meta: {
      description: 'Beam container sandboxes driven through the beam command (any platform; spends money per running second)',
      platforms: 'all',
    },
    load: async function loadBeamContainer(): Promise<Backend> {
      return (await import('./beam-container/index.ts')).beamContainerBackend;
    },
  },
  gcloud: {
    meta: {
      description: 'Google Compute Engine instances driven through the gcloud command (any platform; uses the existing gcloud login; spot first with standard on capacity, quota wait, IAP with Cloud NAT by default)',
      platforms: 'all',
    },
    load: async function loadGcloud(): Promise<Backend> {
      return (await import('./gcloud/index.ts')).gcloudBackend;
    },
  },
  'gcloud-run': {
    meta: {
      description: 'Google Cloud Run jobs driven through the gcloud command (any platform; uses the existing gcloud login; per-second billing with a one-minute minimum per execution)',
      platforms: 'all',
    },
    load: async function loadGcloudRun(): Promise<Backend> {
      return (await import('./gcloud-run/index.ts')).gcloudRunBackend;
    },
  },
  hetzner: {
    meta: {
      description: 'Hetzner Cloud servers provisioned over the HTTP API (any platform; needs HCLOUD_TOKEN and an OpenSSH client)',
      platforms: 'all',
    },
    load: async function loadHetzner(): Promise<Backend> {
      return (await import('./hetzner/index.ts')).hetznerBackend;
    },
  },
  ovh: {
    meta: {
      description: 'OVHcloud Public Cloud instances provisioned over the HTTP API (any platform; needs OVH_ENDPOINT, OVH_APPLICATION_KEY, OVH_APPLICATION_SECRET, OVH_CONSUMER_KEY, MVM_OVH_PROJECT_ID and an OpenSSH client)',
      platforms: 'all',
    },
    load: async function loadOvh(): Promise<Backend> {
      return (await import('./ovh/index.ts')).ovhBackend;
    },
  },
  'hyper-v': {
    meta: {
      description: 'Hyper-V Windows and Linux machines on a host computer named in ~/.config/mvm/hosts.jsonc, reached over SSH (any platform; create, exec, push, pull, run-commit for Linux, screenshot, list, destroy and leftovers are built; --network none works for Windows machines, while a Linux machine refuses it naming what its base lacks)',
      platforms: 'all',
    },
    load: async function loadHyperV(): Promise<Backend> {
      return (await import('./hyper-v/operations.ts')).hyperVBackend;
    },
  },
  libvirt: {
    meta: {
      description: 'Local QEMU/KVM virtual machines via libvirt (Linux only)',
      platforms: ['linux',],
    },
    load: async function loadLibvirt(): Promise<Backend> {
      return (await import('./libvirt/index.ts')).libvirtBackend;
    },
  },
  [AUTO_BACKEND_KIND]: {
    meta: {
      description: 'Virtual provider that runs a job in the cheapest container offer when no virtual-machine need is declared, or the cheapest virtual-machine offer when one is, trying this workstation, Beam and Google Cloud and recording which provider each machine went to',
      platforms: 'all',
    },
    load: async function loadAsksEachPlaceInTurn(): Promise<Backend> {
      return (await import('./asks-each-place-in-turn/index.ts')).asksEachPlaceInTurnBackend;
    },
  },
  podman: {
    meta: {
      description: 'Local Podman containers on this workstation (Linux only; needs podman)',
      platforms: ['linux',],
    },
    load: async function loadPodman(): Promise<Backend> {
      return (await import('./podman/index.ts')).podmanBackend;
    },
  },
  utm: {
    meta: {
      description: 'UTM and our program for the rest, on a Mac named in ~/.config/mvm/hosts.jsonc, reached over SSH (any platform; create, exec, push, pull, list, destroy, leftovers and run-commit for Linux are built)',
      platforms: 'all',
    },
    load: async function loadUtm(): Promise<Backend> {
      return (await import('./utm/index.ts')).utmBackend;
    },
  },
  'windows-sandbox': {
    meta: {
      description: 'Windows Sandbox on a host computer named in ~/.config/mvm/hosts.jsonc, reached over SSH (any platform; list and leftovers are built)',
      platforms: 'all',
    },
    load: async function loadWindowsSandbox(): Promise<Backend> {
      return (await import('./hosts/index.ts')).windowsSandboxBackend;
    },
  },
};

/**
 Every registered kind, as a refusal lists them.

Alphabetical, so the list reads the same in every process and ranks none of the kinds.
 */
const BACKEND_KIND_LIST: string = Object.keys(BACKENDS,)
  .toSorted()
  .join(', ',);

//endregion Registry

//region Kind resolution

/**
 Type guard: whether `value` names a registered backend.
 
 @param value - candidate backend name
 
 @returns whether `value` is a {@link BackendKind}
 
 @example
 ```ts
 isKnownBackendKind('hetzner'); // true
 isKnownBackendKind('no-such-backend'); // false
 ```
 */
export function isKnownBackendKind(value: string,): value is BackendKind {
  return Object.hasOwn(
    BACKENDS,
    value,
  );
}

/**
 Resolves the backend kind from an explicit value or the environment, and refuses
a command that names neither.

There is no default: every command and every MCP tool names the backend it makes a machine
on, so neither a local guest nor a rented machine starts by omission. The same rule the guest
recipe follows since the owner's answer of 2026-11-28, applied to the command itself. An
explicit but unknown value is an error too, so a typo cannot reach a backend either.

The refusal is here rather than in each command because this is the one place a kind is
resolved: a command added later inherits it, and no call site can decide a default of its own.
 
 @param raw - value parsed from `--backend`, or `undefined` when not passed
 
 @returns resolved backend kind
 
 @throws Error when neither `raw` nor the {@link BACKEND_ENV_VAR} env names a backend, naming
 both ways of naming one and the kinds there are
 
 @throws Error when `raw` (or the {@link BACKEND_ENV_VAR} env) names an unknown backend
 
 @example
 ```ts
 resolveBackendKind('hetzner'); // 'hetzner'
 resolveBackendKind(undefined); // throws: no backend named
 ```
 */
export function resolveBackendKind(raw?: string,): BackendKind {
  /**
   The word that decides: the flag's own when the command gave one, and otherwise
   the environment's. An empty `raw` (no flag passed) falls through to the env.
   */
  const candidate = ((raw === undefined) || (raw === ''))
    ? process.env[BACKEND_ENV_VAR]
    : raw;
  if ((candidate === undefined) || (candidate === '')) {
    throw new Error(
      `no backend named: mvm drives ${BACKEND_KIND_LIST}, and ${BACKEND_ENV_VAR} or ${BACKEND_FLAG} must name one of those`,
    );
  }
  if (candidate === RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND) {
    throw new Error(
      `the backend "${RETIRED_LOCAL_BEAM_GCLOUD_BACKEND_KIND}" is now named "${AUTO_BACKEND_KIND}": use ${BACKEND_FLAG} ${AUTO_BACKEND_KIND}, ${BACKEND_ENV_VAR}=${AUTO_BACKEND_KIND}, or "${AUTO_BACKEND_KIND}" as the MCP backend argument`,
    );
  }
  if (!isKnownBackendKind(candidate,)) {
    throw new Error(
      `unknown backend "${candidate}". Available backends: ${BACKEND_KIND_LIST}`,
    );
  }
  return candidate;
}

//endregion Kind resolution

//region Selection and platform guard

/**
 Pure predicate: whether `kind` supports `platform`.
 Split out from {@link selectBackend} so the guard is testable without
 touching the real `process.platform`.
 
 @param kind - backend to check
 
 @param platform - platform to test against (e.g. `process.platform`)
 
 @returns whether the backend runs on that platform
 
 @example
 ```ts
 isBackendAvailable('libvirt', 'linux'); // true
 isBackendAvailable('libvirt', 'win32'); // false
 isBackendAvailable('hetzner', 'win32'); // true ('all')
 ```
 */
export function isBackendAvailable(
  {
    kind,
    platform,
  }: {
    readonly kind: BackendKind;
    readonly platform: NodeJS.Platform;
  },
): boolean {
  /**
   Supported-platform descriptor for `kind`; `'all'` short-circuits the check.
   */
  const { platforms, } = BACKENDS[kind]
    .meta;
  return (platforms === 'all') || platforms.includes(platform,);
}

/**
 Validates that `kind` runs on the current platform, then lazily loads and
 returns its backend. The platform guard throws before any provisioning work.
 
 @param kind - resolved backend kind
 
 @returns loaded backend implementation
 
 @throws Error when the current platform does not support `kind`
 
 @example
 ```ts
 const backend = await selectBackend(resolveBackendKind(rawBackend));
 await backend.list();
 ```
 */
export function selectBackend(kind: BackendKind,): Promise<Backend> {
  if (!isBackendAvailable({
    kind,
    platform: process.platform,
  },)) {
    /**
     Human-readable supported-platform list for the error message.
     */
    const { platforms, } = BACKENDS[kind]
      .meta;
    /**
     Rendered platform set; `'all'` never reaches here, so it is always a list.
     */
    const supported = (platforms === 'all') ? 'all' : platforms.join(', ',);
    throw new Error(
      `backend "${kind}" is not available on ${process.platform} (supported: ${supported})`,
    );
  }
  return loadedBackend(kind,);
}

/**
 Loads the backend kind's credentials from the encrypted store when the process
 environment lacks them, then selects the backend the guard admits.

 @param kind - resolved backend kind

 @returns loaded backend implementation

 @throws Error when the store exists and cannot be read or decrypted, or when the
 platform does not support `kind`

 @example
 ```ts
 const backend = await selectBackendWithStoredCredentials('ovh');
 ```
 */
export async function selectBackendWithStoredCredentials(kind: BackendKind,): Promise<Backend> {
  await loadBackendCredentials({ kind, },);
  return await selectBackend(kind,);
}

/**
 Whether a backend kind's provider or backend can delete a machine after a time
 the caller named, so `--delete-after` is not refused in front of its create.

 @param kind - the backend's name, as a person names it

 @returns whether `--delete-after` passes the registry to the backend

 @example
 ```ts
 registryHonoursDeleteAfter({ kind: 'utm' }); // true
 ```
 */
export function registryHonoursDeleteAfter({ kind, }: { readonly kind: BackendKind; },): boolean {
  // Google Cloud deletes a machine after a time itself; the aws backend sets that time inside the machine and at Amazon's scheduler; the utm backend leaves two launch agents of the signed-in user on the Mac; hyper-v sets a scheduled task on the host.
  return (kind === 'gcloud')
    || (kind === 'aws')
    || (kind === 'hyper-v')
    || (kind === 'utm');
}

/**
 Loads one backend and wraps it with what the registry refuses in front of it.

 @param kind - the backend's name

 @returns the backend

 @example
 ```ts
 const ovh = await loadedBackend('ovh');
 ```
 */
async function loadedBackend(kind: BackendKind,): Promise<Backend> {
  /**
   The backend as its module exports it.
   */
  const backend = await BACKENDS[kind]
    .load();
  /**
   The backend with the rented-machine refusals in front of it, when it rents.
   */
  const rented = ((kind === 'libvirt') || (kind === AUTO_BACKEND_KIND)
    || isHostBackendKind(kind,))
    ? backend
    : refusingWhatOnlyThisMachineMakes({
      backend,
      kind,
    },);
  /**
   The backend with the process-owned record wrapper, or the refusal where that record cannot exist.
   */
  const processOwned = (kind === AUTO_BACKEND_KIND)
    ? rented
    : (isRecordProviderName(kind,)
      ? processOwnedBackend({
        backend: rented,
        kind,
      },)
      : refusingEndWithProcessOnBackend({
        backend: rented,
        kind,
      },));
  return registryHonoursDeleteAfter({ kind, },)
    ? processOwned
    : refusingDeleteAfter({
      backend: processOwned,
      kind,
    },);
}

//endregion Selection and platform guard
