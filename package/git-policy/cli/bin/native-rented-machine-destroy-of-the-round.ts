/**
 One round's destroy: every machine the round's prefix holds is ended, and the listing is read again before the call says
 nothing of the prefix is left.

 A destroy of one name ends every machine of that name and reaches no other (`package/mvm/cli/src/backend/ovh/destroy-target.ts`,
 and the owner's answer in
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "Rented machines
 that share a name (`mvm`, OVHcloud)"), and a round that typed two names accumulated two machines. So the round's destroy
 reads the machines of the round's prefix, ends one name at a time, and answers what the listing says after them: the
 prefix holds no machine, or the machines it still holds, with the count and the line that ends them.

 Unapproved and non-final: the owner declares completion.
 */
import type { GuestBackend, } from './mvm-guest-backend.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import { runGuestRecipeStep, } from './mvm-guest-recipe-step.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import {
  machinesOfThePrefixListed,
  refusalOfAListingThatCouldNotBeRead,
} from './native-rented-machine-listing.ts';
import {
  lineOfEndingAMachine,
  lineOfMachinesStillStanding,
  lineOfNothingOfThePrefixLeft,
  prefixOfTheMachinesName,
} from './native-rented-machine-machines-of-a-round.ts';

/**
 The status a destroy ends with while a machine of the round's prefix still stands after its destroys, which is nonzero
 because the machine bills by the second and the call did not do what it was asked.
 */
const MACHINES_STILL_STANDING_STATUS = 1;

/**
 End every machine of one round's prefix, and answer what the listing says once they are gone.

 The listing is asked before anything is ended, so a round that typed two names leaves neither behind, and it is asked
 again afterwards, so the call's claim that nothing is left rests on a listing that named no machine. While a name
 remains the call ends nonzero and its line names the prefix, the count left and the line that ends them.

 @param chosen - the machine the call names, whose first three characters are the round's prefix, and its host-side log
 folder

 @param backend - the backend whose listing answers and whose recipe step destroys

 @returns zero when the listing read after the destroys named no machine of the prefix, and
 {@link MACHINES_STILL_STANDING_STATUS} while one stands

 @throws RentedMachineError when the machine's name begins with no round's prefix, which is thrown before anything reaches
 a provider, and when either listing could not be read

 @example
 ```ts
 const status = await destroyTheMachinesOfTheRound({ chosen, backend });
 ```
 */
export async function destroyTheMachinesOfTheRound({
  chosen,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
},): Promise<number> {
  /**
   The round's prefix, read from the machine's own name before anything reaches a provider.
   */
  const prefix = prefixOfTheMachinesName({ name: chosen.name, },);
  /**
   The machines the prefix holds before this call ends any of them.
   */
  const before = await machinesOfThePrefixListed({
    prefix,
    backend,
  },);
  if (before.kind === 'unreadable') {
    throw new RentedMachineError(refusalOfAListingThatCouldNotBeRead({
      name: chosen.name,
      listing: before,
    },),);
  }
  /**
   The names the prefix held before this call ended any of them, which `mvm destroy <name>` ends one at a time.
   */
  const { names } = before;
  for (const name of names) {
    console.error(lineOfEndingAMachine({
      name,
      prefix,
    },),);
    // One recipe step per distinct name: `mvm destroy <name>` ends every machine of that name, and the listing gives
    // each name once.
    // oxlint-disable-next-line eslint/no-await-in-loop -- the destroys run one at a time so a failure names the machine it stopped at, and so no destroy outlives the call that would have reported it
    await runGuestRecipeStep({
      name,
      logDirectory: chosen.logDir,
      step: 'destroy',
      backend,
    },);
  }
  /**
   The machines the prefix holds once this call's destroys have ended.
   */
  const after = await machinesOfThePrefixListed({
    prefix,
    backend,
  },);
  if (after.kind === 'unreadable') {
    throw new RentedMachineError(refusalOfAListingThatCouldNotBeRead({
      name: chosen.name,
      listing: after,
    },),);
  }
  /**
   The names the listing read after the destroys still held, which is the answer the call's last line rests on.
   */
  const { names: namesAfter } = after;
  /**
   How many machines of the prefix that listing held.
   */
  const standing = namesAfter.length;
  /**
   How many machines of the prefix this call's own destroys ended.
   */
  const ended = names.length;
  if (standing > 0) {
    console.error(lineOfMachinesStillStanding({
      name: chosen.name,
      prefix,
      standing,
      ended,
      removeWords: backend.mvmArgumentWords,
    },),);
    return MACHINES_STILL_STANDING_STATUS;
  }
  console.error(lineOfNothingOfThePrefixLeft({
    prefix,
    ended,
  },),);
  return 0;
}
