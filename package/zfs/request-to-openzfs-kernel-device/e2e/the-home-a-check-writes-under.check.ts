// Holds that every check of this folder hands the subject it starts a home of the check's own, and holds it with a
// subject this check can watch write.
//
// What:  runs the recipe's own create step against the stand-in `mvm` once with a home standing in for the account's own
//        and once with the home `the-home-a-check-writes-under.ts` hands it, then runs every check the package's
//        `test:tooling` task runs as a child, each with a home of its own, and reads the machine store `mvm` keeps under
//        each home. It also reads the `test:gate-image` chain to hold the gate image build out of `test:tooling`.
// Why:   issue 6716 is six `stand-in-…` folders under the account's real `~/.local/share/mvm/vms`, each holding one empty
//        `shared` folder, which is the folder `mvm create` and `mvm push` make under `homedir()` (`mkdir(vmDir)` and
//        `mkdir(sharedDir)` in `package/mvm/cli/src/create.ts`, `mkdir(sharedDir)` in `file-transfer.ts`). A check that
//        is meant to drive stand-ins only must therefore hand its subject a home of its own; `AGENTS.md` says so
//        (rule `THR`), and only a subject the check can watch write proves that it does.
// Why the second run is the control: the first run makes the same machine store under the home the check was started
//        with, so the reading this check makes cannot be one that never sees a write. Take the home out of any check
//        below and this file fails, naming the folder the machine was made in.
//
// Usage: node e2e/the-home-a-check-writes-under.check.ts
//        CHECK_HOME=<dir> node e2e/the-home-a-check-writes-under.check.ts   # adopt <dir> instead of one under target/

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import type { ListedMachine, } from './host-commands.ts';
import {
  runTheCreateStep,
  SHORT_BOUNDS,
  type Scenario,
} from './running-the-create-step.ts';
import {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';
import {
  machineNamesUnder,
  machineStoreUnder,
  pathsGained,
  pathsUnder,
  theHomeTheCheckWasStartedWith,
  useTheHomeACheckWritesUnder,
} from './fixture.the-home-a-check-writes-under.ts';

//region The machine this check watches a subject make

/**
 The run whose create makes one local machine and leaves it, which is a store write this check can read.

 `libvirt` is the backend that keeps its machines under `homedir()/.local/share/mvm/vms` (`VMS_DIR` in
 `package/mvm/cli/src/config.ts`), so it is the one whose create writes a home at all.
 */
const LOCAL_CREATE: Scenario = {
  name: 'a local machine a create made, which the store under the home it was started with holds',
  backend: 'libvirt',
  bounds: SHORT_BOUNDS,
  controls: { 'create-records-machine': 'yes', },
};

/**
 The name the recipe's create step asks a provider for when a scenario names none, which is the machine this check
 reads out of a store (`running-the-create-step.ts`).
 */
const THE_MACHINE_NAME = 'guest-a';

/**
 Milliseconds one check the task runs may take here, which is the bound the longest of them was measured well inside.

 The create step's check makes five runs of the recipe's step on this host, the module-step checks run their shells once
 per state, and the gate-image check starts the gate image five times; none of them reaches a guest. That last one
 measured 1m10.192s alone on 2026-11-30 (the `time` its own run printed), and the checks here run beside each other, so
 this bound is ten of that.
 */
const CHECK_BOUND_MILLISECONDS = 700_000;

/**
 How many trailing lines of a check's output its failure claim repeats.
 */
const CHECK_TAIL_LINES = 20;

//endregion The machine this check watches a subject make

//region Starting another check

/**
 What one child check answered: whether it ended 0, and how it ended with its last lines.

 */
type ChildCheckEnd = {
  /**
   Whether the child ended with status 0.
   */
  readonly ended: boolean;
  /**
   How the child ended and the last lines it printed, for a claim that fails.
   */
  readonly detail: string;
};

/**
 Run one check the task runs, with the two folders this file gives it, and answer whether it ended 0.

 The child's two streams are kept so a failure claim repeats how it ended and its last lines. `once` turns the child's
 own `close` event into the promise this waits on (`AGENTS.md`, rule `PP1`: no `new Promise`), and a child that could
 not be started at all says so here rather than reading as a check that passed.

 @param check - the check's path, as the task names it

 @param handed - the folder this file hands it through `CHECK_HOME`

 @param startedWith - the home this file starts it with

 @returns whether the check ended 0, and how it ended with its last lines

 @example
 ```ts
 await endedWithoutThrowing({ check: 'e2e/guest-backend.check.ts', handed, startedWith });
 ```
 */
async function endedWithoutThrowing({
  check,
  handed,
  startedWith,
}: {
  readonly check: string;
  readonly handed: string;
  readonly startedWith: string;
},): Promise<ChildCheckEnd> {
  /**
   The check as this file starts it, in this package with its two homes named and its output kept here.
   */
  const child = spawn(
    process.execPath,
    [check,],
    {
      cwd: join(
        import.meta.dirname,
        '..',
      ),
      env: {
        ...process.env,
        CHECK_HOME: handed,
        HOME: startedWith,
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      timeout: CHECK_BOUND_MILLISECONDS,
    },
  );
  /**
   What the child printed on its two streams, kept for a failure claim.
   */
  const said: string[] = [];
  child.stdout
    ?.on(
    'data',
    function collectOut(chunk: unknown,): void {
      said.push(String(chunk,),);
    },
    );
  child.stderr
    ?.on(
    'data',
    function collectErr(chunk: unknown,): void {
      said.push(String(chunk,),);
    },
    );
  try {
    /**
     What that child's own `close` event carried: its status first, which is nothing when a signal ended it.
     */
    const closed: readonly unknown[] = await once(
      child,
      'close',
    );
    /**
     The words naming how the child ended: its status or its signal.
     */
    const how = (typeof closed[0]) === 'number'
      ? `status ${String(closed[0],)}`
      : `signal ${String(closed[1],)}`;
    /**
     The last non-empty lines the child printed.
     */
    const lastLines = said.join('',)
      .split('\n',)
      .map(function trimmed(line: string,): string {
        return line.trimEnd();
      },)
      .filter(function hasText(line: string,): boolean {
        return line.length > 0;
      },)
      .slice(-CHECK_TAIL_LINES,)
      .join('\n',);
    return {
      ended: closed[0] === 0,
      detail: `ended with ${how}; last lines:\n${lastLines}`,
    };
  }
  catch (caught) {
    console.error(`the check ${check} failed: ${String(caught,)}`,);
    return {
      ended: false,
      detail: `could not be started or did not close: ${String(caught,)}`,
    };
  }
}

//endregion Starting another check

//region Reading the store under a home

/**
 Read the machine store under one home, as the paths it holds.

 @param home - the home whose store is read

 @returns every path under that home's store, in order, and none when the store is not there

 @example
 ```ts
 storeUnder({ home: '/a/home' }); // ['guest-a', 'guest-a/shared']
 ```
 */
async function storeUnder({ home, }: { readonly home: string },): Promise<readonly string[]> {
  return await pathsUnder({ folder: machineStoreUnder({ home, },), },);
}

/**
 The checks one task of the package runs and whether that task reaches the gate image build, read from its `BUILD`.
 */
type TaskChain = {
  /**
   Every check the task runs, in the order its dependency chain runs them, as a path from this folder.
   */
  readonly checks: readonly string[];
  /**
   Whether the task's chain runs `_dependency_build.gate-image`.
   */
  readonly reachesGateImageBuild: boolean;
};

/**
 The checks one task of the package runs and whether its chain builds the gate image, read from its `BUILD` target chain.

 A check added to the task is therefore one this file holds, without this file naming it, and a check this file does not
 find in the task is one nothing here covers.

 @param taskFile - the package's `BUILD`, whose target chain holds the checks

 @param task - the task whose chain is read, such as `test.tooling`

 @returns each check the task runs and whether its chain reaches the gate image build

 @example
 ```ts
 checksTheTaskRuns({ taskFile: '/a/package/BUILD', task: 'test.tooling' }); // { checks: ['e2e/create-the-machine-step.check.ts'], reachesGateImageBuild: false }
 ```
 */
async function checksTheTaskRuns({ taskFile, task, }: {
  readonly taskFile: string;
  readonly task: string;
},): Promise<TaskChain> {
  /**
   The task file's text, read once.
   The formatter puts each item of a long list on its own line, so each list is put back on one.
   */
  const text = (await readFile(
    taskFile,
    'utf8',
  ))
    .replaceAll(',\n    ]', ']',)
    .replaceAll('\n    ]', ']',)
    .replaceAll('\n        "', ' "',)
    .replaceAll("\n        '", " '",);
  /**
   One Pants target's arguments and its internal execution dependencies.
   */
  type BuildTarget = {
    readonly args: readonly string[];
    readonly executionDependencies: readonly string[];
  };
  /**
   Every target in the file, keyed by its target name.
   */
  const targets = new Map<string, BuildTarget>();
  /**
   Name, arguments and dependencies of the target whose block is being read.
   */
  let name: string | undefined;
  let args: readonly string[] = [];
  let executionDependencies: readonly string[] = [];
  /**
   Whether the lines read so far are inside a top-level target block.
   */
  let insideTarget = false;
  /**
   Clear the fields of the target whose block ended or begins.
   */
  const clearFields = (): void => {
    name = undefined;
    args = [];
    executionDependencies = [];
  };
  /**
   Read one JSON field of a target line, or `undefined` when the line carries another field.

   @param line - one trimmed line inside a target block

   @param field - the field name before its equals sign

   @returns the parsed field value, or `undefined`
   */
  const fieldValue = (line: string, field: string,): unknown => {
    const prefix = `${field}=`;
    if (!line.startsWith(prefix,))
      return undefined;
    const raw = line.slice(prefix.length,);
    const textValue = raw.endsWith(',') ? raw.slice(0, (-1)) : raw;
    return JSON.parse(textValue,);
  };
  for (const line of text.split('\n',)) {
    if (!insideTarget) {
      if ((line === line.trimStart()) && line.endsWith('(',)) {
        insideTarget = true;
        clearFields();
      }
      continue;
    }
    if (line === ')') {
      if (name !== undefined)
        targets.set(name, { args, executionDependencies, },);
      clearFields();
      insideTarget = false;
      continue;
    }
    /**
     The line without its indentation, which is how each target field begins.
     */
    const trimmed = line.trim();
    const parsedName = fieldValue(trimmed, 'name',);
    if (typeof parsedName === 'string') {
      name = parsedName;
      continue;
    }
    const parsedArgs = fieldValue(trimmed, 'args',);
    if (Array.isArray(parsedArgs,) && parsedArgs.every((entry: unknown,): entry is string => typeof entry === 'string'))
      args = parsedArgs;
    const parsedDependencies = fieldValue(trimmed, 'execution_dependencies',);
    if (Array.isArray(parsedDependencies,)
      && parsedDependencies.every((entry: unknown,): entry is string => typeof entry === 'string'))
      executionDependencies = parsedDependencies;
  }
  /**
   Every check the task runs, in the order its dependency chain runs them.
   */
  const checks: string[] = [];
  /**
   Targets still to visit, starting from the task itself.
   */
  const pending: string[] = [task,];
  /**
   Targets already visited.
   */
  const visited = new Set<string>();
  /**
   Whether the chain reached the gate image build.
   */
  let reachesGateImageBuild = false;
  while (pending.length > 0) {
    const targetName = pending.pop();
    if (targetName === undefined || visited.has(targetName))
      continue;
    visited.add(targetName);
    if (targetName === '_dependency_build.gate-image')
      reachesGateImageBuild = true;
    const target = targets.get(targetName,);
    if (target === undefined)
      continue;
    const [check,] = target.args;
    if (check !== undefined && check.startsWith('e2e/',) && check.endsWith('.check.ts',))
      checks.push(check);
    for (const dependency of target.executionDependencies) {
      if (dependency.startsWith(':',))
        pending.push(dependency.slice(1,));
    }
  }
  return {
    checks: checks.reverse(),
    reachesGateImageBuild,
  };
}

//endregion Reading the store under a home

//region The store under the home the check was started with

/**
 The home this check was started with, read before this check points the environment anywhere else.
 */
const THE_HOME_THIS_CHECK_WAS_STARTED_WITH = theHomeTheCheckWasStartedWith();

/**
 Every path the store under that home held when this check started, so a write of its own subjects is what a later
 reading differs by.
 */
const THE_STORE_IT_STARTED_WITH = await storeUnder({ home: THE_HOME_THIS_CHECK_WAS_STARTED_WITH, },);

//endregion The store under the home the check was started with

//region A subject that writes the store of the home it was started with

/**
 The folder one run of this check works in, which holds the process's number so two runs never read each other's store.
 */
const WORK = join(
  import.meta.dirname,
  '..',
  'target',
  'the-home-a-check-writes-under',
  String(process.pid,),
);

/**
 The home this check gives a subject that is started with no home of its own, which stands in for the account's home so
 nothing here writes one.
 */
const THE_HOME_A_SUBJECT_WAS_STARTED_WITH = join(
  WORK,
  'home-a-subject-was-started-with',
);

// The arm that models a check with no home of its own: the subject is started with the home this process has, which is
// set here to a folder of this check's own rather than the account's, so this arm writes nothing of the account's.
Object.assign(
  process.env,
  { HOME: THE_HOME_A_SUBJECT_WAS_STARTED_WITH, },
);

/**
 What the subject said and what its stand-in still held, with the home standing in for the account's own.
 */
const inheritedRun = await runTheCreateStep({ scenario: LOCAL_CREATE, },);

hold({
  claim: 'a subject a check starts with no home of its own makes the machine mvm keeps under that home',
  holds: (await machineNamesUnder({ home: THE_HOME_A_SUBJECT_WAS_STARTED_WITH, },)).includes(THE_MACHINE_NAME,),
},);
hold({
  claim: 'that machine is the one the recipe\'s create step asked for, and the create said nothing',
  holds: (inheritedRun.said === '')
    && inheritedRun.machines
      .some(function isThatMachine(machine: ListedMachine,): boolean {
        return machine.name === THE_MACHINE_NAME;
      },),
},);

//endregion A subject that writes the store of the home it was started with

//region A subject handed a home of the check's own

/**
 The folders this check's own subjects are given, which is the same call every check of this folder makes.
 */
const THE_HOME = await useTheHomeACheckWritesUnder({ name: 'the-home-a-check-writes-under', },);

/**
 Every path the store under the home the first arm wrote held before the second arm ran, so the second arm's write is
 what a later reading differs by.
 */
const THE_STORE_BEFORE_THE_HANDED_RUN = await storeUnder({ home: THE_HOME_A_SUBJECT_WAS_STARTED_WITH, },);

/**
 What the subject said and what its stand-in still held, with the home this check's helper handed it.
 */
const handedRun = await runTheCreateStep({ scenario: LOCAL_CREATE, },);

hold({
  claim: 'a check of this folder hands its subject a home of the check\'s own, and the machine mvm keeps is made there',
  holds: (await machineNamesUnder({ home: THE_HOME.home, },)).includes(THE_MACHINE_NAME,),
},);
hold({
  claim: 'a subject handed that home makes no machine under the home the check was started with',
  holds: pathsGained({
    before: THE_STORE_BEFORE_THE_HANDED_RUN,
    after: await storeUnder({ home: THE_HOME_A_SUBJECT_WAS_STARTED_WITH, },),
  },)
    .length
    === 0,
},);
hold({
  claim: 'the home a check hands its subject is not the home the check was started with',
  holds: (handedRun.said === '') && (THE_HOME.home !== THE_HOME_THIS_CHECK_WAS_STARTED_WITH),
},);

//endregion A subject handed a home of the check's own

//region Every check the task runs

/**
 The path this file has inside the task's own list, which is the one check of the task it never starts again.
 */
const THIS_CHECK = join(
  'e2e',
  'the-home-a-check-writes-under.check.ts',
);

/**
 The package's `BUILD`, whose target chains say which check and build each task runs.
 */
const THE_TASK_FILE = join(
  import.meta.dirname,
  '..',
  'BUILD',
);

/**
 Every check the package's `test:tooling` task runs and whether it reaches the gate image build.
 */
const THE_TOOLING_TASK_CHAIN = await checksTheTaskRuns({
  taskFile: THE_TASK_FILE,
  task: 'test.tooling',
});

/**
 Every check the package's `test:gate-image` task runs and whether it reaches the gate image build.
 */
const THE_GATE_IMAGE_TASK_CHAIN = await checksTheTaskRuns({
  taskFile: THE_TASK_FILE,
  task: 'test.gate-image',
});

hold({
  claim: 'the package\'s task runs the checks this file reads from it, and this file is one of them',
  holds: (THE_TOOLING_TASK_CHAIN.checks.length > 1)
    && THE_TOOLING_TASK_CHAIN.checks.includes(THIS_CHECK,),
  subject: 'the package\'s BUILD task chain',
},);
hold({
  claim: 'the package\'s `test:tooling` task builds no gate image',
  holds: !THE_TOOLING_TASK_CHAIN.reachesGateImageBuild,
  subject: 'the package\'s BUILD task chain',
},);
hold({
  claim: 'the package\'s `test:gate-image` task builds the gate image and runs the check that starts it',
  holds: THE_GATE_IMAGE_TASK_CHAIN.reachesGateImageBuild
    && THE_GATE_IMAGE_TASK_CHAIN.checks.includes('e2e/the-gate-image-serves-an-offline-check.check.ts',),
  subject: 'the package\'s BUILD task chain',
},);
hold({
  claim: 'the package\'s `test:tooling` task runs no check of its `test:gate-image` task',
  holds: THE_GATE_IMAGE_TASK_CHAIN.checks
    .every(function isNotAlsoInTooling(check: string,): boolean {
      return !THE_TOOLING_TASK_CHAIN.checks.includes(check,);
    },),
  subject: 'the package\'s BUILD task chain',
},);

/**
 Every check the package's `test:tooling` task runs, which is every check this folder has but the gate image's.
 */
const THE_CHECKS_THE_TASK_RUNS = THE_TOOLING_TASK_CHAIN.checks;

/**
 What one check the task runs answered when this file started it with a home of its own.
 */
type CheckRun = {
  /**
   The check's path, as the task names it.
   */
  readonly check: string;
  /**
   Whether the check ended 0, which is what says a check ran at all.
   */
  readonly ended: boolean;
  /**
   How the check ended and its last lines, for a claim that fails.
   */
  readonly detail: string;
  /**
   Whether the folder this file handed it holds what the check made before its subject, or nothing when it made none.
   */
  readonly adopted: boolean;
  /**
   Every machine the home this file started it with holds, which must be none.
   */
  readonly machines: readonly string[];
};

/**
 The folder this file hands the check whose path is given, through the variable every check of this folder adopts.

 @param check - the check's path, as the task names it

 @param beside - the word that says which of the two folders this is

 @returns the folder's own path

 @example
 ```ts
 folderFor({ check: 'e2e/create-the-machine-step.check.ts', beside: 'handed-to' });
 ```
 */
function folderFor({
  check,
  beside,
}: {
  readonly check: string;
  readonly beside: string;
},): string {
  return join(
    WORK,
    `${beside}-${check
      .split('/',)
      .join('-',)
      .split('.',)
      .join('-',)}`,
  );
}

/**
 Run one check the task runs with a home of its own, and read what it wrote.

 @param check - the check's path, as the task names it

 @returns what the check answered and what it wrote under the two homes this file gave it

 @example
 ```ts
 await runOneCheck({ check: 'e2e/create-the-machine-step.check.ts' });
 ```
 */
async function runOneCheck({ check, }: { readonly check: string },): Promise<CheckRun> {
  /**
   The folder this file hands that check, which the check makes before it starts its subject.
   */
  const handed = folderFor({
    check,
    beside: 'handed-to',
  },);
  /**
   The home that check is started with, which stands in for the account's own and must stay empty of machines.
   */
  const startedWith = folderFor({
    check,
    beside: 'started-with',
  },);
  /**
   What the check answered.
   */
  const answer = await endedWithoutThrowing({
    check,
    handed,
    startedWith,
  },);
  return {
    check,
    ended: answer.ended,
    detail: answer.detail,
    adopted: (await pathsUnder({ folder: handed, },)).length > 0,
    machines: await machineNamesUnder({ home: startedWith, },),
  };
}

/**
 What every check the task runs answered, each started with a home this file chose and one folder it handed over.

 This check's own path is left out, because it is the file these runs are made from.
 */
const THE_CHECKS_THE_TASK_RUNS_ANSWERED: readonly CheckRun[] = await Promise.all(
  THE_CHECKS_THE_TASK_RUNS
    .filter(function isAnotherCheck(check: string,): boolean {
      return check !== THIS_CHECK;
    },)
    .map(async function oneRun(check: string,): Promise<CheckRun> {
      return await runOneCheck({ check, },);
    },),
);

for (const run of THE_CHECKS_THE_TASK_RUNS_ANSWERED) {
  hold({
    claim: run.ended
      ? `${run.check} ends 0 with a home of its own`
      : `${run.check} ends 0 with a home of its own: ${run.detail}`,
    holds: run.ended,
  },);
  hold({
    claim: `${run.check} adopts the folder CHECK_HOME names before it starts its subject`,
    holds: run.adopted,
  },);
  hold({
    claim: `${run.check} makes no machine under the home it was started with`,
    holds: run.machines
      .length
      === 0,
  },);
}

//endregion Every check the task runs

//region What the account's own home holds

hold({
  claim: 'nothing this check ran made a machine under the store of the home this check was started with',
  holds: pathsGained({
    before: THE_STORE_IT_STARTED_WITH,
    after: await storeUnder({ home: THE_HOME_THIS_CHECK_WAS_STARTED_WITH, },),
  },)
    .length
    === 0,
},);

//endregion What the account's own home holds

console.log(`the home a check writes under holds every claim: ${String(claimsHeld.length,)} held`,);
