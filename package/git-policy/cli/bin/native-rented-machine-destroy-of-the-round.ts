/**
 One round's destroy: every machine the round's prefix holds is ended, and the listing is read again before the call says
 nothing of the prefix is left.

 A destroy of one name ends every machine of that name and reaches no other (`package/mvm/cli/src/backend/ovh/destroy-target.ts`,
 and the owner's answer in
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "Rented machines
 that share a name (`mvm`, OVHcloud)"), and a round that typed two names accumulated two machines. So the round's destroy
 reads the machines of the round's prefix, ends one name at a time, and answers what the listing says after them: the
 prefix holds no machine, or the machines it still holds, each with the command that ends it.

 A name whose own destroy step fails does not stop the call: the names after it stand as much as it does, and a stop would
 leave them billing with nothing said about them. The call says which machine failed and what its step said, goes on, and
 ends nonzero, so a person reads both the failures and what the listing still holds. The call's last line is the one a
 round acts on, and every way out of the call prints one: nothing of the prefix stands, only after a listing that named
 none; the machines that still stand, each with the command that ends it; that the listing could not be read, so nothing
 is known and the same call is run again; or, where a step failed on a machine the listing read after it no longer names,
 that the machine is gone and its failure is no reason to run the call again.

 Unapproved and non-final: the owner declares completion.
 */
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { GuestBackend, } from './mvm-guest-backend.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import { runGuestRecipeStep, } from './mvm-guest-recipe-step.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import {
  machinesOfThePrefixListed,
  refusalOfADestroysListingThatCouldNotBeRead,
} from './native-rented-machine-listing.ts';
import {
  lineOfAMachineThatFailedToEnd,
  lineOfEndingAMachine,
  lineOfMachinesStillStanding,
  lineOfNothingLeftAfterAStepThatFailed,
  lineOfNothingOfThePrefixLeft,
  prefixOfTheMachinesName,
} from './native-rented-machine-machines-of-a-round.ts';

/**
 The status a destroy ends with while a machine of the round's prefix still stands after its destroys, or while one of its
 own destroy steps failed, which is nonzero because the machine bills by the second and the call did not do what it was
 asked.
 */
const MACHINES_STILL_STANDING_STATUS = 1;

/**
 One machine of the round's prefix whose own destroy step failed, with what that step said.
 */
type FailedDestroy = {
  /**
   The machine whose destroy step failed.
   */
  readonly name: string;
  /**
   What the failed step's error carried, which names the recipe or the provider rather than a value to look up.
   */
  readonly reason: string;
};

/**
 End every machine of one round's prefix, and answer what the listing says once they are gone.

 The listing is asked before anything is ended, so a round that typed two names leaves neither behind, and it is asked
 again afterwards, so the call's claim that nothing is left rests on a listing that named no machine. A destroy step that
 fails is said where it failed and the call goes on to the names after it; while a name remains, or while a step failed,
 the call ends nonzero. The last line is the one a round acts on: a machine it names stands and bills, or nothing of the
 prefix stands because the listing read again named none (whether each step answered done or failed on a machine the
 listing no longer names), or the listing could not be read and the same call is run again.

 @param chosen - the machine the call names, whose first three characters are the round's prefix, and its host-side log
   folder

 @param backend - the backend whose listing answers and whose recipe step destroys

 @returns zero when the listing read after the destroys named no machine of the prefix and every destroy step answered
   done, and {@link MACHINES_STILL_STANDING_STATUS} while one stands or one step failed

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
    throw new RentedMachineError(refusalOfADestroysListingThatCouldNotBeRead({
      prefix,
      listing: before,
    },),);
  }
  /**
   The names the prefix held before this call ended any of them, which `mvm destroy <name>` ends one at a time.
   */
  const { names } = before;
  /**
   Every machine whose own destroy step failed, in the listing's own order.
   */
  const failed: FailedDestroy[] = [];
  for (const name of names) {
    console.error(lineOfEndingAMachine({
      name,
      prefix,
      backendKind: backend.kind,
    },),);
    // One recipe step per distinct name: `mvm destroy <name>` ends every machine of that name, and the listing gives
    // each name once. The steps run one at a time so a failure names the machine it happened at, and so no destroy
    // outlives the call that would have reported it.
    try {
      // oxlint-disable-next-line eslint/no-await-in-loop -- one destroy at a time, so a failed step is named by its own machine and no destroy outlives the call that reports it
      await runGuestRecipeStep({
        name,
        logDirectory: chosen.logDir,
        step: 'destroy',
        backend,
      },);
    }
    catch (error) {
      /**
       What the failed step's own error carried, which names the recipe or the provider.
       */
      const reason = caughtValueText(error,);
      failed.push({
        name,
        reason,
      },);
      console.error(lineOfAMachineThatFailedToEnd({
        name,
        reason,
        backendKind: backend.kind,
      },),);
    }
  }
  /**
   The machines the prefix holds once this call's destroys have ended.
   */
  const after = await machinesOfThePrefixListed({
    prefix,
    backend,
  },);
  if (after.kind === 'unreadable') {
    throw new RentedMachineError(refusalOfADestroysListingThatCouldNotBeRead({
      prefix,
      listing: after,
    },),);
  }
  /**
   The names the listing read after the destroys still held, which is the answer the call's last line rests on.
   */
  const { names: namesAfter } = after;
  /**
   How many machines of the prefix this call's own destroy steps ended, which is the names whose step answered done.
   */
  const ended = names.length - failed.length;
  if (namesAfter.length > 0) {
    console.error(lineOfMachinesStillStanding({
      prefix,
      standing: namesAfter,
      ended,
      removeWords: backend.mvmArgumentWords,
      backendKind: backend.kind,
    },),);
    return MACHINES_STILL_STANDING_STATUS;
  }
  if (failed.length > 0) {
    console.error(lineOfNothingLeftAfterAStepThatFailed({
      prefix,
      failed,
      ended,
      backendKind: backend.kind,
    },),);
    return MACHINES_STILL_STANDING_STATUS;
  }
  console.error(lineOfNothingOfThePrefixLeft({
    prefix,
    ended,
    backendKind: backend.kind,
  },),);
  return 0;
}
