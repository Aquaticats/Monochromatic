/**
 One round's create: the machine is made only when no machine of the round's prefix stands, the call's own machine listed
 is reused, and a second machine of one round is refused with the line that ends the one standing.

 One round keeps one machine at a time
 (`doc/how-to-write-this-packages-code-and-tests.md`, "One round's check, clippy and tests run on a rented machine"),
 and the prefix of the round's machines is the first three characters of the name the call was given
 (`bin/native-rented-machine-machines-of-a-round.ts`). A call that would make a machine therefore asks the wider
 question than its own name: which machines of the round's prefix stand? The two shapes a round met on 2026-12-08 were
 a create that made a second machine beside a standing one and a destroy that left one of two names behind, and both are
 answered by that question.

 Unapproved and non-final: the owner declares completion.
 */
import type { GuestBackend, } from './mvm-guest-backend.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import { runGuestRecipeStep, } from './mvm-guest-recipe-step.ts';
import { gateMachineSizeWords, } from './native-rented-gate-machine-size.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import {
  machinesOfThePrefixListed,
  refusalOfAListingThatCouldNotBeRead,
} from './native-rented-machine-listing.ts';
import {
  machinesOfThePrefixOtherThan,
  prefixOfTheMachinesName,
  refusalOfAMachineOfThePrefixStanding,
} from './native-rented-machine-machines-of-a-round.ts';

/**
 Make the machine when the listing holds no machine of the round's prefix, and leave every other call's machine alone.

 A listing that could not be read is an answer of its own and never a listing that names no machine: the provider
 answered, `mvm` failed, and this call has nothing to say about which machines stand. So it refuses, says what the
 listing said, and creates nothing, which is what the record of issue 6829 asks for: a call whose listing met a 500
 tried to make the machine it already had, and ended on the recipe's `already exists` guard with no provider named
 anywhere in its output.

 The machine of this call's own name listed is the machine the call uses, as it was before. Another machine of the
 prefix standing is refused with the line that ends it, and no machine is made, because two machines of one round bill
 side by side. A round may still destroy and make another later: that create finds none of the prefix standing.

 @param chosen - the machine the call names, whose first three characters are the round's prefix, and its host-side log
   folder

 @param backend - the backend whose listing answers and whose recipe step creates, which every caller hands the backend
   it resolved

 @param createWords - the words the recipe's `create` step takes beside the machine's name and log folder, which is where
   a caller chooses what the machine is made from; a call that names none asks for the size this package's build needs,
   because the smallest machine a provider makes cannot hold it

 @returns whether this call made the machine

 @throws RentedMachineError when the name begins with no round's prefix, when the listing could not be read, or when a
   machine of the same prefix stands under another name; none of the three creates anything

 @throws RentedMachineError when the recipe's create step refused, which removes what it asked a provider for

 @example
 ```ts
 const made = await makeTheMachineWhenNoneIsListed({ chosen, backend });
 ```
 */
export async function makeTheMachineWhenNoneIsListed({
  chosen,
  backend,
  createWords = gateMachineSizeWords({ backend, },),
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
  readonly createWords?: readonly string[];
},): Promise<boolean> {
  /**
   The round's prefix, read from this call's machine's own name before anything reaches a provider.
   */
  const prefix = prefixOfTheMachinesName({ name: chosen.name, },);
  /**
   Every machine of that prefix the backend lists.
   */
  const listing = await machinesOfThePrefixListed({
    prefix,
    backend,
  },);
  if (listing.kind === 'unreadable') {
    throw new RentedMachineError(refusalOfAListingThatCouldNotBeRead({
      name: chosen.name,
      listing,
    },),);
  }
  /**
   The names the machines of the prefix were listed under.
   */
  const { names } = listing;
  /**
   Every machine of the prefix the listing holds under a name other than this call's, which is the machine a second one
   of the round would bill beside.
   */
  const otherMachines = machinesOfThePrefixOtherThan({
    names,
    name: chosen.name,
  },);
  // Another machine of the prefix is refused even where this call's own machine is listed too: reusing it would leave
  // two machines of one round billing at once, which is what this wider question is here to prevent.
  if (otherMachines.length > 0) {
    throw new RentedMachineError(refusalOfAMachineOfThePrefixStanding({
      names: otherMachines,
      prefix,
      removeWords: backend.mvmArgumentWords,
      backendKind: backend.kind,
    },),);
  }
  if (names.includes(chosen.name,)) {
    console.error(`git-policy rented machine: '${chosen.name}' is listed already on the ${backend.kind} backend, so this call uses it`,);
    return false;
  }
  console.error(`git-policy rented machine: making '${chosen.name}' on the ${backend.kind} backend`,);
  await runGuestRecipeStep({
    name: chosen.name,
    logDirectory: chosen.logDir,
    step: 'create',
    extraArgumentWords: createWords,
    backend,
  },);
  return true;
}
