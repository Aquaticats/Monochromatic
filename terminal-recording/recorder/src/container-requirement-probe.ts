/**
 Checking one scenario's requested container rights, packages and kernel
 modules before recording starts.

 A missing requirement ends the recording with a
 {@link MissingContainerRequirementError} named by kind and value, so the
 replay check reports which requirement the container lacked instead of a
 changed recording.
 */

import {
  checkCapabilities,
  checkSysctls,
} from './container-capability-and-sysctl-checks.ts';
import {
  CONTAINER_PROBE_ENVIRONMENT,
  type RequirementProbeEnvironment,
} from './container-requirement-command.ts';
import type {
  ContainerRequirements,
} from './container-requirements.ts';
import {
  checkKernelModules,
  checkPackages,
} from './container-package-and-module-checks.ts';

/**
 Checks one scenario's requested container facilities in the running
 container.

 @param requirements - validated container requirements, or absent for none

 @param environment - file reader and command runner, replaceable in tests

 @throws MissingContainerRequirementError naming the first missing facility

 @example
 ```ts
 await checkContainerRequirements({ requirements: { capabilities: ['NET_ADMIN'] } });
 ```
 */
export async function checkContainerRequirements({
  requirements,
  environment = CONTAINER_PROBE_ENVIRONMENT,
}: {
  readonly requirements?: ContainerRequirements;
  readonly environment?: RequirementProbeEnvironment;
},): Promise<void> {
  if (requirements === undefined)
    return;
  await checkCapabilities({
    requirements,
    environment,
  },);
  await checkSysctls({
    requirements,
    environment,
  },);
  await checkPackages({
    requirements,
    environment,
  },);
  await checkKernelModules({
    requirements,
    environment,
  },);
}
