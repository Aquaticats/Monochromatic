/**
 Check one wrapper branch at Beam and land it when every step is green.

 This is `native:rented:branch`, the branch check the scratch script `wrapper-branch-at-beam.py` made first: for one
 branch it finds or makes the branch's worktree, refuses uncommitted changes, merges main when the settings ask, pushes
 the branch and waits until GitHub holds its full commit, rents one Beam machine for the lints and one for the tests (or
 one machine when the settings ask for it), prints one line per step with its exit and nextest's summary, destroys every
 machine of both prefixes, lists both prefixes after to prove none stands, and, only when every step is green and no
 machine stands, hands each landing settings file the settings name to the repository's landing command.

 It runs the branch worktree's own `native-rented-machine.ts`, which is what the `native:rented:check`,
 `native:rented:clippy`, `native:rented:test`, `native:rented:test:binary` and `native:rented:destroy` tasks run, and
 keeps the scratch script's settings file shape and printed words:

 ```sh
 # package/git-policy/cli: one settings file, in the shape the scratch script read
 pants --no-pantsd run //package/git-policy/cli:native.rented.branch -- /path/to/settings.json
 ```

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { caughtValueStack, } from '@monochromatic-dev/caught-value-core/ts';
import { wait, } from '@monochromatic-dev/async-time-core/ts';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  resolveGuestBackend,
} from './mvm-guest-backend.ts';
import {
  assertWorktreeClean,
  headCommitOfWorktree,
  mergeMainIntoBranchIfAsked,
  publishBranchToOrigin,
} from './native-rented-branch-branching.ts';
import {
  type CleanupState,
  machineCleanupOf,
} from './native-rented-branch-cleanup.ts';
import {
  type LandingCommandRunner,
  landingCommandWordsOf,
  runLandingCalls,
} from './native-rented-branch-landing.ts';
import {
  type RedStep,
  redMessageOf,
} from './native-rented-branch-lines.ts';
import {
  branchSettingsOf,
} from './native-rented-branch-settings.ts';
import {
  STEP_IS_GREEN,
  runRentedStep,
} from './native-rented-branch-step.ts';
import {
  type RentedTaskRunner,
  runRentedTaskInWorktree,
} from './native-rented-branch-task.ts';
import {
  type BranchEnvironment,
  ensureWorktreeForBranch,
  mainCheckoutOf,
  removeMadeWorktree,
} from './native-rented-branch-worktree.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';

/**
 The worktree this script runs in, found from its own folder so a call never depends on the directory it started in.
 */
export const WORKTREE_ROOT: string = resolve(
  import.meta.dirname,
  '..',
  '..',
  '..',
  '..',
);

/**
 The folder, below a worktree, where the rented tasks and this check keep their logs.
 */
const RENTED_LOG_FOLDER_PARTS: readonly string[] = [
  'package',
  'git-policy',
  'cli',
  'target',
  'rented-machine-logs',
];

/**
 Print one line of this check's own output.

 @param line - the line to print
 */
function printToConsole(line: string,): void {
  console.log(line,);
}

/**
 The options a test may replace, and the defaults a person's run uses.
 */
export type BranchRunOptions = {
  /**
   The folder the repository's main checkout is found from.
   */
  readonly root?: string;
  /**
   The environment the commands run with.
   */
  readonly environment?: BranchEnvironment;
  /**
   The landing command's words before the landing settings path.
   */
  readonly landingCommand?: readonly string[];
  /**
   How one rented task is run.
   */
  readonly runRentedTask?: RentedTaskRunner;
  /**
   How one landing command is run.
   */
  readonly runLandingCommand?: LandingCommandRunner;
  /**
   Where the check prints its lines.
   */
  readonly print?: (line: string,) => void;
  /**
   The clock the lines, waits and bounds read.
   */
  readonly now?: () => number;
  /**
   How a wait sleeps.
   */
  readonly sleep?: (milliseconds: number,) => Promise<void>;
  /**
   The folder the step logs are written in.
   */
  readonly logDirectory?: string;
};

/**
 Run one branch check.

 @param argv - the words after the script's path, the first being the settings file

 @param root - the folder the repository's main checkout is found from

 @param environment - the environment the commands run with

 @param landingCommand - the landing command's words before the landing settings path

 @param runRentedTask - how one rented task is run

 @param runLandingCommand - how one landing command is run

 @param print - where the check prints its lines

 @param now - the clock the lines, waits and bounds read

 @param sleep - how a wait sleeps

 @param logDirectory - the folder the step logs are written in

 @returns zero when every step was green, no machine of either prefix stands after the destroys, and every landing
   command exited zero; otherwise one with the same printed lines the scratch script printed

 @example
 ```ts
 const status = await main({ argv: ['/path/to/beam.json',], });
 ```
 */
export async function main({
  argv,
  root = WORKTREE_ROOT,
  environment = process.env,
  landingCommand,
  runRentedTask = runRentedTaskInWorktree,
  runLandingCommand,
  print = printToConsole,
  now = Date.now,
  sleep = wait,
  logDirectory,
}: {
  readonly argv: readonly string[];
} & BranchRunOptions,): Promise<number> {
  /**
   The settings file the command line names.
   */
  const [settingsWord,] = argv;
  if (settingsWord === undefined)
    throw new RentedMachineError('usage: native:rented:branch -- <settings.json>',);
  /**
   The settings file's absolute path.
   */
  const settingsPath = resolve(settingsWord,);
  /**
   The check's checked settings.
   */
  const settings = await branchSettingsOf({ settingsPath, },);
  /**
   The folder the settings file stands in, which its landing entries resolve against.
   */
  const settingsDirectory = dirname(settingsPath,);
  /**
   The backend every machine of the check is made and ended on, read once from the check's environment before any step
   or worktree is made.
   */
  const backend = resolveGuestBackend({ env: environment, },);
  /**
   The repository's main checkout.
   */
  const repositoryRoot = await mainCheckoutOf({
    root,
    environment,
  },);
  /**
   The branch's worktree, made when none stood.
   */
  const worktreeInfo = await ensureWorktreeForBranch({
    repositoryRoot,
    branch: settings.branch,
    environment,
    print,
  },);
  /**
   The worktree every step runs in.
   */
  const { worktree, } = worktreeInfo;
  /**
   The cleanup that removes the worktree this check made, however the check ends.
   */
  await using _worktreeCleanup = {
    async [Symbol.asyncDispose](): Promise<void> {
      if (worktreeInfo.madeWorktree === undefined)
        return;
      await removeMadeWorktree({
        repositoryRoot,
        worktree: worktreeInfo.madeWorktree,
        environment,
        print,
      },);
    },
  };
  /**
   Every step that made the run red, in the order its line was printed.
   */
  const red: RedStep[] = [];
  /**
   Whether the listings after the destroys proved that no machine of either prefix stands.
   */
  const cleanup: CleanupState = { proved: true, };
  await assertWorktreeClean({
    worktree,
    environment,
  },);
  await mergeMainIntoBranchIfAsked({
    worktree,
    mergeMain: settings.mergeMain,
    environment,
    print,
    now,
  },);
  /**
   The full commit the branch carries and the machines fetch.
   */
  const head = await headCommitOfWorktree({
    worktree,
    environment,
  },);
  await publishBranchToOrigin({
    worktree,
    branch: settings.branch,
    head,
    environment,
    print,
    now,
    sleep,
  },);
  /**
   Both slots' prefixed machine names.
   */
  const machineSlots = {
    r1: `${settings.letters}-r1`,
    r2: `${settings.lettersForTests}-r2`,
  };
  /**
   The create log the rented tasks write in this worktree.
   */
  const createLogPath = join(
    worktree,
    ...RENTED_LOG_FOLDER_PARTS,
    'mvm-create.log',
  );
  /**
   The folder this check's masked step logs go in.
   */
  const stepLogDirectory = logDirectory ?? join(
    worktree,
    ...RENTED_LOG_FOLDER_PARTS,
  );
  /**
   Run one step and record it when it was red.

   @param slot - the machine slot the step runs on

   @param action - the action word

   @param filterWords - the filter words the action takes
   */
  async function oneStep({
    slot,
    action,
    filterWords,
  }: {
    readonly slot: 'r1' | 'r2';
    readonly action: string;
    readonly filterWords: readonly string[];
  },): Promise<void> {
    /**
     What the step made of its run, `STEP_IS_GREEN` when it was green.
     */
    const step = await runRentedStep({
      request: {
        worktree,
        backend,
        action,
        slot,
        machine: machineSlots[slot],
        filterWords,
        environment,
      },
      settings,
      createLogPath,
      logDirectory: stepLogDirectory,
      runTask: runRentedTask,
      print,
      now,
      sleep,
    },);
    if (step !== STEP_IS_GREEN)
      red.push(step,);
  }
  /**
   Run every lint the settings name on the first machine.
   */
  async function lints(): Promise<void> {
    for (const what of settings.lints) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the lints run one after the other in the settings' order on one machine
      await oneStep({
        slot: 'r1',
        action: what,
        filterWords: [],
      },);
    }
  }
  /**
   Run every library filter and every executable filter on the test machine, or on the first when one machine was asked.
   */
  async function tests(): Promise<void> {
    /**
     The slot the tests run on.
     */
    const slot = settings.oneMachine ? 'r1' : 'r2';
    for (const filter of settings.library) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the library filters run one after the other in the settings' order
      await oneStep({
        slot,
        action: 'test',
        filterWords: [filter,],
      },);
    }
    for (const filter of settings.program) {
      // oxlint-disable-next-line eslint/no-await-in-loop -- the executable filters run one after the other in the settings' order
      await oneStep({
        slot,
        action: 'test:binary',
        filterWords: [filter,],
      },);
    }
  }
  {
    /**
     The cleanup that destroys both machine prefixes and lists them again after the steps.
     */
    await using _machineCleanup = machineCleanupOf({
      worktree,
      repositoryRoot,
      machines: machineSlots,
      letters: settings.letters,
      testLetters: settings.lettersForTests,
      environment,
      backend,
      runTask: runRentedTask,
      print,
      state: cleanup,
    },);
    if (settings.oneMachine) {
      await lints();
      await tests();
    }
    else {
      await Promise.all([
        lints(),
        tests(),
      ],);
    }
  }
  if (red.length > 0) {
    print(redMessageOf({ red, },),);
    return 1;
  }
  if (!cleanup.proved) {
    print('NOT LANDED, the listing after the destroys did not prove the machines of the round gone',);
    return 1;
  }
  /**
   The landing command's words, before the landing settings file's path.
   */
  const resolvedLandingCommand = landingCommand ?? await landingCommandWordsOf({ repositoryRoot, },);
  /**
   Every landing command's exit status.
   */
  const statuses = await runLandingCalls({
    landEntries: settings.land,
    settingsDirectory,
    repositoryRoot,
    landingCommand: resolvedLandingCommand,
    environment,
    letters: settings.letters,
    testLetters: settings.lettersForTests,
    print,
    ...(runLandingCommand === undefined ? {} : { runCommand: runLandingCommand, }),
  },);
  return statuses.every(function endedZero(status: number,): boolean {
    return status === 0;
  },)
    ? 0
    : 1;
}

if (import.meta.main) {
  try {
    process.exitCode = await main({ argv: process.argv
      .slice(2,), },);
  }
  catch (error) {
    console.error(caughtValueStack(error,),);
    process.exitCode = 1;
  }
}
