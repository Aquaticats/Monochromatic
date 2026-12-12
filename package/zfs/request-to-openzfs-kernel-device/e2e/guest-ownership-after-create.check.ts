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

for (const step of ['all', 'arm',] as const) {
  for (const unreadable of [false, true,] as const) {
    /**
     Read the same occupied store once with a working listing and once with an error.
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
    hold({
      claim: `${step} reports ${reason} and leaves ${occupied} alone, calls were ${run.calls.join(', ',)}`,
      holds: run.said.includes(reason,)
        && run.calls.join('\n',) === `--backend ${backend} list`
        && run.machines.some(function held(machine,) {
          return machine.name === occupied;
        },),
    },);
  }
}

//endregion A refusal before a machine request must leave the existing guest alone

console.log(`whole guest runs held ${String(claimsHeld.length,)} ownership checks`,);
