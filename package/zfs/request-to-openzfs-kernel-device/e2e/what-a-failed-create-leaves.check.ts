// Holds the removal a failed create runs, against a stand-in `mvm`, without a guest.
//
// What:  runs the recipe's own create step (`create-the-machine-step.ts`) against `fixture.stand-in-mvm.ts`, once per
//        state a removal can meet — a provider refusing a delete of a building machine, that refusal on the local
//        backend, a machine the provider lets go after two more listings, a listing that cannot be read, and a name a
//        listing already holds — and reads what it asked `mvm` for, what the stand-in still holds, and what its
//        failure says.
// Why a stand-in: see `running-the-create-step.ts`, which says what no claim here rests on. What only a real provider
//        can show is listed in this round's report.
//
// Usage: node e2e/what-a-failed-create-leaves.check.ts

import { CREATE_BOUNDS, } from './create-the-machine-step.ts';
import {
  runTheCreateStep,
  SHORT_BOUNDS,
  SLEEP_PAST_THE_CREATE_BOUND,
  type Scenario,
} from './running-the-create-step.ts';
import type { ListedMachine, } from './host-commands.ts';
import {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import {
  CHECK_THE_LISTING_WORDS,
  LEFT_ON_WORDS,
  LISTING_UNREADABLE_WORDS,
  NOTHING_IS_LEFT_WORDS,
  REMOVE_IT_WITH_WORDS,
} from './what-a-failed-create-leaves.ts';

//region The home this check's subject may write to

/**
 The home every subject this check starts is given: a folder of this check's own, so the `mvm` this step reaches makes
 its machine store there, and the removal reads it there, never in the account's home (issue 6716; `AGENTS.md`, rule
 `THR`).
 */
await useTheHomeACheckWritesUnder({ name: 'what-a-failed-create-leaves', },);

//endregion The home this check's subject may write to

//region The scenarios

/**
 The refusal a scenario gives a destroy, which stands for a provider that will not take a delete of a machine it is
 still building. Made up: no real provider has answered this recipe's delete of a building machine, and the words say
 so where they are read.
 */
const DESTROY_REFUSED = 'made up: this refusal stands for a provider that will not delete a machine it is building';

/**
 The longest `mvm` itself waits for a delete it accepted to leave a project's listing
 (`DELETE_TIMEOUT_MS` in `package/mvm/cli/src/backend/ovh/instances.ts`).
 */
const OWN_DELETE_WAIT_MS = 300_000;

/**
 How many reads of the listing show that the removal waits for a name to go rather than believing its first read: the
 one before the create, and two more after the destroy.
 */
const READS_THAT_PROVE_A_WAIT = 3;

/**
 The run whose destroy is refused while the machine is still building, which no host can show against a provider.
 */
const REFUSED_WHILE_BUILDING: Scenario = {
  name: 'a machine still building that a destroy cannot take',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-sleep-ms': SLEEP_PAST_THE_CREATE_BOUND,
    'create-state': 'building',
    'destroy-refusal': DESTROY_REFUSED,
  },
};

/**
 The same removal on the other backend, whose word every message and command must carry instead.
 */
const REFUSED_ON_LIBVIRT: Scenario = {
  name: 'a machine on the local backend that a destroy cannot take',
  backend: 'libvirt',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-sleep-ms': SLEEP_PAST_THE_CREATE_BOUND,
    'create-state': 'running',
    'destroy-refusal': DESTROY_REFUSED,
  },
};

/**
 The run whose machine the provider keeps listing for two reads and then lets go, with the destroy refused.
 */
const DISAPPEARS_LATER: Scenario = {
  name: 'a machine a refused destroy lets go after two more listings',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-sleep-ms': SLEEP_PAST_THE_CREATE_BOUND,
    'create-state': 'building',
    'disappear-after-listings': '3',
    'destroy-refusal': DESTROY_REFUSED,
  },
};

/**
 The run whose listing cannot be read once the removal began, which leaves whether the machine is there unknown.
 */
const LISTING_UNREADABLE: Scenario = {
  name: 'a listing that cannot be read during the removal',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-sleep-ms': SLEEP_PAST_THE_CREATE_BOUND,
    'create-state': 'building',
    'destroy-refusal': DESTROY_REFUSED,
    'list-exit-after-destroy': '1',
  },
};

/**
 The run whose name is already listed, which must refuse before it asks for anything.
 */
const NAME_HELD: Scenario = {
  name: 'a name a listing already holds',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {},
  listedBefore: ['guest-a',],
};

/**
 The run whose name is no name: `--all` is the word that would make `mvm destroy` delete every machine it owns.
 */
const NAME_THAT_IS_NO_NAME: Scenario = {
  name: 'a name that reads as an option',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {},
  machineName: '--all',
};

//endregion The scenarios

//region A machine a destroy cannot take

/**
 What the run whose destroy a provider refused while building said and left behind.
 */
const refusedRun = await runTheCreateStep({ scenario: REFUSED_WHILE_BUILDING, },);
/**
 What that run said and what the stand-in still held.
 */
const {
  said: refusedSaid,
  machines: refusedMachines,
} = refusedRun;

hold({
  claim: 'a machine a destroy could not take is named, with the backend it is left on',
  holds: refusedSaid.includes(`'guest-a' ${LEFT_ON_WORDS} 'ovh'`,),
},);
hold({
  claim: 'a machine a destroy could not take is named with the state the last listing gave it',
  holds: refusedSaid.includes(`as 'building'`,),
},);
hold({
  claim: 'a machine a destroy could not take is named with the one command that removes it',
  holds: (refusedSaid.includes(REMOVE_IT_WITH_WORDS,))
    && (refusedSaid.includes('mvm --backend ovh destroy guest-a',)),
},);
hold({
  claim: 'the machine a destroy could not take is still in the stand-in\'s listing',
  holds: refusedMachines.some(function stillBuilding(machine: ListedMachine,): boolean {
    return (machine.name === 'guest-a') && (machine.state === 'building');
  },),
},);

/**
 What the same refusal left on the local backend.
 */
const libvirtRun = await runTheCreateStep({ scenario: REFUSED_ON_LIBVIRT, },);
/**
 What that run said and what it asked `mvm` for.
 */
const {
  said: libvirtSaid,
  calls: libvirtCalls,
} = libvirtRun;

hold({
  claim: 'a removal on the local backend asks libvirt, never the cloud word',
  holds: libvirtCalls.every(function namesTheRunsBackend(call: string,): boolean {
    return call.startsWith('--backend libvirt ',);
  },),
},);
hold({
  claim: 'a removal on the local backend names the backend it left the machine on',
  holds: (libvirtSaid.includes(`'guest-a' ${LEFT_ON_WORDS} 'libvirt'`,))
    && (libvirtSaid.includes('mvm --backend libvirt destroy guest-a',)),
},);

//endregion A machine a destroy cannot take

//region A machine that leaves the listing later, and a listing that cannot be read

/**
 What the run whose machine left the listing two reads later said and asked for.
 */
const laterRun = await runTheCreateStep({ scenario: DISAPPEARS_LATER, },);
/**
 What that run said and what it asked `mvm` for.
 */
const {
  said: laterSaid,
  calls: laterCalls,
} = laterRun;

hold({
  claim: 'a machine that leaves the listing later is reported as leaving nothing',
  holds: laterSaid.includes(NOTHING_IS_LEFT_WORDS,),
},);
/**
 Every read of the listing that run asked for, in the order it asked for them.
 */
const laterListings = laterCalls.filter(function isAListing(call: string,): boolean {
  return call === '--backend ovh list';
},);

hold({
  claim: 'the removal keeps reading the listing while the budget lasts, rather than believing the first read',
  holds: laterListings.length >= READS_THAT_PROVE_A_WAIT,
},);

/**
 What the run whose listing could not be read during the removal said.
 */
const unreadableRun = await runTheCreateStep({ scenario: LISTING_UNREADABLE, },);
/**
 What that run said.
 */
const {
  said: unreadableSaid,
} = unreadableRun;

hold({
  claim: 'a listing that cannot be read leaves the machine unknown rather than reported as gone',
  holds: (unreadableSaid.includes(LISTING_UNREADABLE_WORDS,))
    && (unreadableSaid.includes(CHECK_THE_LISTING_WORDS,))
    && (unreadableSaid.includes('mvm --backend ovh list',)),
},);
hold({
  claim: 'a listing that cannot be read still reports the create failure and the name it was about',
  holds: (unreadableSaid.includes(`creating 'guest-a' on backend 'ovh' failed`,))
    && (unreadableSaid.includes(`'guest-a'`,)),
},);

//endregion A machine that leaves the listing later, and a listing that cannot be read

//region A name a run may not ask for

/**
 What the run whose name a listing already held said and asked for.
 */
const nameHeldRun = await runTheCreateStep({ scenario: NAME_HELD, },);
/**
 What that run said, what it asked `mvm` for and what the stand-in still held.
 */
const {
  said: nameHeldSaid,
  calls: nameHeldCalls,
  machines: nameHeldMachines,
} = nameHeldRun;

hold({
  claim: 'a name a listing holds is refused in the words that name the guest',
  holds: nameHeldSaid.includes(`guest 'guest-a' already exists`,),
},);
hold({
  claim: 'a name a listing holds is refused before anything is created or destroyed',
  holds: (nameHeldCalls.length === 1) && (nameHeldCalls[0] === '--backend ovh list'),
},);
hold({
  claim: 'a name a listing holds leaves the machine that holds it',
  holds: nameHeldMachines.length === 1,
},);

/**
 What the run whose name reads as an option said and asked for.
 */
const noNameRun = await runTheCreateStep({ scenario: NAME_THAT_IS_NO_NAME, },);
/**
 What that run said and what it asked `mvm` for.
 */
const {
  said: noNameSaid,
  calls: noNameCalls,
} = noNameRun;

hold({
  claim: 'a name that would be read as an option is refused before any command is started',
  holds: noNameSaid.includes(`'--all' is no machine name`,) && (noNameCalls.length === 0),
},);
hold({
  claim: 'no scenario of this check ever asks mvm to destroy every machine',
  holds: !noNameCalls.some(function isEveryMachine(call: string,): boolean {
    return call.includes('--all',);
  },),
},);

//endregion A name a run may not ask for

//region The shipped removal bound

hold({
  claim: 'the shipped removal waits at least as long as mvm waits for a delete it accepted, so it never reports a running removal',
  holds: CREATE_BOUNDS.removalMs >= OWN_DELETE_WAIT_MS,
},);

//endregion The shipped removal bound

console.log(`the removal a failed create runs holds every claim: ${String(claimsHeld.length,)} held`,);
