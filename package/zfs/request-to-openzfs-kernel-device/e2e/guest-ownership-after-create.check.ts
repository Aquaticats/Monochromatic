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
  /**
   Look for the requested refusal in the process error.
   */
  const { said, } = run;
  hold({
    claim: `${step} reports ${reason} and leaves ${occupied} alone, calls were ${calls}`,
    holds: said.includes(reason,)
      && (calls === `--backend ${backend} list`)
      && survives,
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

//region Only a successful create hands the caller a guest

/**
 The stand-in accepts the create, then gives no kernel release during preparation.

 @param step - whole command that now owns its guest

 @param cleanup - whether to keep the guest or let the provider accept or refuse its deletion
 */
async function checkAfterCreation({
  step,
  cleanup,
}: {
  readonly step: 'arm' | 'all';
  readonly cleanup: 'release' | 'keep' | 'refuse';
},): Promise<void> {
  /**
   This name starts absent from the store.
   */
  const owned = 'owned-by-this-run';
  /**
   A successful create makes a deletion both safe and necessary unless the request keeps the guest.
   */
  const run = await runTheGuestRecipe({
    step,
    keepGuest: cleanup === 'keep',
    scenario: {
      name: 'no kernel answer after a successful create',
      backend,
      machineName: owned,
      controls: {
        'create-records-machine': 'yes',
        'create-state': 'active',
        'destroy-refusal': cleanup === 'refuse' ? 'provider refused deletion' : '',
      },
    },
  },);
  /**
   A release is attempted just once even if the provider refuses it.
   */
  const deletions = run.calls
    .filter(function deletion(call,) {
      return call === `--backend ${backend} destroy ${owned}`;
    },);
  /**
   The store is a separate observation from the request to delete the guest.
   */
  const retained = run.machines
    .some(function stillPresent(machine,) {
      return machine.name === owned;
    },);
  /**
   The process must report both failures when cleanup fails too.
   */
  const { said, } = run;
  hold({
    claim: `${step} reports the missing kernel and respects the cleanup outcome ${cleanup}`,
    holds: said.includes('answered no kernel release',)
      && (deletions.length === (cleanup === 'keep' ? 0 : 1))
      && (retained === (cleanup !== 'release'))
      && (said.includes(`destroying '${owned}' also failed`,) === (cleanup === 'refuse')),
  },);
}

await checkAfterCreation({
  step: 'arm',
  cleanup: 'release',
},);
await checkAfterCreation({
  step: 'arm',
  cleanup: 'keep',
},);
await checkAfterCreation({
  step: 'arm',
  cleanup: 'refuse',
},);
await checkAfterCreation({
  step: 'all',
  cleanup: 'release',
},);
await checkAfterCreation({
  step: 'all',
  cleanup: 'keep',
},);
await checkAfterCreation({
  step: 'all',
  cleanup: 'refuse',
},);

//endregion Only a successful create hands the caller a guest

console.log(`whole guest runs held ${String(claimsHeld.length,)} ownership checks`,);
