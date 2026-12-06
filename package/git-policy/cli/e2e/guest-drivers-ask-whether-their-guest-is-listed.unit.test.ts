/**
 What each end-to-end guest driver does with a machine listing that failed, held against the package's stand-in `mvm`.

 What:
  Each of the three drivers is started as a child, as a person starts it, with the word `create`,
  a guest's name and a log folder,
  and with the stand-in `mvm` first on that child's `PATH`.
  Three answers are held for each driver:
  a listing the provider refused, which must make the driver refuse and create nothing;
  a listing that names this guest, which must make it refuse and create nothing;
  and a listing that was read and names another guest, which must make it ask the recipe for the guest.

 Why:
  A listing whose command failed answers empty text through `captureHostCommand`,
  and `holdsGuestName` reads empty text as "no guest of that name",
  so before this change each driver asked the ZFS recipe for a guest that may already have stood.
  The record of issue 6829 (`doc/rented-machine-step-refusals-and-a-listing-that-failed.md`,
  "Every caller that asks whether a machine is listed, and what it does with \"not listed\"") says so, and says the
  three drivers keep the defect.

  Each driver is started with a home of this check's own, named in `CHECK_HOME` and answered by
  `bin/the-home-a-check-gives-its-children-for-tests.ts` with the home, the four `XDG_` folders and the `TMPDIR` a
  fixture's child is given, because a local `mvm create` keeps its machines under `homedir()` and a driver handed the
  account's home makes the account's store (issue 6716, `AGENTS.md` rule `THR`).

  No guest, no machine and no provider is reached:
  `create` is the first step of each driver and it reaches only two commands,
  the backend's listing and, when that listing was read and names none, the recipe's own `create`.
  The stand-in answers both:
  it answers each `list` from the fixture's answers file,
  and the fixture's stand-in `node` records the words of the recipe's step and ends zero,
  so a case reads whether the driver asked for a guest without any recipe of this package running.
 */
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { runGateCommand, } from '../bin/native-gate-run.ts';
import { createGateScratchDirectory, } from '../bin/stand-in-gate-programs-for-tests.ts';
import {
  createMvmStandIn,
  type StandInAnswer,
  standInCalls,
} from '../bin/stand-in-mvm-for-tests.ts';
import {
  theEnvironmentItsChildrenAreGiven,
  theHomeACheckGivesItsChildren,
} from '../bin/the-home-a-check-gives-its-children-for-tests.ts';
import {
  type GuestDriver,
  THE_GUEST_DRIVERS_A_HOST_SIDE_CHECK_STARTS,
} from './the-guest-drivers-a-host-side-check-starts-fixture.ts';

//region The fixtures of one answer

/**
 The guest each case names, which no provider is ever asked about.
 */
const GUEST_NAME = 'zh-r1';

/**
 Another guest a fixture's listing names, so a listing that was read can name a guest and still name none of this
 call's.
 */
const ANOTHER_GUEST = 'zh-r2';

/**
 The provider's own line about the instance listing, copied from
 `doc/a-provider-500-on-a-rented-machines-push-is-reported-as-a-step-that-exited-1.md`,
 where a round typed the same push by hand and the real `mvm` printed it on standard error.

 Its producer is `OvhApiError`'s constructor (`package/mvm/cli/src/backend/ovh/api.ts:568`), whose text is
 `OVHcloud ${method} ${path} answered ${status}: ${message}`, and the prefix `mvm: ` is what `cli.ts` writes around a
 caught value (`package/mvm/cli/src/cli.ts:459`). The project identifier is masked by `mvm`, as the record says.
 */
const PROVIDER_500_LINE = 'mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error';

/**
 The answer a listing gives when the provider refused it: status 1, with the provider's line on standard error.
 */
const UNREADABLE_LISTING: StandInAnswer = {
  status: 1,
  stderr: `${PROVIDER_500_LINE}\n`,
};

/**
 The listing a read machine gives when it names this guest, in the shape `mvm list` writes it: the name padded to a
 column, then the guest's state.
 */
const LISTING_HOLDING_THE_GUEST: StandInAnswer = {
  status: 0,
  stdout: `${GUEST_NAME}   active\n`,
};

/**
 The listing a read machine gives when it names another guest and none of this call's.
 */
const LISTING_HOLDING_ANOTHER_GUEST: StandInAnswer = {
  status: 0,
  stdout: `${ANOTHER_GUEST}   active\n`,
};

/**
 The listing command each driver asks, as a person would type it, which the provider's answer is against and which a
 refusal names.

 It is the stand-in's own fixture's backend word: `bin/mvm-guest-backend.ts` spells `ovh` as `--backend ovh`, and the
 stand-in names that backend in the environment it hands a child.
 */
const LISTING_COMMAND = 'mvm --backend ovh list';

//endregion The fixtures of one answer

//region The drivers a case drives

//endregion The drivers a case drives

//region Starting one driver's `create`

/**
 Milliseconds one driver's `create` may run before the runner stops it.

 A `create` step starts one listing command and, when the listing was read, one stand-in recipe step;
 a minute is far past what that costs, and a driver still running then is one this file has to stop rather than wait
 for.
 */
const ONE_CREATE_MILLISECONDS = 60_000;

/**
 What one driver's `create` printed and the status it ended with.
 */
type DriverRun = {
  /**
   The status the driver exited with.
   */
  readonly status: number;
  /**
   Everything it wrote on standard output.
   */
  readonly stdout: string;
  /**
   Everything it wrote on standard error, which a refusal is read from.
   */
  readonly stderr: string;
};

/**
 Start one driver's `create` step as a person starts it, with the stand-in `mvm` first on the child's `PATH`.

 The child is the driver's own file, run by this process's Node, so the case drives the shipped entry point and never a
 copy of it: the step word, the flags, the error a person reads and the exit status are the driver's own.

 @param driver - the driver to start, from this file's own folder

 @param answers - one list of answers per `mvm` verb the stand-in gives

 @returns how the driver ended, and the words of every recipe step it asked for

 @example
 ```ts
 const run = await runCreate({ driver: THE_GUEST_DRIVERS_A_HOST_SIDE_CHECK_STARTS[0], answers: { list: [UNREADABLE_LISTING] } });
 ```
 */
async function runCreate({
  driver,
  answers,
}: {
  readonly driver: GuestDriver;
  readonly answers: Readonly<Record<string, readonly StandInAnswer[]>>;
},): Promise<{ readonly run: DriverRun; readonly recipeCalls: readonly string[]; }> {
  await using standIn = await createMvmStandIn({ answers, },);
  await using scratch = await createGateScratchDirectory({ prefix: 'guest-driver-listing-', },);
  /**
   The home this case's driver is given, which is its own rather than this process's: a local `mvm create` makes a
   machine's folder and the folder its share is mounted from under the home it inherits, so a driver handed the account's
   home makes the account's store (issue 6716, `AGENTS.md` rule `THR`).

   The folder is named for the driver, because the three drivers' cases run beside each other and two of them must never
   read one store.
   */
  const house = await theHomeACheckGivesItsChildren({ name: `guest-driver-listing-${driver.file}`, },);
  /**
   The driver's own words: the step every one of the three names first, then the guest and the folder its logs go in.
   */
  const outcome = await runGateCommand({
    program: process.execPath,
    args: [
      join(import.meta.dirname, driver.file,),
      'create',
      '--name',
      GUEST_NAME,
      '--log-dir',
      join(scratch.path, 'logs',),
    ],
    deadlineMilliseconds: ONE_CREATE_MILLISECONDS,
    // The home of the check's own first, then the stand-in's own words: the stand-in's `PATH` is what makes the child
    // find it, and a record built from this process's environment would put the account's `PATH` in its place.
    environment: {
      ...theEnvironmentItsChildrenAreGiven({ folders: house, },),
      ...standIn.environment,
    } as NodeJS.ProcessEnv,
    workingDirectory: scratch.path,
  },);
  return {
    run: {
      status: outcome.status,
      stdout: outcome.stdout,
      stderr: outcome.stderr,
    },
    // The recipe's own `create` is what makes a guest, and the record of its words is where a case reads whether a
    // driver asked for one.
    recipeCalls: await standInCalls({ path: standIn.recipeCallsPath, },),
  };
}

//endregion Starting one driver's `create`

await describe({
  name: '',
  children: THE_GUEST_DRIVERS_A_HOST_SIDE_CHECK_STARTS.map(function casesOfOneDriver(driver: GuestDriver,) {
    return describe({
      name: driver.file,
      children: [
        //region A listing that could not be read

        it({
          name: 'refuses with the listing command, what it said and that the same call is safe to run again, and creates nothing',
          fn: async () => {
            /**
             What one `create` did where the provider refused the listing.
             */
            const {
              run,
              recipeCalls,
            } = await runCreate({
              driver,
              answers: { list: [UNREADABLE_LISTING], },
            },);
            expect(run.status,).toBe(1,);
            // The class the driver already throws is kept, so a caller that told the three apart still can.
            expect(run.stderr,).toContain(`${driver.errorName}: could not read whether '${GUEST_NAME}' stands`,);
            // The command as a person would type it, and what it said, are what the refusal hands over.
            expect(run.stderr,).toContain(`${LISTING_COMMAND} failed and said`,);
            expect(run.stderr,).toContain(PROVIDER_500_LINE,);
            // A reader is told the listing is the only thing that failed, so the same call is safe to run again.
            expect(run.stderr,).toContain('Run the same call again',);
            // Nothing was made: the recipe's own `create` was never started.
            expect(recipeCalls,).toEqual([],);
          },
        },),

        //endregion A listing that could not be read

        //region A listing that names this guest

        it({
          name: 'refuses a name the listing already holds, and creates nothing',
          fn: async () => {
            /**
             What one `create` did where the listing named this call's guest.
             */
            const {
              run,
              recipeCalls,
            } = await runCreate({
              driver,
              answers: { list: [LISTING_HOLDING_THE_GUEST], },
            },);
            expect(run.status,).toBe(1,);
            expect(
              run.stderr,
            ).toContain(
              `${driver.errorName}: a guest named ${GUEST_NAME} is already listed; name another with --name`,
            );
            // The answer a person reads is the one this driver printed before the change.
            expect(run.stderr,).not.toContain('could not read whether',);
            expect(recipeCalls,).toEqual([],);
          },
        },),

        //endregion A listing that names this guest

        //region A listing that was read and names another guest

        it({
          name: 'asks the recipe for the guest when the listing was read and names another guest',
          fn: async () => {
            /**
             What one `create` did where the listing was read and named another guest.
             */
            const {
              run,
              recipeCalls,
            } = await runCreate({
              driver,
              answers: { list: [LISTING_HOLDING_ANOTHER_GUEST], },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toBe('',);
            // The recipe's `create` was asked for, with this guest's name among its words.
            expect(recipeCalls,).toHaveLength(1,);
            expect(recipeCalls[0],).toContain('create',);
            expect(recipeCalls[0],).toContain(`"${GUEST_NAME}"`,);
          },
        },),

        //endregion A listing that was read and names another guest
      ],
    },);
  },),
},);
