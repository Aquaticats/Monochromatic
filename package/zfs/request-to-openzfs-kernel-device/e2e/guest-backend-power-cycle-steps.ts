// Refusing a guest step whose subject is a reboot or a power cut on a backend that cannot power-cycle its guest.
//
// What:  names the steps that need a power cycle and refuses one on a backend whose mvm never stops, pauses, shelves or
//        resumes an instance.
// Why its own file: `guest-backend.ts` carries the backend record and is already at the linter's line limit; nothing
//        here needs that record beyond the backend argument.

import type {
  GuestBackend,
} from './guest-backend.ts';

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
