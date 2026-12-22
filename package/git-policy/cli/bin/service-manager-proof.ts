#!/usr/bin/env node
/**
 What:
  The proof that a Git command never makes the user service manager of an account do work whose cost grows with the units it
  holds, and that the desktop session's own service survives everything a commit does.

 Why:
  On 2026-11-12T01:24:54-05:00 the desktop session ended because one commit asked the shared user manager for a reload: the
  manager re-read every unit it held for 139,770 ms, a reply to the window manager's unit expired while it did, and the
  manager read the expiry as a lost bus name and stopped the window manager with the whole session
  (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).

 How the proof works:
  One machine runs, a container whose system manager is its init, with a private session bus, a `systemd --user`, thousands
  of transient units so a reload of it costs what a reload of a loaded host costs, and an unrelated `Type=dbus` service bound
  to a target as the session's own units are (`service-manager-machine.ts`, `service-manager-desktop.ts`). The release the
  account installed from `main` provisions it first, which is the migration, and the fixture then writes the service unit
  text of an earlier release, `0.6.1-alpha.14`, which no release under test has met
  (`service-manager-scenario.ts`). With the desktop stand-in up, the fixture itself asks the manager for one manager-wide
  reload and requires that the stand-in and its target end; it starts them again and only then measures the steps of the
  release built from this worktree, counting the manager's reloads after the planted one.

  No original code runs in it. The reload that ended the session on 2026-11-12 is planted by the fixture, so the issue's
  "positive failure control for the original behavior" is met by that planting and not by a release, and the printed step
  says in words that the fixture planted it.

 Usage:
  `node bin/service-manager-proof.ts --image <tag> --main-wrapper <path> [--units <count>] [--probe-deadline <value>]`

  `--main-wrapper` names the executable of the release the account has installed from `main`, which provisions the
  machine first. The release under test is this worktree's build at `target/debug/monochromatic-git-policy-cli`, or the
  program `GPC_CANDIDATE_WRAPPER` names where a run built it elsewhere.
 */
import { resolve, } from 'node:path';

import { NativeVerificationError, } from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';
import { reloadDuration, } from './service-manager-desktop.ts';
import {
  isTransportFailure,
  removeKeptMachines,
  startMachine,
} from './service-manager-machine.ts';
import {
  type ArmReport,
  newArm,
} from './service-manager-scenario.ts';

/**
 The deadline the unrelated desktop service is given for its own start, as the incident's fixture gave one.
 A reload holds the manager's event loop past it, which is what makes the manager read a queued answer as a lost bus name.
 */
const defaultProbeDeadline = '250ms';

/**
 How many transient units the manager holds before the steps begin.

 What it has to buy: a manager-wide reload longer than the stand-in's start deadline, so the planted reload ends the
 stand-in on every run and not on some.

 Measured on this round's rented machine on 2026-12-03, in the gate's own container: at 1,550 units one planted reload
 ended the stand-in and another run's did not, so that count is not the reliable one; at 4,000 units the manager held
 4,050, the planted reload took 1,294 ms against the stand-in's 250 ms deadline, and the stand-in ended. The older table in
 `doc/planning/git-wrapper-reload-remedy.md` puts 1,059 units at 346 to 358 ms and 2,059 at 610 to 646 ms, which is the
 same trade one machine at a time.
 */
const defaultUnitCount = 4_000;

/**
 The arguments one option takes: its own name and the value after it.
 */
const argumentsPerOption = 2;

/**
 Options of this run.
 */
type Options = {
  /**
   The gate's image, which carries systemd, Git and dbus.
   */
  readonly image: string;
  /**
   The executable of the release the account installed from `main`, which provisions the machine first.
   */
  readonly installedWrapper: string;
  /**
   How many transient units the machine holds.
   */
  readonly units: number;
  /**
   How long the desktop stand-in's own start may take.
   */
  readonly probeDeadline: string;
};

/**
 Reads the options this run was given.

 @param argv - the arguments after the program's name

 @returns the image, the installed release's wrapper, the unit count and the probe deadline

 @example
 ```ts
 options({ argv: ['--image', 'localhost/x', '--main-wrapper', '/opt/git'] });
 ```
 */
function options({ argv, }: { readonly argv: readonly string[]; }): Options {
  /**
   The options as given, the last one winning, which is how a person's later value replaces a default.
   */
  const given = new Map<string, string>();
  for (let index = 0; index < argv.length; index += argumentsPerOption) {
    /**
     The option's name and its value.
     */
    const [name = '', value = ''] = argv.slice(
      index,
      index + argumentsPerOption,
    );
    given.set(
      name,
      value,
    );
  }
  /**
   The gate's image, which the caller always names.
   */
  const image = given.get('--image',);
  /**
   The release installed from `main`, which provisions the machine first.
   */
  const installedWrapper = given.get('--main-wrapper',);
  if ((image === undefined) || (installedWrapper === undefined)) {
    throw new NativeVerificationError('Usage: node bin/service-manager-proof.ts --image <tag> --main-wrapper <path> [--units <count>] [--probe-deadline <value>]');
  }
  return {
    image,
    installedWrapper,
    units: Number(given.get('--units',) ?? defaultUnitCount,),
    probeDeadline: given.get('--probe-deadline',) ?? defaultProbeDeadline,
  };
}

/**
 What:
  Runs the arm: its machine, the installed release that provisions it, the release under test, and the reading of what its
  manager was asked for.

 Why:
  The container is removed by `await using` whatever the steps found, so a failing proof leaves no manager holding thousands
  of units on this host.

 @param name - the arm's name

 @param image - the gate's image

 @param wrapper - the executable of the release under test, at both of its release paths

 @param installed - the executable of the release installed from `main`, which provisions the machine

 @param probeDeadline - how long the desktop stand-in's own start may take

 @param units - how many transient units the machine holds

 @returns this arm's report

 @example
 ```ts
 await runArm({ name: 'this worktree', image, wrapper: '/tmp/git', installed: '/tmp/main-git', probeDeadline: '200ms', units: 4000 });
 ```
 */
async function runArm({
  name,
  image,
  wrapper,
  installed,
  probeDeadline,
  units,
}: {
  readonly name: string;
  readonly image: string;
  readonly wrapper: string;
  readonly installed: string;
  readonly probeDeadline: string;
  readonly units: number;
}): Promise<ArmReport> {
  /**
   The machine this arm runs on, removed when this function returns or throws.
   */
  await using running = await startMachine({
    image,
    units,
  });
  /**
   The arm this machine belongs to.
   */
  const arm = newArm({
    machine: running.machine,
    name,
  });
  await arm.prepare({
    wrapper,
    installed,
  });
  return arm.run({ probeDeadline, });
}

/**
 What:
  Runs the arm, and starts it again on a fresh machine when the container runtime itself failed.

 Why:
  Podman on a loaded host answers a session in a container holding thousands of units with a timeout, or loses the container
  it just made, and a proof that reported that would report the host instead of the wrapper. The steps are only ever run on
  a machine that was made for them, so a retry repeats no step the wrapper performed.

 @param attempt - how many times this arm has been started

 @param attempts - how many times it may be started

 @param name - the arm's name

 @param image - the gate's image

 @param wrapper - the executable of the release under test

 @param installed - the executable of the release installed from `main`

 @param probeDeadline - how long the desktop stand-in's own start may take

 @param units - how many transient units the machine holds

 @returns this arm's report

 @example
 ```ts
 await runArmAgain({ attempt: 0, attempts: 3, name: 'this worktree', image, wrapper, installed, probeDeadline, units });
 ```
 */
async function runArmAgain({
  attempt,
  attempts,
  name,
  image,
  wrapper,
  installed,
  probeDeadline,
  units,
}: {
  readonly attempt: number;
  readonly attempts: number;
  readonly name: string;
  readonly image: string;
  readonly wrapper: string;
  readonly installed: string;
  readonly probeDeadline: string;
  readonly units: number;
}): Promise<ArmReport> {
  try {
    return await runArm({
      name,
      image,
      wrapper,
      installed,
      probeDeadline,
      units,
    });
  } catch (error) {
    if ((!(error instanceof NativeVerificationError)) || (!isTransportFailure({ message: error.message, }))) throw error;
    if ((attempt + 1) >= attempts) throw error;
    console.error(`arm ${name}: the container runtime failed, so this arm starts again on a fresh machine (${String(attempt + 1)} of ${String(attempts - 1)})`);
    return runArmAgain({
      attempt: attempt + 1,
      attempts,
      name,
      image,
      wrapper,
      installed,
      probeDeadline,
      units,
    });
  }
}

/**
 What:
  Prints the arm's report, one line per step and one per reload.

 Why:
  A run that fails still says what the arm saw, which is what a reader needs to tell a fixture that proves nothing from one
  that proves the defect gone.

 @param report - the arm's report

 @example
 ```ts
 printReport({ report });
 ```
 */
function printReport({ report, }: { readonly report: ArmReport; }): void {
  console.log(`\narm ${report.name}:`);
  for (const step of report.steps) console.log(`  ${step}`);
  for (const line of report.reloads) console.log(`  ${reloadDuration({ line, })}`);
  console.log(`  commits that did not land: ${report.failures
    .length
    === 0 ? 'none' : report.failures
      .join('; ')}`);
  console.log(`  the desktop stand-in ended: ${report.deaths
    .length
    === 0 ? 'never' : report.deaths
      .join('; ')}`);
}

/**
 What:
  Runs the arm and judges it.

 Why:
  The fixture's own planted reload has to end the desktop stand-in, or the release's `0 time(s)` after it proves nothing
  about this machine's manager; and the release under test has to keep the stand-in and ask for no manager-wide read at all.

 @throws NativeVerificationError when either judgement fails

 @example
 ```ts
 await main_();
 ```
 */
async function main_(): Promise<void> {
  /**
   How many times one arm is started before a container-runtime failure ends this run.
   */
  const armAttempts = 3;
  /**
   What this run was asked to do.
   */
  const {
    image,
    installedWrapper,
    units,
    probeDeadline,
  } = options({ argv: process.argv
    .slice(2,), });
  /**
   The release built from this worktree, which the task builds before it runs this file.
   */
  const candidate = process.env
    .GPC_CANDIDATE_WRAPPER
    ?? resolve(
      import.meta.dirname,
      '..',
      'target',
      'debug',
      'monochromatic-git-policy-cli',
    );
  // What: Every machine this run started is removed however this function ends.
  // Why:  The container's removal waits for the end of the run, because removing one keeps this host's container storage
  //       busy long enough that a next machine's sessions are refused; a step that throws before the verdict is reached
  //       used to skip the removal, and a container whose init is a system manager then kept a manager holding thousands of
  //       units on this host for as long as nobody noticed it.
  /**
   The removal of this run's container, made when this function ends by `await using`.
   */
  await using removal = {
    async [Symbol.asyncDispose](): Promise<void> {
      await removeKeptMachines();
    },
  };
  /**
   The arm: the release built from this worktree, on a machine the installed release provisioned and the fixture then gave
   `0.6.1-alpha.14`'s unit text.
   */
  const measured = await runArmAgain({
    attempt: 0,
    attempts: armAttempts,
    name: 'this worktree',
    image,
    wrapper: candidate,
    installed: installedWrapper,
    probeDeadline,
    units,
  });
  printReport({ report: measured, });
  console.log(`\nthe release built from this worktree asked for ${String(measured.reloads
    .length)} manager-wide reload(s) after the fixture's own planted reload`);
  /**
   Everything that makes this run stop proving anything.
   */
  const problems: string[] = [];
  if (measured.failures
    .length
    > 0) problems.push(`the release from this worktree failed its own steps: ${measured.failures
      .join('; ')}`);
  if (measured.deaths
    .length
    > 0) problems.push(`the release from this worktree ended the unrelated desktop: ${measured.deaths
      .join('; ')}`);
  if (measured.reloads
    .length
    > 0) problems.push(`the release from this worktree asked the manager to re-read its units ${String(measured.reloads
      .length)} time(s)`);
  /**
   How many times the manager recorded the fixture's own planted reload.
   */
  const { planted, } = measured;
  if (planted.recorded !== 1) problems.push(`the fixture's own planted reload was recorded ${String(planted.recorded)} time(s) by the manager, so this fixture would prove nothing about a manager reading every unit`);
  if (!planted.endedTheDesktop) problems.push('the fixture\'s own planted reload did not end the unrelated desktop, so this fixture does not reproduce the harm');
  if (problems.length > 0) throw new NativeVerificationError(`THE PROOF FAILED: ${problems.join('; ')}`);
  console.log('THE PROOF PASSED: the fixture\'s own planted reload ended the desktop stand-in, the stand-in the fixture started again stayed up, and the release built from this worktree asked the manager for no manager-wide read of its units');
}

await main_();
