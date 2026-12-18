/**
 Hand one green branch to the landing command, keeping the settings shape and the lines the scratch script printed.

 Each `land` entry names a landing settings file beside the check's settings file. The landing command is the repository's
 landing task when it exists, or its TypeScript source when the repository holds that file; a check hands it the landing
 settings file's absolute path. Its combined output is written to a log named after the landing settings file, masked, and
 the lines naming an exit, a verdict or an error are printed under the `== <entry>` heading.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  resolve,
} from 'node:path';

import { LOG_FILE_MODE, } from './mvm-guest-bounds.ts';
import {
  type GateCommandOutcome,
  runGateCommand,
} from './native-gate-run.ts';
import { landingSummaryOf, } from './native-rented-branch-lines.ts';
import {
  type BranchEnvironment,
  isAFileAt,
} from './native-rented-branch-worktree.ts';
import { maskMachineText, } from './native-rented-branch-mask.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';

/**
 The repository task that lands one finished branch, which the check runs when the repository holds no direct source file.
 */
export const LANDING_TASK = '//package/pi-shared/subagent-driver:land-a-finished-branch-onto-main-one-at-a-time';

/**
 The candidate source files of the landing command, under the repository root, in the order the check looks for them.
 */
const LANDING_SOURCE_CANDIDATES: readonly string[] = [
  'package/pi-shared/subagent-driver/src/land-a-finished-branch-onto-main-one-at-a-time.ts',
  'package/pi-shared/subagent-driver/bin/land-a-finished-branch-onto-main-one-at-a-time.ts',
];

/**
 How long one landing command may run before its bound stops it, in milliseconds.
 */
export const LANDING_DEADLINE_MS: number = 10_800_000;

/**
 The runner a landing call uses, which a test replaces with its fixture.
 */
export type LandingCommandRunner = (request: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: BranchEnvironment;
},) => Promise<GateCommandOutcome>;

/**
 The words that start the landing command in one repository.

 A TypeScript source at one of the candidate paths runs under this Node; otherwise the package task runs through mise,
 with `--` before the landing settings file the check appends.

 @param repositoryRoot - the main checkout whose landing command is chosen

 @returns the command words before the landing settings file's path

 @example
 ```ts
 const words = await landingCommandWordsOf({ repositoryRoot: '/repo', });
 ```
 */
export async function landingCommandWordsOf({
  repositoryRoot,
}: {
  readonly repositoryRoot: string;
},): Promise<readonly string[]> {
  /* oxlint-disable eslint/no-await-in-loop -- the candidate source files are checked in their order, one after the other */
  for (const candidate of LANDING_SOURCE_CANDIDATES) {
    /**
     The candidate file's whole path.
     */
    const path = resolve(
      repositoryRoot,
      candidate,
    );
    if (await isAFileAt({ path, },)) {
      return [
        process.execPath,
        path,
      ];
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return [
    'mise',
    'run',
    LANDING_TASK,
    '--',
  ];
}

/**
 The log path beside a landing settings file: its name with `.json` replaced by `.log`.

 @param landSettingsPath - the landing settings file's absolute path

 @returns the log file's absolute path

 @example
 ```ts
 landingLogPathOf({ landSettingsPath: '/tmp/land-issue.json', }); // '/tmp/land-issue.log'
 ```
 */
export function landingLogPathOf({ landSettingsPath, }: { readonly landSettingsPath: string; },): string {
  if (landSettingsPath.endsWith('.json',)) {
    /**
     The landing settings file's path without its `.json` ending.
     */
    const stem = landSettingsPath.slice(
      0,
      -'.json'.length,
    );
    return `${stem}.log`;
  }
  return `${landSettingsPath}.log`;
}

/**
 Run one landing command through the gate's bounded runner.

 @param program - the program to run

 @param args - its arguments

 @param cwd - the folder it runs in

 @param environment - the environment it runs with

 @returns its status and both streams
 */
async function runLandingCommand({
  program,
  args,
  cwd,
  environment,
}: {
  readonly program: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: BranchEnvironment;
},): Promise<GateCommandOutcome> {
  return await runGateCommand({
    program,
    args,
    deadlineMilliseconds: LANDING_DEADLINE_MS,
    environment,
    workingDirectory: cwd,
  },);
}

/**
 Hand each green branch to the landing command, write each landing log and print its summary.

 @param landEntries - the landing settings files, as the check's settings spell them

 @param settingsDirectory - the folder the check's settings file stands in, which relative entries resolve against

 @param repositoryRoot - the main checkout the landing command runs in

 @param landingCommand - the landing command's words, before the settings path

 @param environment - the environment the landing command runs with

 @param letters - the lint machine's two letters, masked out of the log and summary

 @param testLetters - the test machine's two letters, masked out of the log and summary

 @param print - where the heading and summary go

 @param runCommand - how one landing command is started, which a test replaces

 @returns each landing command's exit status, in the order the settings named them

 @example
 ```ts
 const statuses = await runLandingCalls({ landEntries: ['land.json',], settingsDirectory: '/tmp', repositoryRoot: '/repo', landingCommand: ['mise', 'run', LANDING_TASK, '--',], environment: process.env, letters: 'ab', testLetters: 'cd', print: console.log, });
 ```
 */
export async function runLandingCalls({
  landEntries,
  settingsDirectory,
  repositoryRoot,
  landingCommand,
  environment,
  letters,
  testLetters,
  print,
  runCommand = runLandingCommand,
}: {
  readonly landEntries: readonly string[];
  readonly settingsDirectory: string;
  readonly repositoryRoot: string;
  readonly landingCommand: readonly string[];
  readonly environment: BranchEnvironment;
  readonly letters: string;
  readonly testLetters: string;
  readonly print: (line: string,) => void;
  readonly runCommand?: LandingCommandRunner;
},): Promise<readonly number[]> {
  /**
   Every landing command's status, in the order they ran.
   */
  const statuses: number[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the landing settings files run one at a time, as the scratch script ran them, so each log is written before the next starts */
  for (const entry of landEntries) {
    /**
     The landing settings file's absolute path.
     */
    const landSettingsPath = resolve(
      settingsDirectory,
      entry,
    );
    /**
     The one program and the words after it.
     */
    const [program = '', ...rest] = landingCommand;
    if (program.length === 0)
      throw new RentedMachineError('the landing command names no program',);
    /**
     What the landing command answered.
     */
    const outcome = await runCommand({
      program,
      args: [
        ...rest,
        landSettingsPath,
      ],
      cwd: repositoryRoot,
      environment,
    },);
    /**
     The combined output, masked as every log of this check is.
     */
    const text = maskMachineText({
      text: `${outcome.stdout}${outcome.stderr}`,
      letters,
      testLetters,
    },);
    /**
     The log path beside the landing settings file.
     */
    const logPath = landingLogPathOf({ landSettingsPath, },);
    await mkdir(
      dirname(logPath,),
      { recursive: true, },
    );
    await writeFile(
      logPath,
      text,
      { mode: LOG_FILE_MODE, },
    );
    print(`== ${entry}`,);
    print(landingSummaryOf({ text, },),);
    statuses.push(outcome.status,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return statuses;
}
