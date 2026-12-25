/**
 Podman route configuration: the command that drives Podman, the container
 image a job gets when it names none, and the name rule.

 The route drives the `podman` command and never touches a rootless storage
 directory itself, so a host's Podman settings stay Podman's own.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { parseToolCommand, } from '../../libvirt-tools.ts';
import { validateGcloudName, } from '../machine-name-rules.ts';

//region Command

/**
 Environment variable naming the command that runs `podman`, as a JSON array of
 non-empty strings, as `MVM_BEAM_COMMAND` names `beam`.
 */
export const PODMAN_COMMAND_ENV: string = 'MVM_PODMAN_COMMAND';

/**
 Advice shown when the `podman` command cannot be found or started.
 */
export const PODMAN_REMEDY: string =
  'The podman route needs the Podman command (`podman`) on PATH, or MVM_PODMAN_COMMAND set to a JSON array naming it (for example ["podman"]).';

/**
 The command mvm runs for every Podman operation, read at call time so a test
 can point it at a stand-in.

 @returns executable followed by its leading arguments

 @throws {@link ToolCommandConfigError} when the variable is not a JSON array of non-empty strings

 @example
 ```ts
 podmanCommand(); // ['podman']
 ```
 */
export function podmanCommand(): readonly [
  string,
  ...string[],
] {
  /**
   Value of the variable, empty text when unset.
   */
  const value = process.env[PODMAN_COMMAND_ENV] ?? '';
  if (value === '')
    return ['podman',];
  return parseToolCommand({
    example: JSON.stringify(['podman',],),
    value,
    variable: PODMAN_COMMAND_ENV,
  },);
}

//endregion Command

//region Image and names

/**
 Plain Ubuntu image the recipe and a container job without the repository's
 lock start from: the container base the recipe needs.
 */
export const PODMAN_BASE_IMAGE: string = 'docker.io/library/ubuntu:24.04';

/**
 Plain container image a job gets when it names none and no lock file can be
 found; the dev-tools recipe image is the default when a lock is found.
 */
export const PODMAN_DEFAULT_IMAGE: string = PODMAN_BASE_IMAGE;

/**
 Command a created container runs so it stays alive between `exec` calls.
 */
export const PODMAN_IDLE_COMMAND: readonly string[] = [
  'sleep',
  'infinity',
];

/**
 Validates a machine name for a Podman container, the same rule every other
 backend applies.

 @param name - candidate machine name without the mvm- prefix

 @throws Error when the resulting mvm-<name> is not a valid name

 @example
 ```ts
 validatePodmanName('dev-01'); // OK
 ```
 */
export function validatePodmanName(name: string,): void {
  validateGcloudName(name,);
}

/**
 Last name a container carries on Podman, with mvm's prefix.

 @param name - machine name without mvm's prefix

 @returns full container name

 @example
 ```ts
 podmanContainerName('dev-01'); // 'mvm-dev-01'
 ```
 */
export function podmanContainerName(name: string,): string {
  return `${VM_PREFIX}${name}`;
}

//endregion Image and names
