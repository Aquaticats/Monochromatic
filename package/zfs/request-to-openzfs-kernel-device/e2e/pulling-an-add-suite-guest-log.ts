// Running one guest's assigned tests or account arm and pulling its nextest log back.

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  asAccount,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  ADD_SUITE_MAIN_MODULE,
} from './the-add-suite-selected-modules.ts';
import {
  host,
} from './host-commands.ts';
import {
  guest,
  guestCapture,
} from './running-a-command-on-the-guest.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  step10Environment,
  step10TestRunOf,
} from './the-step-10-arm-paths.ts';
import {
  ADD_SUITE_NO_PROGRESS_SECONDS,
  ADD_SUITE_TRANSPORT_LIMIT_MS,
  addSuiteFiltersetOf,
} from './the-add-suite-split-across-guests.ts';
import {
  secondsSince,
} from './the-add-suite-step-seconds.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

//region Constants

/**
 Milliseconds one guest log pull may take.
 */
const LOG_PULL_TIMEOUT_MS = 300_000;

/**
 The installed root half path the guest tests replace with a symlink.
 */
const INSTALLED_ROOT_HALF_PATH =
  '/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets';

/**
 The pulled guest log read after host pull.

 @param path - local path of the pulled log

 @returns the pulled log text
 */
async function readPulledLog(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

//endregion Constants

//region Sharing and pulling one log

/**
 Run this guest's assigned tests and pull the guest log back.

 @param guestOptions - options for this guest attempt

 @param filterset - the exact nextest filterset for this guest's share

 @param timings - timing lines the run records

 @returns the guest log text and whether its no-progress bound cut it off

 @example
 ```ts
 await runSuiteShare({ guestOptions, filterset: 'test(=zfs_add_guest::example)', timings: [] });
 ```
 */
export async function runSuiteShare({
  guestOptions,
  filterset,
  assignedNames = [],
  timings,
}: {
  readonly guestOptions: Options;
  readonly filterset: string;
  readonly assignedNames?: readonly string[];
  readonly timings: string[];
}): Promise<{
  readonly text: string;
  readonly cutOff: boolean;
}> {
  /**
   Where this guest's nextest run enters, its environment and its runner.
   */
  const run = step10TestRunOf(guestOptions,);
  /**
   How many times this guest runs its assigned tests.
   */
  const repeats: number = guestOptions.suiteRepeats ?? 1;
  /**
   The round numbers the guest shell loop walks.
   */
  const rounds: string = Array.from({ length: repeats, },)
    .map(function roundOf(
      _unused: unknown,
      index: number,
    ): string {
      return String(index + 1,);
    },)
    .join(' ',);
  /**
   The doctor route tests, which must run before another test replaces the installed root half with a symlink.
   */
  const doctorNames = assignedNames.filter(function isDoctor(name: string,): boolean {
    return name.startsWith('zfs_doctor_route_guest::',);
  },);
  /**
   The tests that stay in the ordinary share when the doctor tests run first.
   */
  const remainingNames = assignedNames.filter(function notDoctor(name: string,): boolean {
    return !name.startsWith('zfs_doctor_route_guest::',);
  },);
  /**
   One nextest run line for a list of assigned names.

   @param names - the assigned nextest test names

   @returns the runner command selecting exactly those names
   */
  function runLineOf(names: readonly string[],): string {
    return `${run.runner} --no-fail-fast --status-level pass --filterset ${shellQuote(addSuiteFiltersetOf(names),)}`;
  }
  /**
   The command the monitor starts, with the doctor tests first when this share holds any.
   */
  const suiteCommand = (doctorNames.length === 0)
    ? (repeats === 1
      ? `${run.runner} --no-fail-fast --status-level pass --filterset ${shellQuote(filterset,)} > /root/step10-suite.log 2>&1`
      : `for round in ${rounds}; do ${run.runner} --no-fail-fast --status-level pass --filterset ${shellQuote(filterset,)} >> /root/step10-suite.log 2>&1 || exit $?; done`)
    : (function doctorFirst(): string {
      /**
       One round of the doctor-first run.
       */
      const oneRound = [
        `rm --force ${INSTALLED_ROOT_HALF_PATH}`,
        `${runLineOf(doctorNames,)} >> /root/step10-suite.log 2>&1 || status=$?`,
        ...((remainingNames.length === 0)
          ? []
          : [`${runLineOf(remainingNames,)} >> /root/step10-suite.log 2>&1 || status=$?`]),
      ].join('; ',);
      return (repeats === 1)
        ? `status=0; ${oneRound}; exit "$status"`
        : `status=0; for round in ${rounds}; do ${oneRound}; done; exit "$status"`;
    })();
  /**
   When this guest's suite share started.
   */
  const suiteStart = Date.now();
  await guest({
    options: guestOptions,
    script: [
      'set -eu',
      `cd ${run.directory}`,
      'export HOME=/root',
      `export ${run.environment}`,
      `export ${step10Environment(guestOptions)}`,
      'unset CLI_GIT_ZFS_ADD_PHASE CLI_GIT_ZFS_ADD_PLANT CLI_GIT_ZFS_ADD_ACCOUNT_ARM',
      'log=/root/step10-suite.log',
      'marker=/root/step10-suite-cut-off',
      'rm --force "$marker" "$log"',
      `setsid sh -c ${shellQuote(suiteCommand,)} &`,
      'pid=$!',
      'last=""',
      'stalled=0',
      'while kill -0 "$pid" 2>/dev/null; do',
      '  current="$(stat --format="%s %Y" "$log" 2>/dev/null || printf "0 0")"',
      '  if test "$current" = "$last"; then stalled=$((stalled + 10)); else stalled=0; last="$current"; fi',
      `  if test "$stalled" -ge ${ADD_SUITE_NO_PROGRESS_SECONDS}; then`,
      '    kill -TERM -- "-$pid" 2>/dev/null || true',
      '    sleep 2',
      '    kill -KILL -- "-$pid" 2>/dev/null || true',
      `    printf 'CUT OFF BY THE LIMIT after %s s with no progress in the log; the bound is three times the slowest measured add test (94.4 s)\\n' '${ADD_SUITE_NO_PROGRESS_SECONDS}' > "$marker"`,
      '    break',
      '  fi',
      '  sleep 10',
      'done',
      'if wait "$pid"; then status=0; else status=$?; fi',
      'if test -f "$marker"; then cat "$marker" >> "$log"; fi',
      String.raw`if dmesg --time-format=iso | grep 'apparmor="DENIED".*profile="zed"' | grep --quiet .; then`,
      String.raw`  printf "FAIL the zed AppArmor profile refused access during the suite:\n" >> "$log"`,
      String.raw`  dmesg --time-format=iso | grep 'apparmor="DENIED".*profile="zed"' | tail --lines=40 | sed -E 's/.*operation="([^"]*)".*profile="([^"]*)".*name="([^"]*)".*denied_mask="([^"]*)".*/AppArmor refused \1 on \3 for \2: \4/' >> "$log"`,
      'fi',
      'tail --lines=100 "$log"',
      'exit 0',
    ].join('\n',),
    log: 'step10-suite-command.log',
    timeout: ADD_SUITE_TRANSPORT_LIMIT_MS,
  },);
  timings.push(`${guestOptions.name} attempt suite ${String(secondsSince(suiteStart,),)} s`,);
  /**
   The local path this guest's log is pulled to.
   */
  const localSuiteLog = join(
    guestOptions.logDir,
    'step10-suite.log',
  );
  if (guestOptions.backend
    .local
    === true) {
    await writeFile(
      localSuiteLog,
      await guestCapture({
        options: guestOptions,
        script: 'cat /root/step10-suite.log',
        log: 'step10-host-pull-step10-suite.log',
        timeout: LOG_PULL_TIMEOUT_MS,
      },),
      { mode: 0o600, },
    );
  }
  else {
    host({
      options: guestOptions,
      command: 'mvm',
      args: [
        ...guestOptions.backend
          .mvmArgumentWords,
        'pull',
        guestOptions.name,
        '/root/step10-suite.log',
        localSuiteLog,
      ],
      log: 'step10-host-pull-step10-suite.log',
      timeoutMs: LOG_PULL_TIMEOUT_MS,
    },);
  }
  /**
   The guest's own nextest log, read before teardown and destroy.
   */
  const suiteText = await readPulledLog(localSuiteLog,);
  /**
   The refused-name rows appended when the zed AppArmor profile refused access.
   */
  const refusedRows: string = assignedNames
    .map(function refusedName(name: string,): string {
      return `        FAIL [   0.000s] (  1/1) monochromatic-git-policy-cli::native_binary ${name} (the zed AppArmor profile refused access during the suite)`;
    },)
    .join('\n',);
  return {
    text: suiteText.includes('FAIL the zed AppArmor profile refused access during the suite:')
      ? `${suiteText}\n${refusedRows}\n`
      : suiteText,
    cutOff: suiteText.includes('CUT OFF BY THE LIMIT',),
  };
}

/**
 Run the delegated account arm on this guest and pull its log back.

 @param guestOptions - options for this guest attempt

 @param timings - timing lines the run records

 @returns the account log text

 @example
 ```ts
 await runAccountArm({ guestOptions, timings: [] });
 ```
 */
export async function runAccountArm({
  guestOptions,
  timings,
}: {
  readonly guestOptions: Options;
  readonly timings: string[];
}): Promise<string> {
  /**
   Where this guest's nextest run enters, its environment and its runner.
   */
  const run = step10TestRunOf(guestOptions,);
  /**
   When the account arm started.
   */
  const accountStart = Date.now();
  await guest({
    options: guestOptions,
    script: [
      'set -eu',
      `cd ${run.directory}`,
      'export HOME=/root',
      `export ${run.environment}`,
      `export ${step10Environment(guestOptions)}`,
      'export CLI_GIT_ZFS_ADD_ACCOUNT_ARM=1',
      'unset CLI_GIT_ZFS_ADD_PHASE CLI_GIT_ZFS_ADD_PLANT',
      'log=/root/step10-account.log',
      `if ${run.runner} --no-fail-fast --status-level pass --filterset ${shellQuote(`test(=${ADD_SUITE_MAIN_MODULE}::${asAccount})`,)} > "$log" 2>&1; then status=0; else status=$?; fi`,
      String.raw`if dmesg --time-format=iso | grep 'apparmor="DENIED".*profile="zed"' | grep --quiet .; then`,
      String.raw`  printf "FAIL the zed AppArmor profile refused access during the suite:\n" >> "$log"`,
      String.raw`  dmesg --time-format=iso | grep 'apparmor="DENIED".*profile="zed"' | tail --lines=40 | sed -E 's/.*operation="([^"]*)".*profile="([^"]*)".*name="([^"]*)".*denied_mask="([^"]*)".*/AppArmor refused \1 on \3 for \2: \4/' >> "$log"`,
      'fi',
      'tail --lines=100 "$log"',
      'exit 0',
    ].join('\n',),
    log: 'step10-account-command.log',
    timeout: ADD_SUITE_TRANSPORT_LIMIT_MS,
  },);
  timings.push(`${guestOptions.name} attempt account ${String(secondsSince(accountStart,),)} s`,);
  /**
   The local path the account log is pulled to.
   */
  const localAccountLog = join(
    guestOptions.logDir,
    'step10-account.log',
  );
  if (guestOptions.backend
    .local
    === true) {
    await writeFile(
      localAccountLog,
      await guestCapture({
        options: guestOptions,
        script: 'cat /root/step10-account.log',
        log: 'step10-host-pull-step10-account.log',
        timeout: LOG_PULL_TIMEOUT_MS,
      },),
      { mode: 0o600, },
    );
  }
  else {
    host({
      options: guestOptions,
      command: 'mvm',
      args: [
        ...guestOptions.backend
          .mvmArgumentWords,
        'pull',
        guestOptions.name,
        '/root/step10-account.log',
        localAccountLog,
      ],
      log: 'step10-host-pull-step10-account.log',
      timeoutMs: LOG_PULL_TIMEOUT_MS,
    },);
  }
  return await readPulledLog(localAccountLog,);
}

//endregion Sharing and pulling one log
