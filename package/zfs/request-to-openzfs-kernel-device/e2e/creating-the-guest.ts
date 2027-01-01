// Creating the guest the recipe works in.
//
// What:  names the image word and the size words `mvm create` takes for the run's options, and hands them to the
//        create step that makes the machine and recovers from a failed create.

import {
  createBoundsOf,
  type CreateBounds,
  createTheMachine,
} from './create-the-machine-step.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region Creating the guest

/**
 Create the guest, refusing a name another run already holds, and leave no machine behind when it fails.

 The step itself is `create-the-machine-step.ts`, which also holds the bound a create runs under and the removal of a
 machine a failed create asked for.

 @param options - the run's options

 @param bounds - the bounds the create and its removal run under, or {@link createBoundsOf} for the ones every run of
 this recipe takes; a check names shorter ones so a removal on the shipped bounds is not held on this host

 @throws Error naming the name a listing already holds, or the create's own failure beside what became of its machine

 @example
 ```ts
 await create({ options, });
 ```
 */
export async function create({
  options,
  bounds = createBoundsOf({ backend: options.backend, },),
}: {
  readonly options: Options;
  readonly bounds?: CreateBounds;
},): Promise<void> {
  /**
   The image word `mvm create` is given: the run's own catalogue name, then its own template, then the backend's
   default. A libvirt guest's `--image` names a custom template, which `prepare` then only asserts; a cloud
   backend's names a catalogue image, which `prepare` still installs and builds against, so the two are separate
   options.
   */
  const imageWord = options.guestImage
    ?? options.image
    ?? options.backend
      .defaultGuestImage;
  /**
   The size words `mvm create` is given after its image word: the floors a backend without named sizes takes, which a
   gate names so its machine is made at the size its work needs. The caller's needs beside the recipe's own come next,
   and the time after which the provider deletes the machine
   follows them when the caller named one.
   */
  const sizeWords: readonly string[] = [
    ...((options.vcpus === undefined) ? [] : [
      '--vcpus',
      options.vcpus,
    ]),
    ...((options.memoryGiB === undefined) ? [] : [
      '--memory',
      options.memoryGiB,
    ]),
    ...options.vmNeeds
      .filter(function isNotAskedForAlready(need: string,): boolean {
        return !options.backend
          .createMachineKindWords
          .includes(need,);
      },)
      .flatMap(function wordsOf(need: string,): readonly string[] {
        return [
          '--needs-vm',
          need,
        ];
      },),
    ...((options.deleteAfter === undefined) ? [] : [
      '--delete-after',
      options.deleteAfter,
    ]),
    ...((options.rental === undefined) ? [] : [
      '--rental',
      options.rental,
    ]),
    ...((options.quotaWaitSeconds === undefined) ? [] : [
      '--quota-wait-seconds',
      options.quotaWaitSeconds,
    ]),
  ];
  await createTheMachine({
    logDir: options.logDir,
    name: options.name,
    backend: options.backend,
    bounds,
    ...((imageWord === undefined) ? {} : { imageWord, }),
    ...((sizeWords.length === 0) ? {} : { sizeWords, }),
  },);
}

//endregion Creating the guest
