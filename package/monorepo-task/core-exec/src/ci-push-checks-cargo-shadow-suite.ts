#!/usr/bin/env node

/**
 Runs the cargo-shadow Rust test suite inside a transient service of the runner's user manager.

 A workflow step runs outside the account's delegated subtree, so moving a member from the step's control group into a
 scope the suite makes crosses a parent owned by root. A transient service of the user manager runs under the same
 account-owned `app.slice` as the scope the test makes, so their nearest common parent belongs to the account. The step
 prints `/proc/self/cgroup` of itself and of a probe transient service, and the owner of each common parent's
 `cgroup.procs`, so the runner log shows both states.

 The suite keeps its exact output, exit status, working directory, streams and environment. The user service inherits
 the user manager's environment rather than this process's, so the variables the suite's `test.push-check` target names
 are passed by name with `--setenv=`. When the step receives a termination signal, the service is killed before the
 wrapper ends with the shell's signal status, so no service outlives a cancelled or timed-out step. Where the machine
 cannot start a transient user service, the suite runs directly as it did before.

 Imports only `node:` modules and sibling files that do, because the job runs this with the runner's Node before any
 workspace dependency is installed.

 @example
 ```bash
 node package/monorepo-task/core-exec/src/ci-push-checks-cargo-shadow-suite.ts
 ```
 */

import {
  type ChildProcess,
  spawn,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  constants as osConstants,
} from 'node:os';

import {
  APP_SLICE_NAME,
  cgroupV2PathOf,
  CGROUP_MEMBERSHIP_PATH,
  printCgroupProof,
  selfCgroupPath,
} from './ci-push-checks-cargo-shadow-suite-cgroup-proof.ts';
import {
  runProgram,
  runStep,
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region Constants

/**
 The program that prints its own `/proc/self/cgroup` inside a probe transient service.
 */
const PROBE_PROGRAM = "process.stdout.write(require('node:fs').readFileSync('/proc/self/cgroup', 'utf8'))";

/**
 The suite command the workflow step ran directly before this wrapper.
 */
const SUITE_COMMAND: readonly string[] = [
  'pants',
  '--no-pantsd',
  'export-codegen',
  '//package/cargo-shadow/cli:test.push-check',
];

/**
 Names of the variables the suite's `test.push-check` target takes from the invoking process,
 as its `extra_env_vars` declares them. `CARGO_SHADOW_PUSH_CHECK=1` is set by that target itself and is not copied.
 */
const SUITE_ENVIRONMENT_NAMES: readonly string[] = [
  'PATH',
  'HOME',
  'CARGO_HOME',
  'RUSTUP_HOME',
  'XDG_RUNTIME_DIR',
  'DBUS_SESSION_BUS_ADDRESS',
];

/**
 Signals on which the step must end the service before it ends itself.
 */
const STOPPED_SIGNALS: readonly NodeJS.Signals[] = [
  'SIGINT',
  'SIGTERM',
  'SIGHUP',
];

/**
 Shell status base for a process ended by a signal: 128 plus the signal number.
 */
const SIGNAL_EXIT_BASE = 128;

/**
 Shell status for a program that could not be started.
 */
const COMMAND_NOT_FOUND_STATUS = 127;

//endregion Constants

//region Naming units and building arguments

/**
 Builds a unique transient unit name with no `.service` suffix.

 @param kind - short word saying which unit the name is for

 @returns the unit name

 @example
 ```ts
 unitNameOf({ kind: 'probe' });
 ```
 */
function unitNameOf({ kind, }: { readonly kind: string; },): string {
  return `cargo-shadow-suite-${kind}-${String(process.pid,)}-${String(Date.now(),)}`;
}

/**
 Builds the `--setenv=NAME=VALUE` words for the variables the suite's target names that this process holds.

 @param environment - this process's environment

 @returns one word per defined variable, in a fixed order, so no other variable reaches the service

 @example
 ```ts
 environmentWordsOf({ environment: { PATH: '/usr/bin', }, });
 ```
 */
function environmentWordsOf(
  { environment, }: { readonly environment: Readonly<NodeJS.ProcessEnv>; },
): readonly string[] {
  /**
   Words collected so far.
   */
  const words: string[] = [];
  for (const name of SUITE_ENVIRONMENT_NAMES) {
    /**
     Value this process holds for the name, or undefined when it is not set.
     */
    const value = environment[name];
    if (value === undefined)
      continue;
    words.push(`--setenv=${name}=${value}`,);
  }
  return words;
}

/**
 Builds the words `systemd-run` takes to start a waiting transient service of the user manager in `app.slice`.

 @param unit - unit name without `.service`

 @param workingDirectory - directory the service starts in

 @param environment - environment whose named suite variables are copied

 @param command - program and arguments the service runs

 @returns the arguments after `systemd-run`

 @example
 ```ts
 transientUnitArguments({ unit: 'probe', workingDirectory: '/r', environment: {}, command: ['true',], });
 ```
 */
function transientUnitArguments({
  unit,
  workingDirectory,
  environment,
  command,
}: {
  readonly unit: string;
  readonly workingDirectory: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly command: readonly string[];
},): readonly string[] {
  return [
    '--user',
    `--unit=${unit}`,
    `--slice=${APP_SLICE_NAME}`,
    '--wait',
    '--pipe',
    '--collect',
    '--quiet',
    '--expand-environment=no',
    `--working-directory=${workingDirectory}`,
    ...environmentWordsOf({ environment, },),
    '--',
    ...command,
  ];
}

//endregion Naming units and building arguments

//region Running the suite

/**
 Starts a probe transient service and reads the cgroup path it prints.

 @returns the probe's cgroup path, or why the probe could not answer

 @example
 ```ts
 const probe = await probeTransientService();
 ```
 */
async function probeTransientService(): Promise<
  | { readonly cgroupPath: string }
    | { readonly failure: string }
  > {
  /**
   The probe unit's name, unique to this step.
   */
  const unit = unitNameOf({ kind: 'probe', },);
  /**
   What the probe run left.
   */
  const ran = await runProgram({
    file: 'systemd-run',
    args: transientUnitArguments({
      unit,
      workingDirectory: process.cwd(),
      environment: process.env,
      command: [
        process.execPath,
        '-e',
        PROBE_PROGRAM,
      ],
    },),
    cwd: process.cwd(),
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if (ran.status !== 0) {
    /**
     The stream that holds the manager's or wrapper's complaint.
     */
    const trimmedStderr = ran.stderr
      .trim();
    /**
     The stream that holds the manager's or wrapper's complaint.
     */
    const complaintSource = trimmedStderr === '' ? ran.stdout : ran.stderr;
    /**
     The manager's or wrapper's words after trimming.
     */
    const complaint = complaintSource.trim();
    return {
      failure: `systemd-run exited ${String(ran.status,)}${complaint === '' ? '' : `: ${complaint}`}`,
    };
  }
  /**
   The cgroup path the probe printed.
   */
  const reading = cgroupV2PathOf({ text: ran.stdout, },);
  if ('absent' in reading) {
    /**
     What the probe printed, trimmed, for the refusal.
     */
    const printed = ran.stdout
      .trim();
    return {
      failure: `the probe printed no cgroup v2 line (${JSON.stringify(printed,)})`,
    };
  }
  return { cgroupPath: reading.path, };
}

/**
 Tells whether a close event's value names a signal of this system.

 @param value - the close event's second value

 @returns whether the value is a known signal name
 */
function isNodeSignal(value: unknown,): value is NodeJS.Signals {
  if ((typeof value) !== 'string')
    return false;
  return Object.hasOwn(
    osConstants.signals,
    value,
  );
}

/**
 Waits for one child and answers its shell status, or 127 when it could not start.

 @param child - the running child

 @returns its exit status, or 128 plus the signal number when a signal ended it

 @example
 ```ts
 await exitStatusOf({ child });
 ```
 */
async function exitStatusOf({ child, }: { readonly child: ChildProcess; },): Promise<number> {
  try {
    /**
     The close event's exit code and signal name.
     */
    const closed: readonly unknown[] = await once(
      child,
      'close',
    );
    /**
     The close event's exit code and signal name.
     */
    const [code, closedSignal,] = closed;
    if ((typeof code) === 'number')
      return code;
    /**
     The signal name from the event, or SIGTERM when the event names none.
     */
    const signal = isNodeSignal(closedSignal,) ? closedSignal : 'SIGTERM';
    return SIGNAL_EXIT_BASE + osConstants.signals[signal];
  }
  catch (error) {
    sayOnStandardError(`cargo-shadow suite: the program could not be started: ${String(error,)}`,);
    return COMMAND_NOT_FOUND_STATUS;
  }
}

/**
 Kills every process of one transient service unit, naming a manager refusal on standard error.

 @param unit - unit name without `.service`

 @example
 ```ts
 endTransientService({ unit: 'cargo-shadow-suite-run-1-2' });
 ```
 */
async function endTransientService({ unit, }: { readonly unit: string; },): Promise<void> {
  /**
   The full service unit name.
   */
  const service = `${unit}.service`;
  /**
   What the manager's kill command answered.
   */
  const answer = await runProgram({
    file: 'systemctl',
    args: [
      '--user',
      '--no-ask-password',
      'kill',
      '--kill-whom=all',
      '--signal=SIGKILL',
      service,
    ],
    cwd: process.cwd(),
    captureStdout: true,
    captureStderr: true,
    reportStartFailure: false,
  },);
  if (answer.status === 0)
    return;
  /**
   The manager's stderr words after trimming.
   */
  const trimmedStderr = answer.stderr
    .trim();
  /**
   The manager's own words about the refusal, or its exit status.
   */
  const detail = trimmedStderr === '' ? `status ${String(answer.status,)}` : trimmedStderr;
  sayOnStandardError(`cargo-shadow suite: ${service} could not be killed when the step ended (${detail})`,);
}

/**
 Runs the suite, directly or in a transient user service, forwarding a termination signal to it.

 @param unit - transient service unit name without `.service`, or undefined for a direct start

 @returns the status the suite ended with, or 128 plus the signal number when the step was signalled

 @example
 ```ts
 await runSuite({ unit: 'cargo-shadow-suite-run-1-2' });
 ```
 */
async function runSuite({ unit, }: { readonly unit?: string; },): Promise<number> {
  /**
   Program and arguments to start: the wrapper's service start or the suite command itself.
   */
  const words = unit === undefined
    ? SUITE_COMMAND
    : [
      'systemd-run',
      ...transientUnitArguments({
        unit,
        workingDirectory: process.cwd(),
        environment: process.env,
        command: SUITE_COMMAND,
      },),
    ];
  /**
   The started child.
   */
  const child = spawn(
    words[0] ?? '',
    words.slice(1,),
    {
      cwd: process.cwd(),
      stdio: 'inherit',
    },
  );
  /**
   The state of the step's end: the signal it received and the service cleanup it started.
   */
  const stopping: {
    signal?: NodeJS.Signals;
    serviceEnded?: Promise<void>;
  } = {};
  /**
   Ends the service and the child when the step is told to stop.

   @param signal - the signal the step received
   */
  function onSignal(signal: NodeJS.Signals,): void {
    if (stopping.signal !== undefined)
      return;
    stopping.signal = signal;
    if (unit !== undefined)
      stopping.serviceEnded = endTransientService({ unit, },);
    child.kill('SIGTERM',);
  }
  for (const signal of STOPPED_SIGNALS) {
    process.on(
      signal,
      onSignal,
    );
  }
  /**
   How the child ended.
   */
  const status = await exitStatusOf({ child, },);
  for (const signal of STOPPED_SIGNALS) {
    process.off(
      signal,
      onSignal,
    );
  }
  /**
   The cleanup the signal started, and the signal the step received.
   */
  const {
    serviceEnded,
    signal: receivedSignal,
  } = stopping;
  if (serviceEnded !== undefined)
    await serviceEnded;
  if (receivedSignal !== undefined)
    return SIGNAL_EXIT_BASE + osConstants.signals[receivedSignal];
  return status;
}

//endregion Running the suite

//region The whole step

/**
 Starts the suite in a transient user service where the manager answers, and directly where it cannot.

 @returns the suite's exit status, or the shell status of the signal that ended the step

 @example
 ```ts
 process.exitCode = await runCargoShadowSuite();
 ```
 */
async function runCargoShadowSuite(): Promise<number> {
  /**
   The workflow step's own cgroup path.
   */
  const stepReading = await selfCgroupPath();
  /**
   What the probe transient service answered.
   */
  const probe = await probeTransientService();
  if ('failure' in probe) {
    sayOnStandardError(`cargo-shadow suite: a transient user service could not be started (${probe.failure}), so the suite runs directly as before`,);
    return await runSuite({},);
  }
  if ('absent' in stepReading) {
    say(`cargo-shadow suite: the probe transient service's ${CGROUP_MEMBERSHIP_PATH} line is 0::${probe.cgroupPath}`,);
  }
  else {
    await printCgroupProof({
      stepPath: stepReading.path,
      probePath: probe.cgroupPath,
    },);
  }
  return await runSuite({ unit: unitNameOf({ kind: 'run', },), },);
}

await runStep(async function runStepProgram(): Promise<void> {
  process.exitCode = await runCargoShadowSuite();
},);

//endregion The whole step
