/**
 Check both whole runs at the recipe command line.
 A create refused before it asked for a machine cannot give the caller a machine to destroy.
 */
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import { runTheGuestRecipe, } from './running-the-create-step.ts';
import {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';

await useTheHomeACheckWritesUnder({ name: 'guest-ownership-after-create', },);

//region A refusal before a machine request must leave the existing guest alone

/**
 A name held by someone else in both listings.
 */
const occupied = 'occupied-by-another-run';

/**
 The backend simulated by the only command on the private path.
 */
const backend = 'ovh';

/**
 Check one command against a fresh copy of the private store.

 @param step - whole command to exercise

 @param unreadable - whether the listing fails before any ownership claim
 */
async function checkRefusal({
  step,
  unreadable,
}: {
  readonly step: 'arm' | 'all';
  readonly unreadable: boolean;
},): Promise<void> {
  /**
   This listing has the same contents whether the provider can answer or refuses.
   */
  const run = await runTheGuestRecipe({
    step,
    scenario: {
      name: 'a guest name held before create',
      backend,
      machineName: occupied,
      listedBefore: [occupied,],
      controls: unreadable ? { 'list-exit': '1', } : {},
    },
  },);
  /**
   A command failure for another reason does not exercise the refusal.
   */
  const reason = unreadable ? 'list exited' : 'already exists';
  /**
   The stand-in must still hold the original guest.
   */
  const survives = run.machines
    .some(function held(machine,) {
      return machine.name === occupied;
    },);
  /**
   Only one provider call is safe, the initial listing.
   */
  const calls = run.calls
    .join(', ',);
  hold({
    claim: `${step} reports ${reason} and leaves ${occupied} alone, calls were ${calls}`,
    holds: run.said
      .includes(reason,) && (calls === `--backend ${backend} list`) && survives,
  },);
}

// One process owns one stand-in store. Each check finishes reading it before the next check replaces it.
await checkRefusal({
  step: 'all',
  unreadable: false,
},);
await checkRefusal({
  step: 'all',
  unreadable: true,
},);
await checkRefusal({
  step: 'arm',
  unreadable: false,
},);
await checkRefusal({
  step: 'arm',
  unreadable: true,
},);

//endregion A refusal before a machine request must leave the existing guest alone

console.log(`whole guest runs held ${String(claimsHeld.length,)} ownership checks`,);
