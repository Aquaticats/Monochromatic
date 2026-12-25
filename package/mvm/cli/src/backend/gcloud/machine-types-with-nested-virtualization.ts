/**
 Which Google Cloud machine types give their guest a `/dev/kvm`, so a virtual
 machine can run inside the machine.

 Google Cloud takes `--enable-nested-virtualization` for every machine type and
 makes a machine without `/dev/kvm` where the type has no such feature, and no
 field of its machine-type listing says which have it. So the series that have it
 are named here, and a job that needs KVM is offered no other.

 @module
 */

import type { VirtualMachineNeed, } from '../machine-kind.ts';
import type { GcloudCreateAttempt, } from './create-size-types.ts';
import type { GcloudMachineType, } from './types.ts';

//region Series

/**
 Machine series whose guest had `/dev/kvm` when one machine of each was made with
 `--enable-nested-virtualization` on 2026-12-25. E2, N2D and C2D were made the
 same way and had none, which agrees with Google's page on nested virtualization.
 The readings are in
 `package/mvm/cli/doc/which-google-machines-can-run-virtual-machines-inside.md`.
 */
const SERIES_WITH_NESTED_VIRTUALIZATION: ReadonlySet<string> = new Set([
  'c2',
  'c3',
  'c4',
  'n1',
  'n2',
  'n4',
  'n4d',
],);

/**
 Whether a machine type belongs to a series whose guest can have `/dev/kvm`.

 @param machineType - machine type name

 @returns whether virtual machines can run inside it

 @example
 ```ts
 hasNestedVirtualization('n2-standard-8'); // true
 hasNestedVirtualization('e2-standard-8'); // false
 ```
 */
export function hasNestedVirtualization(machineType: string,): boolean {
  return SERIES_WITH_NESTED_VIRTUALIZATION.has(machineType.split('-',)[0] ?? '',);
}

//endregion Series

//region Needs

/**
 Leaves out the machine types that cannot meet a job's needs.

 @param named - machine type the caller named, or `''`

 @param needs - needs the job declared

 @param types - machine types the selected zones offer

 @returns the types that meet the needs

 @throws Error when the job needs KVM and the named type has none

 @example
 ```ts
 machineTypesThatMeetTheNeeds({ named: '', needs: ['kvm'], types });
 ```
 */
export function machineTypesThatMeetTheNeeds({
  named,
  needs,
  types,
}: {
  readonly named: string;
  readonly needs: readonly VirtualMachineNeed[];
  readonly types: readonly GcloudMachineType[];
},): readonly GcloudMachineType[] {
  if (!needs.includes('kvm',))
    return types;
  if ((named !== '') && (!hasNestedVirtualization(named,))) {
    throw new Error(
      `nothing was rented: the job needs KVM, and a Google Cloud machine of the type ${named} has no /dev/kvm; name a type of one of the series ${
        [...SERIES_WITH_NESTED_VIRTUALIZATION,].join(', ',)
      }, or name none and let the floors choose one`,
    );
  }
  return types.filter(function canRunMachinesInside(type,) {
    return hasNestedVirtualization(type.name,);
  },);
}

/**
 Marks each attempt of a job that needs KVM to ask for nested virtualization.

 @param attempts - attempts in the order they are tried

 @param needs - needs the job declared

 @returns the attempts, marked when the job needs KVM

 @throws Error when the job needs KVM and an attempt's type has none, which is
 the custom type made when no predefined type meets the floors

 @example
 ```ts
 attemptsThatMeetTheNeeds({ attempts, needs: ['kvm'] });
 ```
 */
export function attemptsThatMeetTheNeeds({
  attempts,
  needs,
}: {
  readonly attempts: readonly GcloudCreateAttempt[];
  readonly needs: readonly VirtualMachineNeed[];
},): readonly GcloudCreateAttempt[] {
  if (!needs.includes('kvm',))
    return attempts;
  return attempts.map(function askForNested(attempt,): GcloudCreateAttempt {
    if (!hasNestedVirtualization(attempt.machineType,)) {
      throw new Error(
        `nothing was rented: the job needs KVM, and no Google Cloud machine type with /dev/kvm has ${String(attempt.vcpus,)} vCPUs and ${String(attempt.memoryGiB,)} GiB in the selected zones; ask for less or name other zones`,
      );
    }
    return {
      ...attempt,
      nestedVirtualization: true,
    };
  },);
}

//endregion Needs
