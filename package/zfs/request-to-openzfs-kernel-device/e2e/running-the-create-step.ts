// One run of the create step against a stand-in `mvm`: its controls, the step, and what the stand-in answered.
//
// What:  puts `fixture.stand-in-mvm.ts` on a `PATH` of its own under this package's `target/`, writes the control
//        files one scenario sets, drives the recipe's own create step (`create-the-machine-step.ts`) against it, and
//        hands back what the step said, every call the stand-in answered and every machine it still holds.
// Why a stand-in: the defect is what the recipe does when `mvm create` is killed after a provider has been asked for a
//        machine, and renting one to show it is what the standing bounds on billed machines forbid a check from doing
//        (`doc/decision/mvm-gains-an-ovhcloud-backend-billed-by-the-second.md`). No claim about real `mvm` behaviour
//        rests on this fixture: the stand-in says in itself what it is, and every message it answers is either the real
//        producer's own words, cited there, or says it is made up.
// Why the controls are all written: the stand-in reads every control file a scenario could set, so an empty file is
//        the control a scenario did not set, and no existence test stands between a scenario and its meaning.

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { text, } from 'node:stream/consumers';
import {
  mkdir,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  createTheMachine,
  type CreateBounds,
} from './create-the-machine-step.ts';
import {
  type GuestBackendKind,
  GUEST_BACKENDS,
} from './guest-backend.ts';
import {
  type ListedMachine,
  machinesListedIn,
} from './host-commands.ts';

//region The fixture's own folder

/**
 The folder one run works in, which is this process's own so two checks running at once never share a stand-in, a
 control or a machine store.
 */
const WORK = join(
  import.meta.dirname,
  '..',
  'target',
  'create-the-machine-step-check',
  String(process.pid,),
);

/**
 The stand-in `mvm` this fixture puts on a `PATH` of its own.
 */
const STAND_IN = join(
  import.meta.dirname,
  'fixture.stand-in-mvm.ts',
);

/**
 The folder the stand-in is reached through, which is the whole `PATH` a run of the step is given, so a real `mvm` is
 never reachable from here and a missing stand-in fails instead of renting a machine
 (`package/mvm/cli/src/config.ts` names the `mvm-` prefix every one of them carries).
 */
const PATH_FOLDER = join(
  WORK,
  'bin',
);

/**
 The folder the stand-in keeps its controls, its machine store and its call log in.
 */
const STATE_FOLDER = join(
  WORK,
  'state',
);

/**
 The folder the recipe's step writes one log per command into.
 */
const LOG_FOLDER = join(
  WORK,
  'logs',
);

/**
 Every control file the stand-in reads or writes, so a scenario that sets none still leaves all of them there.
 */
const CONTROL_NAMES: readonly string[] = [
  'create-exit',
  'create-message',
  'create-records-machine',
  'create-sleep-ms',
  'create-state',
  'destroy-attempted',
  'destroy-refusal',
  'disappear-after-listings',
  'exec-exit',
  'exec-message',
  'exec-stdout',
  'list-exit',
  'list-exit-after-destroy',
  'listings-seen',
];

/**
 The machine store a scenario starts from, written empty when it starts from no machine.
 */
const STORE = join(
  STATE_FOLDER,
  'machines.txt',
);

/**
 The log of every call the stand-in answers.
 */
const CALLS = join(
  STATE_FOLDER,
  'calls.txt',
);

//endregion The fixture's own folder

//region One scenario

/**
 What one run of the create step starts from.
 */
export type Scenario = {
  /**
   What the run is, in the words a reader needs when a claim about it fails.
   */
  readonly name: string;
  /**
   The backend the run resolved.
   */
  readonly backend: GuestBackendKind;
  /**
   The bounds the run names, which are shorter than the shipped ones so a removal is not held on this host.
   */
  readonly bounds: CreateBounds;
  /**
   The control files this scenario sets, by the name the stand-in reads; every other one is written empty.
   */
  readonly controls: Readonly<Record<string, string>>;
  /**
   The machines the stand-in holds before the run, as the name a run gave each.
   */
  readonly listedBefore?: readonly string[];
  /**
   The machine name this run asks the provider for, or `guest-a` for a run that asks for a well-formed one.
   */
  readonly machineName?: string;
  /**
   The size words `mvm create` is given after its image word, or none when the backend's own size rule picks one.
   */
  readonly sizeWords?: readonly string[];
};

/**
 What one run of the create step said, asked for and left behind.
 */
export type Run = {
  /**
   What the step threw, in its own words, or nothing when it returned.
   */
  readonly said: string;
  /**
   Every call the stand-in answered, in the order it answered them.
   */
  readonly calls: readonly string[];
  /**
   Every machine the stand-in still holds when the run ended.
   */
  readonly machines: readonly ListedMachine[];
};

/**
 Write one scenario's controls, its machine store and the folder the stand-in is reached through.

 The `PATH` and the folder the stand-in answers from reach that one command and no other: the check's own environment
 stays what every subject it starts inherits, and it holds the home `the-home-a-check-writes-under.ts` gave it.

 @param scenario - what the run starts from

 @returns the environment the step's `mvm` calls are given
 */
async function writeTheScenario({ scenario, standInPrograms = {}, }: {
  readonly scenario: Omit<Scenario, 'bounds'>;
  readonly standInPrograms?: Readonly<Record<string, string>>;
},): Promise<Readonly<Record<string, string>>> {
  await rm(
    WORK,
    {
      recursive: true,
      force: true,
    },
  );
  // Every scenario reuses the same machine name under one home, so the run-owned note a failed create left for
  // mvm's sweep is cleared between scenarios; the check world is the only place two runs share one name.
  await rm(
    join(
      homedir(),
      '.local',
      'share',
      'mvm',
      'provider-records',
    ),
    {
      recursive: true,
      force: true,
    },
  );
  await Promise.all([
    PATH_FOLDER,
    STATE_FOLDER,
    LOG_FOLDER,
  ].map(async function oneFolder(folder: string,): Promise<void> {
    await mkdir(
      folder,
      { recursive: true, },
    );
  },));
  await symlink(
    STAND_IN,
    join(
      PATH_FOLDER,
      'mvm',
    ),
  );
  await symlink(
    process.execPath,
    join(
      PATH_FOLDER,
      'node',
    ),
  );
  await Promise.all(
    Object.entries(standInPrograms,)
      .map(async function oneProgram([programName, programText,]: readonly [string, string,],): Promise<void> {
        await writeFile(
          join(
            PATH_FOLDER,
            programName,
          ),
          programText,
          { mode: 0o755, },
        );
      },),
  );
  await writeFile(
    CALLS,
    '',
  );
  await Promise.all(
    CONTROL_NAMES.map(async function oneControl(controlName: string,): Promise<void> {
      await writeFile(
        join(
          STATE_FOLDER,
          controlName,
        ),
        scenario.controls[controlName] ?? '',
      );
    },),
  );
  /**
   One store line per machine the scenario says is there before the run, in the stand-in's own shape.
   */
  const listings = (scenario.listedBefore ?? [])
    .map(function oneMachine(each: string,): string {
      return `${each} active 2 8`;
    },);
  await writeFile(
    STORE,
    `${listings.join('\n',)}\n`,
  );
  return {
    ...process.env,
    MVM_STAND_IN_ROOT: STATE_FOLDER,
    PATH: PATH_FOLDER,
  };
}

/**
 Read what the stand-in answered and what it still holds.

 @returns every call it answered, in order, and every machine it holds
 */
async function whatTheStandInAnswered(): Promise<Pick<Run, 'calls' | 'machines'>> {
  /**
   Every call the stand-in answered, in the order it appended them.
   */
  const calls = (await readFile(
    CALLS,
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
  return {
    calls,
    machines: machinesListedIn(
      await readFile(
        STORE,
        'utf8',
      ),
    ),
  };
}

/**
 Run the recipe's own create step once, against one scenario's stand-in.

 @param scenario - what the run starts from

 @returns what the step said when it failed, what the stand-in answered and what it still holds

 @example
 ```ts
 const run = await runTheCreateStep({ scenario: KILLED });
 run.calls; // ['--backend ovh list', '--backend ovh create --needs-vm kernel-modules --image Ubuntu 24.04 guest-a', ...]
 ```
 */
export async function runTheCreateStep({ scenario, }: {
  readonly scenario: Scenario;
},): Promise<Run> {
  /**
   The environment the step's `mvm` calls are given, which this run's own `PATH` and stand-in folder decide.
   */
  const environment = await writeTheScenario({ scenario, },);
  return {
    said: await whatTheStepSaid({
      scenario,
      environment,
    },),
    ...await whatTheStandInAnswered(),
  };
}

/**
 Run the recipe's create step once and answer what it said when it failed.

 @param scenario - what the run starts from

 @param environment - the environment the step's `mvm` calls are given

 @returns the step's own failure, in its words, or nothing when it returned

 @example
 ```ts
 const said = whatTheStepSaid({ scenario: KILLED, environment }); // 'creating ... failed: ...'
 ```
 */
async function whatTheStepSaid({
  scenario,
  environment,
}: {
  readonly scenario: Scenario;
  readonly environment: Readonly<Record<string, string>>;
},): Promise<string> {
  try {
    await createTheMachine({
      logDir: LOG_FOLDER,
      name: scenario.machineName ?? 'guest-a',
      backend: GUEST_BACKENDS[scenario.backend],
      imageWord: 'Ubuntu 24.04',
      ...((scenario.sizeWords === undefined) ? {} : { sizeWords: scenario.sizeWords, }),
      bounds: scenario.bounds,
      environment,
    },);
    return '';
  }
  catch (caught) {
    return String(caught,);
  }
}

/**
 Run a whole recipe with the same private machine store as the isolated create step.
 Only the stand-in and Node are reachable on its search path.

 @param scenario - listing and command answers from the stand-in

 @param step - command that takes responsibility for its guest

 @param keepGuest - request retention even when preparation fails

 @returns process refusal, provider calls and surviving machines

 @throws Error when starting the recipe fails

 @example
 ```ts
 const run = await runTheGuestRecipe({ scenario, step: 'arm' });
 ```
 */
export async function runTheGuestRecipe({
  keepGuest = false,
  scenario,
  step,
  extraArguments = [],
  standInPrograms = {},
}: {
  readonly scenario: Omit<Scenario, 'bounds'>;
  readonly keepGuest?: boolean;
  readonly step: string;
  readonly extraArguments?: readonly string[];
  readonly standInPrograms?: Readonly<Record<string, string>>;
},): Promise<Run> {
  /**
   Start the actual command, so a refusal returned by create also reaches the outer cleanup code.
   */
  const child = spawn(
    process.execPath,
    [
      join(
        import.meta.dirname,
        'run-fixture.ts',
      ),
      step,
      '--backend',
      scenario.backend,
      '--name',
      scenario.machineName ?? 'guest-a',
      '--log-dir',
      LOG_FOLDER,
      ...extraArguments,
      ...(keepGuest ? ['--keep-guest',] : []),
    ],
    {
      env: await writeTheScenario({ scenario, standInPrograms, },),
      stdio: [
        'ignore',
        'ignore',
        'pipe',
      ],
    },
  );
  /**
   A refusal must include the recipe's error. Spawning a missing program rejects the check itself.
   */
  const [
    ,
    errorText,
  ] = await Promise.all([
    once(
      child,
      'close',
    ),
    text(child.stderr,),
  ],);
  return {
    said: child.exitCode === 0 ? '' : errorText,
    ...await whatTheStandInAnswered(),
  };
}

/**
 The bounds every scenario names, which are shorter than the shipped ones so a wait costs seconds rather than minutes.

 Each is many times what one start of the stand-in takes, which is a Node program's start: 80 to 355 ms were measured on
 a machine whose load average was twice its processor count. A bound near that kills a create that works, or ends the
 listing reads before the listing has answered, whenever the machine is busy, as a shared runner with these checks side
 by side is.
 */
export const SHORT_BOUNDS: CreateBounds = {
  createMs: 5_000,
  removalMs: 5_000,
  listingMs: 5_000,
  pollMs: 50,
};

/**
 The `create-sleep-ms` control of a scenario whose create has to be killed: far past the create bound, and never waited
 out, because the kill ends the stand-in.
 */
export const SLEEP_PAST_THE_CREATE_BOUND = '60000';

//endregion One scenario
