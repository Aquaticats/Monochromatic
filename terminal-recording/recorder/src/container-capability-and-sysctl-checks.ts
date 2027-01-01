/**
 Checking requested Linux capabilities and sysctl values inside the
 recording container.
 */

import type {
  ContainerCapability,
  ContainerRequirements,
} from './container-requirements.ts';
import {
  readRequiredText,
  type RequirementProbeEnvironment,
} from './container-requirement-command.ts';
import { MissingContainerRequirementError, } from './errors.ts';

/**
 Linux capability bit numbers for the capabilities a scenario can request.
 */
const CAPABILITY_BITS: Readonly<Record<ContainerCapability, number>> = {
  NET_ADMIN: 12,
};

/**
 Checks that every requested capability is effective in this process.

 @param requirements - requested container requirements

 @param environment - file reader used to read `/proc/self/status`

 @throws MissingContainerRequirementError when a capability is absent

 @example
 ```ts
 await checkCapabilities({ requirements: { capabilities: ['NET_ADMIN'] }, environment });
 ```
 */
export async function checkCapabilities({
  requirements,
  environment,
}: {
  readonly requirements: ContainerRequirements;
  readonly environment: RequirementProbeEnvironment;
},): Promise<void> {
  /**
   Requested capability names.
   */
  const capabilities = requirements.capabilities ?? [];
  if (capabilities.length === 0)
    return;
  /**
   Required capability reported when the status file cannot be read.
   */
  const firstCapability = capabilities[0] ?? 'NET_ADMIN';
  /**
   Process status text holding CapEff.
   */
  const status = await readRequiredText({
    environment,
    path: '/proc/self/status',
    kind: 'capability',
    name: firstCapability,
  },);
  /**
   Capability bit field line from the process status.
   */
  const capEffLine = status.split('\n',)
    .find(function isCapEff(line,): boolean {
      return line.startsWith('CapEff:',);
    },);
  if (capEffLine === undefined) {
    throw new MissingContainerRequirementError({
      kind: 'capability',
      name: firstCapability,
      detail: '/proc/self/status has no CapEff line',
    },);
  }
  /**
   Trimmed effective capability bit mask text.
   */
  const rawBits = capEffLine
    .slice('CapEff:'.length,)
    .trim();
  /**
   Numeric effective capability bit mask.
   */
  const bits = Number.parseInt(
    rawBits,
    16,
  );
  /**
   Capability status shown in the failure diagnostic.
   */
  const observed = Number.isNaN(bits,) ? 'not a number' : rawBits;
  for (const capability of capabilities) {
    /**
     Bit number of the requested capability.
     */
    const bit = CAPABILITY_BITS[capability];
    /**
     Bit mask of the requested capability.
     */
    const mask = 2 ** bit;
    if (Number.isNaN(bits,) || ((bits & mask) !== mask)) {
      throw new MissingContainerRequirementError({
        kind: 'capability',
        name: capability,
        detail: `/proc/self/status CapEff is ${observed}`,
      },);
    }
  }
}

/**
 Checks that every requested sysctl has its requested value.

 @param requirements - requested container requirements

 @param environment - file reader used for `/proc/sys`

 @throws MissingContainerRequirementError when a sysctl is absent or different

 @example
 ```ts
 await checkSysctls({ requirements: { sysctls: ['net.ipv4.conf.all.src_valid_mark=1'] }, environment });
 ```
 */
export async function checkSysctls({
  requirements,
  environment,
}: {
  readonly requirements: ContainerRequirements;
  readonly environment: RequirementProbeEnvironment;
},): Promise<void> {
  await Promise.all((requirements.sysctls ?? [])
    .map(async function checkSysctl(sysctl,): Promise<void> {
      /**
       Position of the value separator in the requested assignment.
       */
      const equals = sysctl.indexOf('=',);
      /**
       Sysctl key without its value.
       */
      const key = sysctl.slice(
        0,
        equals,
      );
      /**
       Requested sysctl value.
       */
      const expected = sysctl
        .slice(equals + 1,);
      /**
       Sysctl key with dots replaced by path separators.
       */
      const keyPath = key.replaceAll(
        '.',
        '/',
      );
      /**
       Path of the sysctl file in procfs.
       */
      const path = `/proc/sys/${keyPath}`;
      /**
       Current sysctl value.
       */
      const current = (await readRequiredText({
        environment,
        path,
        kind: 'sysctl',
        name: sysctl,
      },)).trim();
      if (current !== expected) {
        throw new MissingContainerRequirementError({
          kind: 'sysctl',
          name: sysctl,
          detail: `${path} is ${JSON.stringify(current,)}, expected ${JSON.stringify(expected,)}`,
        },);
      }
    },),);
}
