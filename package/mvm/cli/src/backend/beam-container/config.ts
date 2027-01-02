/**
 Beam container sandbox route configuration: the name rule, the idle limit and
 the placement word its price list publishes.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { validateBeamName, } from '../beam-configuration.ts';

//region Names

/**
 Validates a machine name for a Beam container sandbox.

 @param name - candidate machine name without the mvm- prefix

 @throws Error when the name is not a valid Beam name

 @example
 ```ts
 validateBeamContainerName('dev-01'); // OK
 ```
 */
export function validateBeamContainerName(name: string,): void {
  validateBeamName(name,);
}

/**
 Full application name a Beam sandbox is created under.

 @param name - machine name without mvm's prefix

 @returns full name with mvm's prefix

 @example
 ```ts
 beamContainerName('dev-01'); // 'mvm-dev-01'
 ```
 */
export function beamContainerName(name: string,): string {
  return `${VM_PREFIX}${name}`;
}

//endregion Names

//region Limits

/**
 Ubuntu release Beam's default container sandbox runs, read from the probe in
 `doc/what-a-beam-container-run-commit-starts-from.md`.
 */
export const BEAM_CONTAINER_DEFAULT_UBUNTU_RELEASE = '22.04';

/**
 Seconds a Beam sandbox stays warm before Beam ends it when the creator died:
 fifteen minutes*, the same idle limit a Beam machine has.
 */
export const BEAM_CONTAINER_TTL_SECONDS: number = 900;

/**
 Region word Beam's published sandbox prices cover.
 */
export const BEAM_CONTAINER_REGION: string = 'global';

//endregion Limits
