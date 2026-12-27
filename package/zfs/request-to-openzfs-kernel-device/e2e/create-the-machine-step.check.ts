// Holds the create step itself, against a stand-in `mvm`, without a guest.
//
// What:  runs the recipe's own create step (`create-the-machine-step.ts`) against `fixture.stand-in-mvm.ts`, once per
//        way a create can end — a bound that kills it, a failure after its provider was asked for a machine, a failure
//        after the machine exists, a failure before any machine existed, and a create that works — and reads what it
//        asked `mvm` for, what the stand-in still holds, and what its failure says.
// Why a stand-in: see `running-the-create-step.ts`, which says what no claim here rests on. What only a real provider
//        can show is listed in this round's report.
// Why behaviour and not the text alone: the fault this change was written against is a sequence of calls, not a
//        sentence. A step that said it had destroyed the machine without asking `mvm` to would pass a text check and
//        leave the machine billing; the calls the stand-in logs are what this holds.
//
// Usage: node e2e/create-the-machine-step.check.ts

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  CREATE_BOUNDS,
  refuseANameThatIsNoName,
} from './create-the-machine-step.ts';
import {
  HOST_COMMAND_TIMEOUT_MS,
  type ListedMachine,
} from './host-commands.ts';
import {
  runTheCreateStep,
  runTheGuestRecipe,
  SHORT_BOUNDS,
  SLEEP_PAST_THE_CREATE_BOUND,
  type Scenario,
} from './running-the-create-step.ts';
import {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';
import {
  theRecipesOwnText,
  textHoldsCode,
} from './the-recipe-files-a-check-reads.ts';
import {
  NOTHING_IS_LEFT_WORDS,
  REMOVED_WORDS,
  CHECK_THE_LISTING_WORDS,
} from './what-a-failed-create-leaves.ts';

//region The home this check's subject may write to

/**
 The home every subject this check starts is given: a folder of this check's own, so the `mvm` this step reaches makes
 its machine store there and never in the account's home (issue 6716; `AGENTS.md`, rule `THR`).
 */
await useTheHomeACheckWritesUnder({ name: 'create-the-machine-step', },);

//endregion The home this check's subject may write to

//region The scenarios

/**
 The slowest create this repository recorded, on `ovh`
 (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/gb-i2-inside-lock-steps.txt`, `b3-8-flex`).
 The shipped bound is held against it rather than against a figure of its own.
 */
const SLOWEST_RECORDED_CREATE_MS = 88_129;

/**
 How much room the shipped bound leaves over the slowest create recorded.
 */
const HEADROOM_OVER_THE_SLOWEST_CREATE = 3;

/**
 The run whose create outlasts the bound it was given, which is the state the defect was found in.
 */
const KILLED: Scenario = {
  name: 'a create its bound kills',
  backend: 'ovh',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-records-machine': 'yes',
    'create-sleep-ms': SLEEP_PAST_THE_CREATE_BOUND,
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
  controls: { 'create-exit': '1', },
};

/**
 The account processor quota refusal a real shared-tier Beam create answered on 2026-12-17,
 copied from `package/mvm/cli/src/backend/beam/beam-parts.unit.test.ts` where it is recorded.
 */
const REAL_ACCOUNT_QUOTA_REFUSAL = 'Error: concurrency_limit_reached: cpu quota exceeded';

/**
 The run whose provider refuses the create in its own words, which the refusal must repeat.
 */
const REFUSED_WITH_REASON: Scenario = {
  name: 'a create the provider refuses with a reason',
  backend: 'beam',
  bounds: SHORT_BOUNDS,
  controls: {
    'create-exit': '1',
    'create-message': REAL_ACCOUNT_QUOTA_REFUSAL,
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
 The run whose create works with the two size floors a backend without named sizes takes, which must reach `mvm create`
 after the image word and before the machine's name.
 */
const SIZED: Scenario = {
  name: 'a create at the size its caller asked for',
  backend: 'beam',
  bounds: SHORT_BOUNDS,
  controls: { 'create-records-machine': 'yes', },
  sizeWords: [
    '--vcpus',
    '8',
    '--memory',
    '16',
  ],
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
    && (killedCalls[1] === `--backend ovh create --needs-vm kernel-modules --end-with-process ${String(process.pid,)} --image Ubuntu 24.04 guest-a`),
},);

//endregion A create the bound kills

//region A create that fails after it started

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

//endregion A create that fails after it started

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
  holds: (nothingSaid.includes(NOTHING_IS_LEFT_WORDS,))
    && (!nothingSaid.includes(REMOVED_WORDS,)),
},);
hold({
  claim: 'a create that asked for nothing still asks mvm to destroy the name, so nothing is assumed',
  holds: nothingCalls.includes(`--backend ovh destroy guest-a`,),
},);
hold({
  claim: 'a create that asked for nothing still says how to check the listing, because a request can appear later',
  holds: (nothingSaid.includes(CHECK_THE_LISTING_WORDS,))
    && (nothingSaid.includes('mvm --backend ovh list',)),
},);

//endregion A create that asked for nothing

//region A create that works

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
  holds: workedCalls.includes(`--backend ovh create --needs-vm kernel-modules --end-with-process ${String(process.pid,)} --image Ubuntu 24.04 guest-a`,),
},);

/**
 What the sized run asked `mvm` for.
 */
const sizedRun = await runTheCreateStep({ scenario: SIZED, },);
hold({
  claim: 'a create forwards the size words its caller gave after the image word and before the name',
  holds: sizedRun.calls
    .includes(`--backend beam create --needs-vm kernel-modules --end-with-process ${String(process.pid,)} --image Ubuntu 24.04 --vcpus 8 --memory 16 guest-a`,),
},);

/**
 What a run of the recipe's own `create` asked `mvm` for, when its caller says when the provider deletes the machine.
 The words travel through `run-fixture.ts`, which has to know each option it hands on.
 */
const endedRun = await runTheGuestRecipe({
  scenario: {
    name: 'a create of a machine the provider deletes by itself',
    backend: 'gcloud',
    controls: { 'create-records-machine': 'yes', },
  },
  step: 'create',
  extraArguments: [
    '--vcpus',
    '8',
    '--memory',
    '32',
    '--delete-after',
    '27840s',
  ],
},);
hold({
  claim: `the recipe's create hands --delete-after to mvm create, before the machine's name`,
  holds: endedRun.calls
    .some(function isTheCreate(call: string,): boolean {
      return call.startsWith('--backend gcloud create ',)
        && call.endsWith(' --vcpus 8 --memory 32 --delete-after 27840s guest-a',);
    },),
},);

/**
 What a run of the recipe's own `create` asked `mvm` for, when its caller names needs of a virtual machine: the one the
 wrapper's gate and guest checks pass to every create (`GUEST_VM_NEED_WORDS` in
 `package/git-policy/cli.container-tests/src/guest_options_backend.rs`), which this recipe asks for by itself as well,
 and one more.
 */
const needingRun = await runTheGuestRecipe({
  scenario: {
    name: 'a create whose caller names what it needs of a virtual machine',
    backend: 'gcloud',
    controls: { 'create-records-machine': 'yes', },
  },
  step: 'create',
  extraArguments: [
    '--needs-vm',
    'kernel-modules',
    '--needs-vm',
    'another-need',
    '--vcpus',
    '8',
  ],
},);
hold({
  claim: `the recipe's create takes the need the gate names, asks mvm for it once, and hands on another one`,
  holds: needingRun.calls
    .some(function isTheCreate(call: string,): boolean {
      return call.startsWith('--backend gcloud create ',)
        && (call.split('--needs-vm kernel-modules',)
          .length
          === 2)
        && call.endsWith(' --vcpus 8 --needs-vm another-need guest-a',);
    },),
},);

/**
 What a run of the recipe's own `create` did with an option it does not know.
 */
const unknownOptionRun = await runTheGuestRecipe({
  scenario: {
    name: 'a create with an option the recipe does not know',
    backend: 'gcloud',
    controls: { 'create-records-machine': 'yes', },
  },
  step: 'create',
  extraArguments: [
    '--an-option-nobody-knows',
    '1',
  ],
},);
hold({
  claim: 'the recipe names an option it does not know and asks mvm for nothing',
  holds: unknownOptionRun.said
    .includes('--an-option-nobody-knows',)
    && (unknownOptionRun.calls
      .length
      === 0),
},);

//endregion A create that works

//region A create the provider refuses with a reason

/**
 What the run whose provider refused the create said.
 */
const refusedRun = await runTheCreateStep({ scenario: REFUSED_WITH_REASON, },);
hold({
  claim: 'a create mvm refuses repeats the last lines mvm wrote',
  holds: refusedRun.said
    .includes(REAL_ACCOUNT_QUOTA_REFUSAL,),
},);

//endregion A create the provider refuses with a reason

//region The shipped create bound and the recipe's own call

/**
 The bound a create runs under in every run of this recipe.
 */
const shippedCreateMs = CREATE_BOUNDS.createMs;

hold({
  claim: `a name that reads as an option, such as '--all', is refused before any command is started`,
  holds: (function refusalHolds(): boolean {
    try {
      refuseANameThatIsNoName({ name: '--all', },);
      return false;
    }
    catch (caught) {
      /**
       What the refusal said, which must name the word it refused.
       */
      const refusal = String(caught,);
      return refusal.includes(`'--all' is no machine name`,);
    }
  })(),
},);
hold({
  claim: `the shipped create bound is at least ${String(HEADROOM_OVER_THE_SLOWEST_CREATE,)} times the slowest create recorded, ${String(SLOWEST_RECORDED_CREATE_MS,)} ms`,
  holds: shippedCreateMs >= (HEADROOM_OVER_THE_SLOWEST_CREATE * SLOWEST_RECORDED_CREATE_MS),
},);
hold({
  claim: `the shipped create bound is its own value, not the one every other host command gets (${String(HOST_COMMAND_TIMEOUT_MS,)} ms)`,
  holds: shippedCreateMs > HOST_COMMAND_TIMEOUT_MS,
},);

/**
 The recipe's own text, read once, so its call site is what the claims below are about.
 */
const recipeText = await theRecipesOwnText({
  keeps: function isRecipeStep(name: string,): boolean {
    return (name !== 'guest-backend.ts') && (name !== 'create-the-machine-step.ts');
  },
},);

hold({
  claim: 'the recipe\'s create step is the one this check drove',
  holds: textHoldsCode({
    text: recipeText,
    fragment: 'createTheMachine({',
  },)
    && textHoldsCode({
      text: recipeText,
      fragment: 'const imageWord = options.guestImage ?? options.image ?? options.backend.defaultGuestImage;',
    },),
},);
hold({
  claim: 'no sentence of the recipe names a backend of its own, so a run on the cloud backend is told the cloud words',
  holds: !recipeText.includes('--backend libvirt'),
},);

//endregion The shipped create bound and the recipe's own call

console.log(`the create step holds every claim: ${String(claimsHeld.length,)} held`,);
