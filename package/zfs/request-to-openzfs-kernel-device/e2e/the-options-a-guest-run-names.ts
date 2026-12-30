// The options a guest run names and how its command line is read.
//
// What:  the options every step of the guest recipe takes, and the parser that refuses an unknown option before
//        any step reaches a guest.

import {
  join,
  resolve,
} from 'node:path';
import { parseArgs, } from 'node:util';

import {
  type GuestBackend,
  resolveGuestBackend,
} from './guest-backend.ts';
import {
  MAX_ADD_SUITE_GUESTS,
} from './the-add-suite-split-across-guests.ts';

//region The options a run names

/**
 The options every step of the guest recipe reads.
 */
export type Options = {
  readonly step: string;
  readonly name: string;
  readonly logDir: string;
  readonly crate: string;
  readonly wrapperCrate: string;
  readonly keepGuest: boolean;
  /**
   The folder `zfs-add-build` writes the prebuilt wrapper and add test program into, or `undefined` for the older
   route that builds inside the guest.
   */
  readonly addTestsBuildDir?: string;
  /**
   The folder the library tests build writes the removal-lineage archive, list and plan into, or `undefined` for another step.
   */
  readonly libraryTestsBuildDir?: string;
  /**
   How many guests the `zfs-add-suite` step shares the add tests over, or `undefined` for its own default of two.
   */
  readonly suiteGuests?: number;
  /**
   The word only tests whose full name holds it run, or `undefined` when every add test runs.
   */
  readonly suiteOnly?: string;
  /**
   How many times each guest runs its assigned tests, or `undefined` for once.
   */
  readonly suiteRepeats?: number;
  /**
   Which share of a `this-machine` suite run this process is, or `undefined` for a rented suite.
   */
  readonly suiteShareIndex?: number;
  /**
   The folder holding every share's downloaded log for the final check, or `undefined` for another step.
   */
  readonly suiteLogsDir?: string;
  /**
   The `mvm` custom template the guest is made from,
   or `undefined` for the Ubuntu 24.04 image the recipe prepares itself.
   */
  readonly image?: string;
  /**
   The image word a cloud backend's own catalogue is asked for,
   or `undefined` for the backend's default.
   A cloud image is a catalogue name, not a template, so `prepare` still installs and builds.
   */
  readonly guestImage?: string;
  /**
   The fewest virtual CPUs `mvm create` is asked for, or `undefined` when this run names none.
   */
  readonly vcpus?: string;
  /**
   The least memory `mvm create` is asked for, in gibibytes, or `undefined` when this run names none.
   */
  readonly memoryGiB?: string;
  /**
   What the caller needs that only a virtual machine gives, as `mvm create --needs-vm` takes it, one entry for each.
   */
  readonly vmNeeds: readonly string[];
  /**
   How long after its start the provider deletes the machine whatever happens here, as `mvm create --delete-after`
   takes it, or `undefined` when this run names none. Only Google Cloud's create takes the option.
   */
  readonly deleteAfter?: string;
  /**
   The kernel release the prepared guest must boot,
   or `undefined` to take the release the guest answers with.
   */
  readonly kernelRelease?: string;
  /**
   The backend every guest command and every `mvm` of this run is made for.
   */
  readonly backend: GuestBackend;
};

/**
 Read the guest count `--suite-guests` names, refusing a word that is no whole number or a count out of range.

 This runs while the options are read, before any step rents or builds anything.

 @param value - the option's text

 @returns the whole guest count between one and the most the split supports

 @throws Error when the text is not a whole number in the supported range

 @example
 ```ts
 parseSuiteGuestCount('2'); // 2
 ```
 */
export function parseSuiteGuestCount(value: string,): number {
  /**
   The number the option's text parses to, which is NaN for a word that is no number.
   */
  const count = Number(value,);
  /**
   Whether the option parsed to a whole number.
   */
  const wholeNumber = Number.isInteger(count,);
  /**
   Whether the whole number is below the supported range.
   */
  const belowRange = count < 1;
  /**
   Whether the whole number is above the most the split supports.
   */
  const aboveRange = count > MAX_ADD_SUITE_GUESTS;
  if (
    (!wholeNumber)
      || belowRange
      || aboveRange
  )
    throw new Error(`--suite-guests must be a whole number from 1 to ${MAX_ADD_SUITE_GUESTS}, and '${value}' was named`,);
  return count;
}

/**
 Read the repeat count `--suite-repeat` names, refusing a word that is no positive whole number.

 @param value - the option's text

 @returns the positive whole repeat count

 @throws Error when the text is not a positive whole number

 @example
 ```ts
 parseSuiteRepeatCount('10'); // 10
 ```
 */
export function parseSuiteRepeatCount(value: string,): number {
  if (value === '')
    return 1;
  /**
   The number the option's text parses to, which is NaN for a word that is no number.
   */
  const count = Number(value,);
  if ((!Number.isInteger(count,)) || (count < 1))
    throw new Error(`--suite-repeat must be a positive whole number, and '${value}' was named`,);
  return count;
}

/**
 Read the share index `--suite-share-index` names, refusing a word that is no whole number below zero.

 @param value - the option's text

 @returns the share index

 @throws Error when the text is not a whole number at least zero

 @example
 ```ts
 parseSuiteShareIndex('0'); // 0
 ```
 */
export function parseSuiteShareIndex(value: string,): number {
  /**
   A suite-guest count the operator typed, read as a number before it is compared with the bound.
   */
  const index = Number(value,);
  if ((!Number.isInteger(index,)) || (index < 0))
    throw new Error(`--suite-share-index must be a whole number at least zero, and '${value}' was named`,);
  return index;
}

/**
 The step, the guest name, the log directory, the crate source directory and whether `all` keeps the guest.

 An option this recipe does not know ends the run before any step. It was dropped without a word until 2026-12-23, and the
 rented gate's `--delete-after` never reached `mvm`: its machine had no end although the gate had asked for one.

 @returns the options this run named, with the defaults the recipe gives

 @throws TypeError when an option is not one of these, or one that takes a value has none

 @example
 ```ts
 node e2e/run-fixture.ts create
 ```
 */
export async function parseFixtureOptions(): Promise<Options> {
  /**
   The step word this run named and the options after it.
   */
  const [step = '', ...rest] = process.argv
    .slice(2);
  /**
   The parsed option values, strict so an unknown option ends the run.
   */
  const { values, } = parseArgs({
    args: rest,
    options: {
      'add-tests-build-dir': { type: 'string', },
      'library-tests-build-dir': { type: 'string', },
      backend: { type: 'string', },
      crate: { type: 'string', },
      'delete-after': { type: 'string', },
      'guest-image': { type: 'string', },
      image: { type: 'string', },
      'keep-guest': { type: 'boolean', },
      'kernel-release': { type: 'string', },
      'log-dir': { type: 'string', },
      memory: { type: 'string', },
      name: { type: 'string', },
      'needs-vm': {
        type: 'string',
        multiple: true,
      },
      'suite-guests': { type: 'string', },
      'suite-logs-dir': { type: 'string', },
      'suite-only': { type: 'string', },
      'suite-repeat': { type: 'string', },
      'suite-share-index': { type: 'string', },
      vcpus: { type: 'string', },
      'wrapper-repository': { type: 'string', },
    },
    strict: true,
  },);
  /**
   The package folder this recipe lives in.
   */
  const packageDir = join(
    import.meta.dirname,
    '..'
  );
  /**
   The prebuilt add tests build folder the run named, or absent when it named none.
   */
  const addTestsBuildDir = values['add-tests-build-dir'];
  /**
   The backend word this run gave, or absent when it gave none.
   */
  const backendWord = values.backend;
  return {
    step,
    name: values.name ?? 'zfs-step-2-fixture',
    logDir: values['log-dir'] ?? join(
      packageDir,
      'target',
      'e2e-logs'
    ),
    crate: values.crate ?? packageDir,
    wrapperCrate: values['wrapper-repository'] ?? join(
      import.meta.dirname,
      '../../../..'
    ),
    keepGuest: values['keep-guest'] ?? false,
    ...((addTestsBuildDir === undefined) ? {} : { addTestsBuildDir: resolve(addTestsBuildDir,), }),
    ...((values['library-tests-build-dir'] === undefined) ? {} : {
      libraryTestsBuildDir: resolve(values['library-tests-build-dir'],),
    }),
    ...((values['suite-guests'] === undefined) ? {} : {
      suiteGuests: parseSuiteGuestCount(values['suite-guests'],),
    }),
    ...((values['suite-only'] === undefined) ? {} : { suiteOnly: values['suite-only'], }),
    ...((values['suite-repeat'] === undefined) ? {} : {
      suiteRepeats: parseSuiteRepeatCount(values['suite-repeat'],),
    }),
    ...((values['suite-share-index'] === undefined) ? {} : {
      suiteShareIndex: parseSuiteShareIndex(values['suite-share-index'],),
    }),
    ...((values['suite-logs-dir'] === undefined) ? {} : { suiteLogsDir: resolve(values['suite-logs-dir'],), }),
    ...((values.image === undefined) ? {} : { image: values.image, }),
    ...((values['guest-image'] === undefined) ? {} : { guestImage: values['guest-image'], }),
    ...((values.vcpus === undefined) ? {} : { vcpus: values.vcpus, }),
    ...((values.memory === undefined) ? {} : { memoryGiB: values.memory, }),
    vmNeeds: values['needs-vm'] ?? [],
    ...((values['delete-after'] === undefined) ? {} : { deleteAfter: values['delete-after'], }),
    ...((values['kernel-release'] === undefined) ? {} : { kernelRelease: values['kernel-release'], }),
    // The one place this run takes its machine from: the run's own word, then `MVM_BACKEND`; a run that names
    // neither refuses here, before any step reaches a guest.
    backend: await resolveGuestBackend({
      ...((backendWord === undefined) ? {} : { raw: backendWord, }),
      env: process.env,
    },),
  };
}

//endregion The options a run names
