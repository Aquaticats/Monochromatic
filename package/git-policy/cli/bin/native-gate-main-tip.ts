#!/usr/bin/env node
/**
 Move the release gate's worktree to the tip of `main`, start a gate there and start the package's TypeScript checks
 beside it.

 This is what `native:gate:main-tip` runs, and it is the order a wrapper release is gated in: the worktree is detached at
 the commit `main` points at now, then a gate is started on it with a label that names that commit, so the log says what
 it tested even after `main` moved on. Since the owner's answer of 2026-11-30 the same command starts the three TypeScript
 checks on that worktree, in capped scopes of their own beside the gate
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "Where the
 wrapper package's TypeScript checks start"), and `native:gate:verdict` prints their answers with the gate's.

 A worktree holding uncommitted work is not moved: the status is printed and the command exits with a status of its own,
 because a coordinator's copy of the main checkout is never another session's to throw away (`AGENTS.md`, rule `EC1`).
 */
import { homedir } from 'node:os';

import {
  gateCapsFromOptions,
  gateCapsOptionNames,
  gateOptions,
} from './native-gate-arguments.ts';
import { NativeGateError } from './native-gate-error.ts';
import {
  gateRefusalExitCode,
  printLine,
  runGateMain,
} from './native-gate-main.ts';
import {
  gateLogDirectoryOf,
  gateRepositoryOf,
  gateWorktreeNameOf,
  gateWorktreePath,
  gitDeadlineMilliseconds,
  gitProgram,
  promptlessGitSettings,
} from './native-gate-paths.ts';
import { startChecksBesideGate } from './native-gate-checks-start.ts';
import { runGateCommandOrThrow } from './native-gate-run.ts';
import {
  type StartedGate,
  startGateUnit
} from './native-gate-start.ts';
import { gateLabelOnMainTip } from './native-gate-unit-name.ts';

/**
 Option that names the checkout the gate worktree belongs to.
 */
const repositoryOption = '--repository';

/**
 Option that names the worktree the gate runs in.
 */
const worktreeOption = '--worktree';

/**
 Option that names the folder the gate's log is written to.
 */
const logDirectoryOption = '--log-directory';

/**
 Characters of `git rev-parse --short=<digits>` the label and the printed line name, so a log names a commit a person can
 find and no more.
 */
const shortShaDigits = 10;

/**
 Exit status of a worktree that holds uncommitted work and was therefore not moved.
 */
export const worktreeNotCleanExitCode = 2;

/**
 Characters of the worktree status a refusal prints, which is the status of a tree that could not be moved.
 */
const printedStatusCharacters = 800;

/**
 How the command is called, printed by every refusal that reads the command line.
 */
const usage = 'usage: native:gate:main-tip [--repository <path>] [--worktree <name>] [--log-directory <path>] [--unit-cpu-quota <value>] [--unit-memory-max <value>] [--unit-tasks-max <count>] [--unit-io-weight <weight>] [--container-pids-limit <count>]';

/**
 What starting a gate answered: the gate a start queued, or that the start was refused.

 The two are a union rather than a nullish gate, so the code that starts the checks beside it cannot read a refused
 start as a queued one.
 */
type GateStart =
  | {
    /**
     Marks a gate the start queued.
     */
    readonly kind: 'started';
    /**
     The gate's unit, its log and its worktree.
     */
    readonly gate: StartedGate;
  }
    | {
    /**
     Marks a start the manager refused.
     */
      readonly kind: 'refused';
    };

/**
 Starts one gate and reports a refusal in this command's own words.

 @param start - the start to make, which answers the gate it queued

 @returns the gate a start queued, or that the manager refused it

 @example
 ```ts
 await startGateOrReport({ start: async () => await startGateUnit({ ...fields, print: printLine }) });
 ```
 */
async function startGateOrReport({
  start,
}: {
  readonly start: () => Promise<StartedGate>;
},): Promise<GateStart> {
  try {
    return {
      kind: 'started',
      gate: await start(),
    };
  }
  catch (error) {
    if (!(error instanceof NativeGateError))
      throw error;
    console.error(error.message);
    return { kind: 'refused', };
  }
}

/**
 Starts the checks beside a gate and reports a refusal in this command's own words.

 @param start - the start to make

 @returns whether the manager queued the start

 @example
 ```ts
 await startOrReport({ start: async () => await startChecksBesideGate({ ...fields, print: printLine }) });
 ```
 */
async function startOrReport({
  start,
}: {
  readonly start: () => Promise<unknown>;
},): Promise<boolean> {
  try {
    await start();
    return true;
  }
  catch (error) {
    if (!(error instanceof NativeGateError))
      throw error;
    console.error(error.message);
    return false;
  }
}

/**
 Move the gate worktree to the tip of `main`, then start a gate there and the package's checks beside it.

 @returns zero once a gate is queued at `main`'s tip with its checks started even so,
   {@link worktreeNotCleanExitCode} when the worktree was not moved,
   and {@link gateRefusalExitCode} when the gate or the checks beside it could not be started

 @throws NativeGateError when the command line, git or the caps cannot move the worktree or start the gate

 @example
 ```ts
 process.exitCode = await runGateMain({ main });
 ```
 */
async function main(): Promise<number> {
  /**
   The command line, whose options all take a value and which takes no positionals.
   */
  const options = gateOptions({
    argv: process.argv
      .slice(2),
    knownOptions: [
      repositoryOption,
      worktreeOption,
      logDirectoryOption,
      ...gateCapsOptionNames,
    ],
  });
  if (options.positionals
    .length
    > 0)
    throw new NativeGateError(`native:gate:main-tip takes no positional arguments, and "${options.positionals
      .join(' ')}" is one. ${usage}`);
  /**
   The checkout the command line named, which wins over the environment.
   */
  const namedRepository = options.values
    .get(repositoryOption);
  /**
   The log folder the command line named, which wins over the environment.
   */
  const namedLogDirectory = options.values
    .get(logDirectoryOption);
  /**
   The checkout the gate worktree belongs to, and the worktree itself.
   */
  const repository = await gateRepositoryOf({
    environment: process.env,
    ...(namedRepository === undefined ? {} : { named: namedRepository, }),
  });
  /**
   The worktree the gate runs in, which the option, the environment or the recorded default names.
   */
  const worktree = options.values
    .get(worktreeOption)
    ?? gateWorktreeNameOf({ environment: process.env, });
  /**
   The worktree's absolute path, which the git steps and the unit all name.
   */
  const worktreePath = gateWorktreePath({
    repository,
    worktree,
  });
  /**
   The environment git runs with, which asks for no password.
   */
  const gitEnvironment = {
    ...process.env,
    ...promptlessGitSettings,
  };
  /**
   The commit `main` points at.
   */
  const sha = (await runGateCommandOrThrow({
    program: gitProgram,
    args: [
      '-C',
      repository,
      'rev-parse',
      `--short=${String(shortShaDigits)}`,
      'main',
    ],
    deadlineMilliseconds: gitDeadlineMilliseconds,
    environment: gitEnvironment,
  })).stdout
    .trim();
  /**
   What the gate worktree holds that its commit does not, which stops the move.
   */
  const status = (await runGateCommandOrThrow({
    program: gitProgram,
    args: [
      '-C',
      worktreePath,
      'status',
      '--short',
    ],
    deadlineMilliseconds: gitDeadlineMilliseconds,
    environment: gitEnvironment,
  })).stdout;
  if (status.trim() !== '') {
    console.log(`the gate worktree is not clean, so it was not moved:\n${status.slice(
      0,
      printedStatusCharacters
    )}`);
    return worktreeNotCleanExitCode;
  }
  await runGateCommandOrThrow({
    program: gitProgram,
    args: [
      '-C',
      worktreePath,
      'checkout',
      '--quiet',
      '--detach',
      sha,
    ],
    deadlineMilliseconds: gitDeadlineMilliseconds,
    environment: gitEnvironment,
  });
  console.log(`gate worktree at ${sha}`);
  /**
   The folder the gate's log is written to, which the checks' answers and their log are placed beside.
   */
  const logDirectory = gateLogDirectoryOf({
    environment: process.env,
    home: homedir(),
    ...(namedLogDirectory === undefined ? {} : { named: namedLogDirectory, }),
  });
  /**
   What starting the gate answered.
   */
  const gateStart = await startGateOrReport({
    start: async function start() {
      return await startGateUnit({
        repository,
        worktree,
        label: gateLabelOnMainTip({
          worktree,
          sha,
        }),
        logDirectory,
        caps: gateCapsFromOptions({ options, }),
        moment: new Date(),
        print: printLine,
      });
    },
  });
  /**
   Whether the checks beside the gate were started.
   */
  const checksStarted = (gateStart.kind === 'refused')
    // No gate, no checks beside it: the checks exist because a batch's gate does, and a refused start leaves nothing for
    // them to be read against.
    ? false
    : await startOrReport({
      start: async function start() {
        return await startChecksBesideGate({
          gateUnit: gateStart.gate
            .unit,
          gateLog: gateStart.gate
            .log,
          commit: sha,
          worktreePath: gateStart.gate
            .worktree,
          print: printLine,
        });
      },
    });
  console.log(`launch status ${String(gateStart.kind === 'started' ? 0 : gateRefusalExitCode)}`);
  console.log(`checks status ${String(checksStarted ? 0 : gateRefusalExitCode)}`);
  return ((gateStart.kind === 'started') && checksStarted) ? 0 : gateRefusalExitCode;
}

if (import.meta.main)
  process.exitCode = await runGateMain({ main, });
