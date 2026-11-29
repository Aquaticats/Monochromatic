// Holds the create step and what a failed create leaves, against a stand-in `mvm`, without a guest.
//
// What:  runs the recipe's own create step (`create-the-machine-step.ts`) against `fixture.stand-in-mvm.ts`, once per
//        state a create can end in — a bound that kills it, a failure after its provider was asked for a machine, a
//        failure before any machine existed, a destroy the provider refuses, a name a listing already holds, and a
//        create that works — and reads what it asked `mvm` for, what the stand-in still holds, and what its failure
//        says.
// Why a stand-in: see `fixture.create-the-machine-step.ts`, which says what no claim here rests on. What only a real
//        provider can show is listed in this round's report.
// Why behaviour and not the text alone: the fault this change was written against is a sequence of calls, not a
//        sentence. A step that said it had destroyed the machine without asking `mvm` to would pass a text check and
//        leave the machine billing; the calls the stand-in logs are what this holds.
//
// Usage: node e2e/create-the-machine-step.check.ts

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CREATE_BOUNDS,
  LEFT_ON_WORDS,
  NO_MACHINE_WAS_ASKED_FOR_WORDS,
  REMOVED_WORDS,
  REMOVE_IT_WITH_WORDS,
} from './create-the-machine-step.ts';
import {
  HOST_COMMAND_TIMEOUT_MS,
  type ListedMachine,
} from './host-commands.ts';
import {
  runTheCreateStep,
  SHORT_BOUNDS,
  type Scenario,
} from './running-the-create-step.ts';

//region Holding claims

/**
 The claims this check has held so far, printed once at the end.
 */
const claimsHeld: string[] = [];

/**
 Hold one claim, which throws and ends the check when it no longer holds.

 @param claim - what the check asserts

 @param holds - whether it held

 @throws Error naming the claim that no longer holds

 @example
 ```ts
 hold({ claim: 'the destroyed machine is gone from the listing', holds: said.includes(REMOVED_WORDS) });
 ```
 */
function hold({
  claim,
  holds,
}: {
  readonly claim: string;
  readonly holds: boolean;
},): void {
  if (!holds) {
    throw new Error(`the create step no longer holds: ${claim}`,);
  }
  claimsHeld.push(claim,);
  console.log(`held: ${claim}`,);
}

//endregion Holding claims

//region The scenarios

/**
 The refusal a scenario gives a destroy, which stands for a provider that will not take a delete of a machine it is
 still building. Made up: no real provider has answered this recipe's delete of a building machine, and the words say
 so where they are read.
 */
const DESTROY_REFUSED = 'made up: this refusal stands for a provider that will not delete a machine it is building';

/**
 How much room the shipped bound leaves over the slowest create recorded, so a create that is merely slow is not killed
 the way issue 6701's was.
 */
const HEADROOM_OVER_THE_SLOWEST_CREATE = 3;

/**
 The slowest create this repository recorded, on `ovh`
 (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/gb-i2-inside-lock-steps.txt`, `b3-8-flex`).
 The shipped bound is held against it rather than against a figure of its own.
 */
const SLOWEST_RECORDED_CREATE_MS = 88_129;

/**
 The longest `mvm` itself waits for a delete it accepted to leave a project's listing
 (`DELETE_TIMEOUT_MS` in `package/mvm/cli/src/backend/ovh/instances.ts`).
 */
const OWN_DELETE_WAIT_MS = 300_000;

/**
 The run whose create outlasts the bound it was given, which is the state the defect was found in.
 */
const KILLED: Scenario = {
  name: 'a create its bound kills',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-sleep-ms': '5000',
    'create-state': 'active',
  },
};

/**
 The run whose create records the machine and then fails, which is a provider that took the request and did not answer.
 */
const FAILED_AFTER_IT_STARTED: Scenario = {
  name: 'a create that fails after its provider was asked for a machine',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-exit': '3',
  },
};

/**
 The run whose create worked and whose folder step after it failed, which is a machine that exists and a step that
 ended.
 */
const FOLDER_STEP_FAILED: Scenario = {
  name: 'a create that worked and whose folder step then failed',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'exec-exit': '2',
  },
};

/**
 The run whose create fails before the provider held a machine, which is a region with nothing in stock.
 */
const ASKED_FOR_NOTHING: Scenario = {
  name: 'a create that fails before any machine existed',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-exit': '1',
  },
};

/**
 The run whose destroy is refused while the machine is still building, which no host can show against a provider.
 */
const DESTROY_REFUSED_WHILE_BUILDING: Scenario = {
  name: 'a machine still building that a destroy cannot take',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-sleep-ms': '5000',
    'create-state': 'building',
    'destroy-refusal': DESTROY_REFUSED,
  },
};

/**
 The same removal on the other backend, whose word every message and command must carry instead.
 */
const DESTROY_REFUSED_ON_LIBVIRT: Scenario = {
  name: 'a machine on the local backend that a destroy cannot take',
  backend: 'libvirt',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-sleep-ms': '5000',
    'create-state': 'running',
    'destroy-refusal': DESTROY_REFUSED,
  },
};

/**
 The run whose create works, which must leave the machine alone: destroying it is the ending step's job.
 */
const WORKED: Scenario = {
  name: 'a create that works',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: { 'create-records-machine': 'yes', },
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

//endregion The scenarios

//region A create the bound kills

/**
 What the run whose create outlasts its bound said and asked for.
 */
const killedRun = await runTheCreateStep({ scenario: KILLED, },);
/**
 What that run said, what it asked `mvm` for and what the stand-in still held.
 */
const {
  said: killedSaid,
  calls: killedCalls,
  machines: killedMachines,
} = killedRun;

hold({
  claim: 'a create its bound kills is reported in the words the kill gave',
  holds: killedSaid.includes('spawnSync mvm ETIMEDOUT',),
},);
hold({
  claim: 'a create its bound kills asks mvm to destroy the name the run asked for, on the backend the run resolved',
  holds: killedCalls.includes(`--backend ovh destroy guest-a`,),
},);
hold({
  claim: 'a create its bound kills is reported with what became of its machine',
  holds: killedSaid.includes(REMOVED_WORDS,),
},);
hold({
  claim: 'a create its bound kills leaves no machine the stand-in still holds',
  holds: !killedMachines.some(function isThatName(machine: ListedMachine,): boolean {
    return machine.name === 'guest-a';
  },),
},);
hold({
  claim: 'the removal reads the listing after the destroy, so it reports a state rather than an assumption',
  holds: killedCalls.at(-1,) === '--backend ovh list',
},);
hold({
  claim: 'the step lists before it creates, and the calls come in that order',
  holds: (killedCalls[0] === '--backend ovh list')
    && (killedCalls[1] === '--backend ovh create --image Ubuntu 24.04 guest-a'),
},);

//endregion A create the bound kills

//region A create the provider had taken

/**
 What the run whose create failed after the provider took it said and asked for.
 */
const failedRun = await runTheCreateStep({ scenario: FAILED_AFTER_IT_STARTED, },);
/**
 What that run said, what it asked `mvm` for and what the stand-in still held.
 */
const {
  said: failedSaid,
  calls: failedCalls,
  machines: failedMachines,
} = failedRun;

hold({
  claim: 'a create that fails after it started is reported in its own status',
  holds: failedSaid.includes('exited 3',),
},);
hold({
  claim: 'a create that fails after it started destroys the machine it asked for',
  holds: (failedCalls.includes(`--backend ovh destroy guest-a`,))
    && (failedMachines.length === 0),
},);
hold({
  claim: 'a create that fails after it started is reported with what became of its machine',
  holds: failedSaid.includes(REMOVED_WORDS,),
},);

/**
 What the run whose folder step failed after its create said and asked for.
 */
const folderStepRun = await runTheCreateStep({ scenario: FOLDER_STEP_FAILED, },);
/**
 What that run said, what it asked `mvm` for and what the stand-in still held.
 */
const {
  said: folderStepSaid,
  calls: folderStepCalls,
  machines: folderStepMachines,
} = folderStepRun;

hold({
  claim: 'a create whose folder step failed after it started destroys the machine the create made',
  holds: (folderStepCalls.includes(`--backend ovh destroy guest-a`,))
    && (folderStepMachines.length === 0),
},);
hold({
  claim: 'a create whose folder step failed is reported with the command that failed',
  holds: folderStepSaid.includes('exited 2',),
},);

//endregion A create the provider had taken

//region A create that asked for nothing

/**
 What the run whose create never reached a provider said and asked for.
 */
const nothingRun = await runTheCreateStep({ scenario: ASKED_FOR_NOTHING, },);
/**
 What that run said and what it asked `mvm` for.
 */
const {
  said: nothingSaid,
  calls: nothingCalls,
} = nothingRun;

hold({
  claim: 'a create that asked for nothing is reported as leaving nothing, not as a destroyed machine',
  holds: (nothingSaid.includes(NO_MACHINE_WAS_ASKED_FOR_WORDS,))
    && (!nothingSaid.includes(REMOVED_WORDS,)),
},);
hold({
  claim: 'a create that asked for nothing still asks mvm to destroy the name, so nothing is assumed',
  holds: nothingCalls.includes(`--backend ovh destroy guest-a`,),
},);

//endregion A create that asked for nothing

//region A machine a destroy cannot take

/**
 What the run whose destroy a provider refused while building said and left behind.
 */
const refusedRun = await runTheCreateStep({ scenario: DESTROY_REFUSED_WHILE_BUILDING, },);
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
const libvirtRun = await runTheCreateStep({ scenario: DESTROY_REFUSED_ON_LIBVIRT, },);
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

//region A create that works, and a name a listing holds

/**
 What the run whose create worked said and left behind.
 */
const workedRun = await runTheCreateStep({ scenario: WORKED, },);
/**
 What that run said, what it asked `mvm` for and what the stand-in still held.
 */
const {
  said: workedSaid,
  calls: workedCalls,
  machines: workedMachines,
} = workedRun;

hold({
  claim: 'a create that works says nothing and destroys nothing',
  holds: (workedSaid === '')
    && (!workedCalls.some(function isADestroy(call: string,): boolean {
      return call.includes(' destroy ',);
    },)),
},);
hold({
  claim: 'a create that works leaves the machine the run asked for',
  holds: workedMachines.some(function isActive(machine: ListedMachine,): boolean {
    return (machine.name === 'guest-a') && (machine.state === 'active');
  },),
},);
hold({
  claim: 'a create that works asks for the image word it was given',
  holds: workedCalls.includes('--backend ovh create --image Ubuntu 24.04 guest-a',),
},);

/**
 What the run whose name a listing already held said and left behind.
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

//endregion A create that works, and a name a listing holds

//region The shipped bounds and the recipe's own call

hold({
  claim: `the shipped create bound is at least ${String(HEADROOM_OVER_THE_SLOWEST_CREATE,)} times the slowest create recorded, ${String(SLOWEST_RECORDED_CREATE_MS,)} ms`,
  holds: CREATE_BOUNDS.createMs >= (HEADROOM_OVER_THE_SLOWEST_CREATE * SLOWEST_RECORDED_CREATE_MS),
},);
hold({
  claim: `the shipped create bound is its own value, not the one every other host command gets (${String(HOST_COMMAND_TIMEOUT_MS,)} ms)`,
  holds: CREATE_BOUNDS.createMs > HOST_COMMAND_TIMEOUT_MS,
},);
hold({
  claim: 'the removal waits at least as long as mvm waits for a delete it accepted, so it never reports a running removal',
  holds: CREATE_BOUNDS.removalMs >= OWN_DELETE_WAIT_MS,
},);

/**
 The recipe's own text, read once, so its call site is what the claims below are about.
 */
const recipeText = await readFile(
  join(
    import.meta.dirname,
    'run-fixture.ts',
  ),
  'utf8',
);

hold({
  claim: 'the recipe\'s create step is the one this check drove',
  holds: (recipeText.includes('createTheMachine({',))
    && (recipeText.includes('const imageWord = options.guestImage ?? options.image ?? options.backend.defaultGuestImage;',)),
},);
hold({
  claim: 'no sentence of the recipe names a backend of its own, so a run on the cloud backend is told the cloud words',
  holds: !recipeText.includes('--backend libvirt'),
},);

//endregion The shipped bounds and the recipe's own call

console.log(`the create step holds every claim: ${String(claimsHeld.length,)} held`,);
