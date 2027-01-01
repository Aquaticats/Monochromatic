/**
 What only a guest on this machine can be, refused by name on every backend that
 rents machines, before anything is rented or billed.

 The ReactOS image is installed here from ReactOS's nightly builds, and no
 provider offers it: without this refusal, Hetzner would read `reactos` as an
 image slug it does not have, OVHcloud would search its catalogue for it, and
 Beam would pass the word on. A screen is a video card in a guest's libvirt
 definition, which a rented machine does not have here.

 @module
 */

import type { ScreenMode, } from '../screen-mode.ts';
import type {
  Backend,
  BackendKind,
} from './types.ts';

/**
 Refuses an ask only a guest on this machine can honour.

 @param image - the image asked for, or `undefined`

 @param kind - the rented backend's name

 @param screen - the screen setting asked for, or `undefined`

 @throws Error when the ReactOS image or a screen was asked for

 @example
 ```ts
 refuseOnARentedMachine({ image: 'reactos', kind: 'ovh' }); // throws
 ```
 */
export function refuseOnARentedMachine({
  image,
  kind,
  screen,
}: {
  readonly image?: string;
  readonly kind: BackendKind;
  readonly screen?: ScreenMode;
},): void {
  if (image === 'reactos') {
    throw new Error(
      `the reactos image is installed from ReactOS's nightly builds into a guest on this machine, and the ${kind} backend rents machines from the images its provider offers, none of which is ReactOS: use --backend libvirt`,
    );
  }
  if (screen === 'on') {
    throw new Error(
      `--screen on gives a guest on this machine a video card that mvm screenshot reads, and a machine on the ${kind} backend runs where no screen of it is reachable from here: drop --screen on, or use --backend libvirt`,
    );
  }
}

/**
 A rented backend whose create and run refuse what only a guest on this machine
 can be.

 @param backend - the rented backend

 @param kind - its name

 @returns the same backend with the refusals in front of create and run

 @example
 ```ts
 const ovh = refusingWhatOnlyThisMachineMakes({ backend: ovhBackend, kind: 'ovh' });
 ```
 */
export function refusingWhatOnlyThisMachineMakes({
  backend,
  kind,
}: {
  readonly backend: Backend;
  readonly kind: BackendKind;
},): Backend {
  return {
    ...backend,
    create: async function createUnlessLocalOnly(args,): ReturnType<Backend['create']> {
      refuseOnARentedMachine({
        kind,
        ...args,
      },);
      return await backend.create(args,);
    },
    run: async function runUnlessLocalOnly(args,): ReturnType<Backend['run']> {
      refuseOnARentedMachine({
        kind,
        ...args,
      },);
      return await backend.run(args,);
    },
  };
}
