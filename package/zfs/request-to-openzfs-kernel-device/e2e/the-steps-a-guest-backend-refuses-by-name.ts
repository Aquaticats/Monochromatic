// The steps a guest backend refuses by name before anything is created.
//
// What:  holds that every power-cycle step is a step the recipe knows, that a backend which cannot power-cycle its
//        guest refuses each such step by name, and that libvirt and a step whose subject is no power cycle still run.

import {
  GUEST_BACKENDS,
  type GuestBackend,
  POWER_CYCLE_STEPS,
  refuseAStepThatNeedsAPowerCycle,
} from './guest-backend.ts';
import { hold, } from './the-claims-the-guest-backend-check-holds.ts';

//region Steps refused by name

/**
 Whether a step runs on a backend without being refused.

 @param backend - the backend this run resolved

 @param step - the step the run named

 @returns true, because a refusal throws before this returns

 @example
 ```ts
 aStepRunsOnABackend({ backend: GUEST_BACKENDS.libvirt, step: 'zfs-add' }); // true
 ```
 */
function aStepRunsOnABackend({
  backend,
  step,
}: {
  readonly backend: GuestBackend;
  readonly step: string;
}): boolean {
  refuseAStepThatNeedsAPowerCycle({
    backend,
    step,
  },);
  return true;
}

/**
 Hold that every power-cycle step is a step the recipe knows, and that a backend that cannot power-cycle refuses these
 steps by name while a backend that can and a step that needs no power cycle still run.

 @param recipeText - this package's recipe, read as text

 @example
 ```ts
 holdTheStepsAGuestBackendRefusesByName({ recipeText: 'const steps = {};' });
 ```
 */
export function holdTheStepsAGuestBackendRefusesByName({
  recipeText,
}: {
  readonly recipeText: string;
}): void {
  hold({
    claim: 'every power-cycle step is a step the recipe knows',
    holds: POWER_CYCLE_STEPS.every(function isAStepTheRecipeKnows(step: string,): boolean {
      return recipeText.includes(`'${step}':`,);
    },),
  },);
  for (const kind of [
    'ovh',
    'gcloud',
    'auto',
  ] as const) {
    for (const step of POWER_CYCLE_STEPS) {
      /**
       What the refusal said, so the claim rests on the words a person reads.
       */
      let said = '';
      try {
        refuseAStepThatNeedsAPowerCycle({
          backend: GUEST_BACKENDS[kind],
          step,
        },);
      }
      catch (caught) {
        said = String(caught,);
      }
      hold({
        claim: `${kind} refuses '${step}' by name before anything is created`,
        holds: said.includes(`step '${step}'`,) && said.includes(`backend '${kind}'`,),
      },);
      hold({
        claim: `libvirt still runs '${step}'`,
        holds: aStepRunsOnABackend({
          backend: GUEST_BACKENDS.libvirt,
          step,
        },),
      },);
    }
  }
  hold({
    claim: 'a step whose subject is not a power cycle runs on every backend',
    holds: aStepRunsOnABackend({
      backend: GUEST_BACKENDS.ovh,
      step: 'zfs-attach-arm',
    },),
  },);
}

//endregion Steps refused by name
