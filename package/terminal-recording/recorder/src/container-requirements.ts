/**
 Named extra container rights, packages and kernel modules a scenario can
 request.

 A scenario that needs more than the recorder's default container asks for
 each capability, sysctl, package, kernel module or service manager by name.
 Only the names in these lists are accepted, so a scenario cannot ask for an
 arbitrary capability, an arbitrary sysctl, a package the recording image
 does not carry, a module it does not know how to check or a service manager
 it cannot start.

 Capabilities and sysctls become Podman arguments in
 {@link containerRequirementArguments}; packages name what the recording
 image built from `Containerfile` already carries, and kernel modules name
 what the host kernel must provide. The container stays on `--network=none`
 with its default limits either way.
 */

import {
  NO_CONTAINER_SERVICE_MANAGER,
  NO_PREPARATION_STEPS,
  validatePreparationSteps,
  validateServiceManager,
  type ContainerPreparationStep,
  type ContainerServiceManager,
} from './container-service-manager-requirements.ts';
import { ScenarioError, } from './errors.ts';
import { isUnknownRecord, } from './unknown-record.ts';

/**
 Linux capabilities a recording scenario may request.

 `NET_ADMIN` lets the recorded program create and inspect network links,
 routes, rules and nftables tables inside the throwaway container.
 */
export const KNOWN_CONTAINER_CAPABILITIES = ['NET_ADMIN',] as const;

/**
 Sysctl assignments a recording scenario may request.

 `net.ipv4.conf.all.src_valid_mark=1` lets WireGuard's marked packets keep
 their source address when the kernel validates the reverse path.
 */
export const KNOWN_CONTAINER_SYSCTLS = [
  'net.ipv4.conf.all.src_valid_mark=1',
] as const;

/**
 Extra packages the recording image carries for scenarios that ask for them.

 `wireguard-tools` supplies the `wg` program, `sops` decrypts and re-encrypts
 a sops/age store for a recorded program that reads one, `age` supplies
 `age-keygen` for a recording that creates its own identity, `ripgrep` supplies
 `rg` for a recorded program that searches files, `mesa` supplies the EGL and
 GLES software rasterizer, `wayland` supplies the client libraries and
 `wayland-scanner`, `libxkbcommon` supplies the keymap library and its data,
 `wayland-protocols` supplies the xdg-shell protocol XML, `openbsd-netcat`
 supplies `nc` for control-socket examples, and `rust-nightly` supplies the
 nightly Cargo, rustc and rustdoc of the repository's locked Rust toolchain.
 */
export const KNOWN_CONTAINER_PACKAGES = [
  'wireguard-tools',
  'sops',
  'age',
  'ripgrep',
  'mesa',
  'wayland',
  'libxkbcommon',
  'wayland-protocols',
  'openbsd-netcat',
  'rust-nightly',
] as const;

/**
 Kernel modules a recording scenario may require from its container's host
 kernel.

 `wireguard` supplies the interface type `ip link add type wireguard`
 creates; a rootless container cannot load a missing module itself.
 */
export const KNOWN_CONTAINER_KERNEL_MODULES = ['wireguard',] as const;

/**
 One Linux capability a scenario may request.
 */
export type ContainerCapability = (typeof KNOWN_CONTAINER_CAPABILITIES)[number];

/**
 One sysctl assignment a scenario may request.
 */
export type ContainerSysctl = (typeof KNOWN_CONTAINER_SYSCTLS)[number];

/**
 One extra package a scenario may request.
 */
export type ContainerPackage = (typeof KNOWN_CONTAINER_PACKAGES)[number];

/**
 One kernel module a scenario may require.
 */
export type ContainerKernelModule =
  (typeof KNOWN_CONTAINER_KERNEL_MODULES)[number];

/**
 Sentinel returned when a scenario declares no container requirements.
 */
export const NO_CONTAINER_REQUIREMENTS: unique symbol = Symbol(
  'scenario declares no container requirements',
);

/**
 Sentinel returned when an optional requirement list is absent.
 */
const NO_KNOWN_VALUES: unique symbol = Symbol(
  'optional container requirement list is absent',
);

/**
 Folders the recorder uses itself, which a writable mount must not cover.
 */
const RECORDER_OWNED_FOLDERS = [
  '/home/recorder',
  '/recording',
  '/tmp',
  '/proc',
  '/sys',
  '/dev',
] as const;

/**
 Extra container rights and packages requested by a scenario.
 */
export type ContainerRequirements = {
  /**
   Linux capabilities added to the container.
   */
  readonly capabilities?: readonly ContainerCapability[];

  /**
   Sysctl assignments set when the container starts.
   */
  readonly sysctls?: readonly ContainerSysctl[];

  /**
   Extra packages the scenario relies on.
   */
  readonly packages?: readonly ContainerPackage[];

  /**
   Kernel modules the container's host kernel must provide.
   */
  readonly kernelModules?: readonly ContainerKernelModule[];

  /**
   Folders mounted as empty writable temporary filesystems.
   */
  readonly writableFolders?: readonly string[];

  /**
   Service manager started as the container's first process.
   */
  readonly serviceManager?: ContainerServiceManager;

  /**
   Commands run inside the container before the recording starts.
   */
  readonly beforeRecording?: readonly ContainerPreparationStep[];
};

/**
 Reports whether a value is one of the known capabilities.

 @param value - candidate capability name

 @returns whether the value can be requested

 @example
 ```ts
 isContainerCapability('NET_ADMIN'); // true
 ```
 */
export function isContainerCapability(value: string,): value is ContainerCapability {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = KNOWN_CONTAINER_CAPABILITIES;
  return known.includes(value,);
}

/**
 Reports whether a value is one of the known sysctl assignments.

 @param value - candidate sysctl assignment

 @returns whether the value can be requested

 @example
 ```ts
 isContainerSysctl('net.ipv4.conf.all.src_valid_mark=1'); // true
 ```
 */
export function isContainerSysctl(value: string,): value is ContainerSysctl {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = KNOWN_CONTAINER_SYSCTLS;
  return known.includes(value,);
}

/**
 Reports whether a value is one of the known packages.

 @param value - candidate package name

 @returns whether the value can be requested

 @example
 ```ts
 isContainerPackage('wireguard-tools'); // true
 isContainerPackage('mesa'); // true
 isContainerPackage('openbsd-netcat'); // true
 isContainerPackage('rust-nightly'); // true
 ```
 */
export function isContainerPackage(value: string,): value is ContainerPackage {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = KNOWN_CONTAINER_PACKAGES;
  return known.includes(value,);
}

/**
 Reports whether a value is one of the known kernel modules.

 @param value - candidate kernel module name

 @returns whether the value can be required

 @example
 ```ts
 isContainerKernelModule('wireguard'); // true
 ```
 */
export function isContainerKernelModule(
  value: string,
): value is ContainerKernelModule {
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const known: readonly string[] = KNOWN_CONTAINER_KERNEL_MODULES;
  return known.includes(value,);
}

/**
 Validates one list of named container requirements.

 @param value - raw field value from the scenario

 @param field - field name shown in errors

 @param where - scenario or field description shown in errors

 @param isKnown - membership test for the allowlist

 @param known - allowlist names for the error message

 @returns checked names, or undefined when the field is absent

 @throws ScenarioError when the field is malformed, unknown or repeats a name
 */
function validateKnownList<const Requirement extends string>({
  value,
  field,
  where,
  isKnown,
  known,
}: {
  readonly value: unknown;
  readonly field: string;
  readonly where: string;
  readonly isKnown: (candidate: string,) => candidate is Requirement;
  readonly known: readonly string[];
},): readonly Requirement[] | typeof NO_KNOWN_VALUES {
  if (value === undefined)
    return NO_KNOWN_VALUES;
  if (!Array.isArray(value,)) {
    throw new ScenarioError(`${where}: "${field}" must be an array`,);
  }
  /**
   Checked names in declaration order.
   */
  const checked: Requirement[] = [];
  /**
   Names already seen, so one request cannot repeat a right or package.
   */
  const seen = new Set<Requirement>();
  for (const entry of value as readonly unknown[]) {
    if ((typeof entry) !== 'string') {
      throw new ScenarioError(`${where}: "${field}" entries must be strings`,);
    }
    if (!isKnown(entry,)) {
      throw new ScenarioError(
        `${where}: "${field}" does not know ${JSON.stringify(entry,)}; known values are ${known.join(', ',)}`,
      );
    }
    if (seen.has(entry,)) {
      throw new ScenarioError(`${where}: "${field}" repeats ${JSON.stringify(entry,)}`,);
    }
    seen.add(entry,);
    checked.push(entry,);
  }
  return checked;
}

/**
 Reports whether a folder path is recorder-owned or lies beneath one.

 @param folder - absolute folder path

 @returns whether the recorder already uses that folder
 */
function isRecorderOwnedFolder(folder: string,): boolean {
  return RECORDER_OWNED_FOLDERS.some(function matches(owned,): boolean {
    return (folder === owned) || folder.startsWith(`${owned}/`,);
  },);
}

/**
 Validates the optional writable folder list.

 @param value - raw `writableFolders` field

 @param where - error context

 @returns checked paths, or the absence sentinel
 */
function validateWritableFolders({
  value,
  where,
}: {
  readonly value: unknown;
  readonly where: string;
},): readonly string[] | typeof NO_KNOWN_VALUES {
  if (value === undefined)
    return NO_KNOWN_VALUES;
  if (!Array.isArray(value,)) {
    throw new ScenarioError(
      `${where}: "writableFolders" must be an array`,
    );
  }
  /**
   Checked folder paths in declaration order.
   */
  const checked: string[] = [];
  for (const entry of value as readonly unknown[]) {
    if ((typeof entry) !== 'string') {
      throw new ScenarioError(
        `${where}: "writableFolders" entries must be strings`,
      );
    }
    if (
      (!entry.startsWith('/',))
        || (entry === '/')
        || entry.endsWith('/',)
        || entry.endsWith('/.',)
        || entry.endsWith('/..',)
        || entry.includes('/./',)
        || entry.includes('/../',)
        || entry.includes('//',)
        || entry.includes('\0',)
        || entry.includes('\\',)
        || entry.includes(':',)
        || entry.includes(',',)
        || entry.includes(' ',)
        || entry.includes('\t',)
        || entry.includes('\n',)
    ) {
      throw new ScenarioError(
        `${where}: "writableFolders" entry is not a safe absolute path: ${entry}`,
      );
    }
    if (isRecorderOwnedFolder(entry,)) {
      throw new ScenarioError(
        `${where}: "writableFolders" entry covers a recorder folder: ${entry}`,
      );
    }
    if (checked.includes(entry,)) {
      throw new ScenarioError(
        `${where}: "writableFolders" repeats ${JSON.stringify(entry,)}`,
      );
    }
    checked.push(entry,);
  }
  return checked;
}

/**
 Validates a scenario's optional container requirements.

 @param value - raw `container` field from a scenario object

 @returns checked requirements, or undefined when absent

 @throws ScenarioError when the field is malformed or names an unknown right or package

 @example
 ```ts
 const requirements = validateContainerRequirements({
   capabilities: ['NET_ADMIN'],
 });
 ```
 */
export function validateContainerRequirements(
  value: unknown,
): ContainerRequirements | typeof NO_CONTAINER_REQUIREMENTS {
  if (value === undefined)
    return NO_CONTAINER_REQUIREMENTS;
  if (!isUnknownRecord(value,)) {
    throw new ScenarioError('scenario: "container" must be an object',);
  }
  /**
   Field description used in validation errors.
   */
  const where = 'scenario: "container"';
  /**
   Checked capability names.
   */
  const capabilities = validateKnownList({
    value: value.capabilities,
    field: 'capabilities',
    where,
    isKnown: isContainerCapability,
    known: KNOWN_CONTAINER_CAPABILITIES,
  },);
  /**
   Checked sysctl assignments.
   */
  const sysctls = validateKnownList({
    value: value.sysctls,
    field: 'sysctls',
    where,
    isKnown: isContainerSysctl,
    known: KNOWN_CONTAINER_SYSCTLS,
  },);
  /**
   Checked package names.
   */
  const packages = validateKnownList({
    value: value.packages,
    field: 'packages',
    where,
    isKnown: isContainerPackage,
    known: KNOWN_CONTAINER_PACKAGES,
  },);
  /**
   Checked kernel module names.
   */
  const kernelModules = validateKnownList({
    value: value.kernelModules,
    field: 'kernelModules',
    where,
    isKnown: isContainerKernelModule,
    known: KNOWN_CONTAINER_KERNEL_MODULES,
  },);
  /**
   Checked writable folders.
   */
  const writableFolders = validateWritableFolders({
    value: value.writableFolders,
    where,
  },);
  /**
   Checked service manager name.
   */
  const serviceManager = validateServiceManager({
    value: value.serviceManager,
    where,
  },);
  /**
   Checked pre-recording commands.
   */
  const beforeRecording = validatePreparationSteps({
    value: value.beforeRecording,
    where,
  },);
  if (
    (beforeRecording !== NO_PREPARATION_STEPS)
      && (serviceManager !== 'systemd')
  ) {
    throw new ScenarioError(
      `${where}: "beforeRecording" needs "serviceManager": "systemd"`,
    );
  }
  return {
    ...capabilities === NO_KNOWN_VALUES ? {} : { capabilities, },
    ...sysctls === NO_KNOWN_VALUES ? {} : { sysctls, },
    ...packages === NO_KNOWN_VALUES ? {} : { packages, },
    ...kernelModules === NO_KNOWN_VALUES ? {} : { kernelModules, },
    ...writableFolders === NO_KNOWN_VALUES ? {} : { writableFolders, },
    ...serviceManager === NO_CONTAINER_SERVICE_MANAGER ? {} : { serviceManager, },
    ...beforeRecording === NO_PREPARATION_STEPS ? {} : { beforeRecording, },
  };
}

/**
 Builds the optional scenario field carrying validated container requirements.

 @param value - raw `container` field from a scenario object

 @returns an object with `container` when the scenario declared it, or an empty object

 @throws ScenarioError when the field is malformed or names an unknown right or package

 @example
 ```ts
 const field = containerFieldOf({ capabilities: ['NET_ADMIN'] });
 ```
 */
export function containerFieldOf(value: unknown,): {
  readonly container?: ContainerRequirements;
} {
  /**
   Validated requirements or the absence sentinel.
   */
  const requirements = validateContainerRequirements(value,);
  if (requirements === NO_CONTAINER_REQUIREMENTS)
    return {};
  return { container: requirements, };
}

/**
 Builds the Podman arguments for a scenario's requested container rights.

 Capabilities become `--cap-add` flags, sysctls become `--sysctl` arguments
 and writable folders become `--tmpfs` mounts. Packages are checked by
 validation and supplied by the recording image, so they add no run argument;
 the network stays `--network=none`.

 @param requirements - checked container requirements, or absent for none

 @returns Podman arguments for the requested extra rights

 @example
 ```ts
 const args = containerRequirementArguments({ capabilities: ['NET_ADMIN'] });
 ```
 */
export function containerRequirementArguments(
  requirements: ContainerRequirements = {},
): readonly string[] {
  /**
   Podman arguments in deterministic order.
   */
  const args: string[] = [];
  for (const capability of requirements.capabilities ?? []) {
    args.push(`--cap-add=${capability}`,);
  }
  for (const sysctl of requirements.sysctls ?? []) {
    args.push(
      '--sysctl',
      sysctl,
    );
  }
  for (const folder of requirements.writableFolders ?? []) {
    args.push(
      '--tmpfs',
      `${folder}:rw,mode=1777`,
    );
  }
  return args;
}
