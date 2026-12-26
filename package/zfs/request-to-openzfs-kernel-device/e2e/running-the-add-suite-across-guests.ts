// Running the whole ZFS add suite from one command across several rented guests.
//
// What:  starts the add tests archive build on a rented machine and the test guests' create, prepare and pool side by
//        side, gives each guest one measured-time share of the archive, runs the delegated account arm on one guest,
//        tears each guest down and destroys it as soon as its share is done (also when another failed), replaces a
//        guest the provider took back by running that guest's share again, and gathers every guest's log into one
//        log with one `Summary [` line and any `FAIL` lines.
// Why side by side: create and prepare cost about 4.5 to 6 minutes while the archive build costs about 10 minutes on a
//        rented machine, so overlapping them and sharing the suite over four guests brings the whole to a quarter hour.

import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  buildAddTestsOnRentedMachine,
} from './building-the-add-tests-on-a-rented-machine.ts';
import {
  create,
} from './creating-the-guest.ts';
import {
  destroy,
} from './destroying-the-guest.ts';
import {
  asAccount,
  asRoot,
  splitArms,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  host,
} from './host-commands.ts';
import {
  prepare,
} from './preparing-the-guest.ts';
import {
  guest,
  guestCapture,
} from './running-a-command-on-the-guest.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  PREPARE_FOR_PREBUILT_TESTS,
  RECORD_TIMEOUT_MS,
  SUITE_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  step10Environment,
  step10TestRunOf,
} from './the-step-10-arm-paths.ts';
import {
  step10Pool,
} from './the-step-10-add-suite-a-guest-runs.ts';
import {
  step10Teardown,
} from './the-step-10-teardown-and-record.ts';
import {
  ADD_SUITE_NO_PROGRESS_SECONDS,
  ADD_SUITE_TRANSPORT_LIMIT_MS,
  addSuiteFiltersetOf,
  addSuiteTestNamesFromListJson,
  mergeAddSuiteLogs,
  partitionAddSuiteTests,
  type AddSuitePartLog,
} from './the-add-suite-split-across-guests.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  installZfsAddTestsBuild,
} from './what-the-add-tests-build-installs.ts';
import {
  worktreeAddModuleStep,
} from './which-loaded-module-a-worktree-add-checks.ts';

//region Constants

/**
 How many times one guest's share is tried when its guest disappears or its transport fails.
 The first try plus two replacements covers a provider taking a guest back during create, prepare or the suite.
 */
const GUEST_SHARE_ATTEMPTS = 3;

/**
 The words each guest name gets after `--name`, so a run's guests are named for their part.
 */
const PART_WORDS = [
  'one',
  'two',
  'three',
  'four',
] as const;

/**
 Milliseconds one guest log pull may take.
 */
const LOG_PULL_TIMEOUT_MS = 300_000;

//endregion Constants

//region Timing and log helpers

/**
 Seconds a step took, rounded to one decimal for the timing log.

 @param startedAt - milliseconds the step started at

 @returns seconds with one decimal
 */
function secondsSince(startedAt: number,): number {
  return Math.round((Date.now() - startedAt) / 100,) / 10;
}

/**
 Read the full nextest test name out of a PASS row in a log, for the account verification.

 @param text - log text to read

 @param name - exact full test name, with `zfs_add_guest::`

 @returns whether the log has a PASS row for exactly that test
 */
function logHasPass({
  text,
  name,
}: {
  readonly text: string;
  readonly name: string;
}): boolean {
  /**
   The exact PASS row expression nextest writes.
   */
  const pattern = new RegExp(`^\\s*PASS\\s+\\[[^\\]]+\\].*::native_binary ${name.replace(/[.*+?^${}()|[\]\\]/gu, '\\$&')}\\s*$`, 'mu',);
  return pattern.test(text,);
}

/**
 Why the delegated account log does not prove the account arm ran, or `null` when it does.

 @param text - the pulled account log
 @param name - full nextest name of the delegated account test

 @returns a failure reason, or `null`
 */
function accountLogFailure({
  text,
  name,
}: {
  readonly text: string;
  readonly name: string;
}): string | null {
  if (/^SKIP /mu.test(text,) || /^UNRUN /mu.test(text,))
    return 'the delegated account arm printed SKIP or UNRUN';
  if (!logHasPass({
    text,
    name,
  },))
    return 'the delegated account arm wrote no PASS row';
  return null;
}

//endregion Timing and log helpers

//region One guest's share

/**
 What one guest's share answered.
 */
type GuestShareResult = {
  readonly log: AddSuitePartLog;
  readonly accountText?: string;
  readonly timings: readonly string[];
};

/**
 Run one guest's share, replacing the guest when its attempt fails before returning a log.

 @param options - the run's options
 @param share - the guest name, assigned tests and whether this guest also runs the account arm
 @param archivePromise - the shared archive build, awaited before installing the archive

 @returns the guest's log or why it never returned one, plus timings
 */
async function runOneGuestShare({
  options,
  share,
  archivePromise,
  namesPromise,
  guestCount,
}: {
  readonly options: Options;
  readonly share: {
    readonly name: string;
    readonly index: number;
    readonly runsAccount: boolean;
    readonly accountOnly: boolean;
  };
  readonly archivePromise: Promise<{ readonly ok: true } | { readonly ok: false; readonly error: unknown }>;
  readonly namesPromise: Promise<readonly string[]>;
  readonly guestCount: number;
},): Promise<GuestShareResult> {
  const timings: string[] = [];
  /**
   Why the last attempt did not finish, repeated when every attempt ends so.
   */
  let lastFailure = 'no attempt ran';
  for (let attempt = 1; attempt <= GUEST_SHARE_ATTEMPTS; attempt += 1) {
    /**
     This attempt's own log folder, so an earlier attempt's logs are kept.
     */
    const attemptFolder = join(
      options.logDir,
      'guests',
      share.name,
      `attempt-${attempt}`,
    );
    await mkdir(
      attemptFolder,
      { recursive: true, },
    );
    /**
     The options every guest step of this attempt reads, including the prebuilt archive directory.
     */
    const guestOptions: Options = {
      ...options,
      step: PREPARE_FOR_PREBUILT_TESTS,
      name: share.name,
      logDir: attemptFolder,
      addTestsBuildDir: options.addTestsBuildDir ?? join(
        options.logDir,
        'add-tests-build',
      ),
    };
    /**
     Whether this attempt made a machine that must be destroyed however it ends.
     */
    let machineMayExist = false;
    /**
     The archive outcome this attempt awaits after its guest is prepared.
     */
    let archiveOutcome: { readonly ok: true } | { readonly ok: false; readonly error: unknown } = { ok: true, };
    try {
      const createStart = Date.now();
      create({ options: guestOptions, },);
      machineMayExist = true;
      timings.push(`${share.name} attempt ${attempt} create ${secondsSince(createStart,)} s`,);
      const prepareStart = Date.now();
      await prepare({
        options: guestOptions,
        guest,
        guestCapture,
      },);
      timings.push(`${share.name} attempt ${attempt} prepare ${secondsSince(prepareStart,)} s`,);
      const poolStart = Date.now();
      await step10Pool({
        options: guestOptions,
        guest,
      },);
      timings.push(`${share.name} attempt ${attempt} pool ${secondsSince(poolStart,)} s`,);
      archiveOutcome = await archivePromise;
      if (!archiveOutcome.ok) {
        lastFailure = `the archive build failed: ${String(archiveOutcome.error,)}`;
        throw archiveOutcome.error;
      }
      /**
       Every test the archive listed, shared over the guests by measured time.
       */
      const allNames = await namesPromise;
      /**
       This guest's own assigned tests.
       */
      const assignedNames = share.accountOnly
        ? []
        : (partitionAddSuiteTests({
          names: allNames,
          guestCount,
        },)[share.index] ?? []);
      await installZfsAddTestsBuild({
        options: guestOptions,
        guest,
        guestCapture,
      },);
      await guest({
        options: guestOptions,
        script: worktreeAddModuleStep({ options: guestOptions, },)
          .join('\n',),
        log: 'step10-module.log',
        timeout: RECORD_TIMEOUT_MS,
      },);
      /**
       Where this guest's nextest run enters, its environment and its runner.
       */
      const run = step10TestRunOf(guestOptions,);
      /**
       The exact filterset selecting this guest's share.
       */
      const filterset = addSuiteFiltersetOf(assignedNames,);
      /**
       The guest's own nextest log, empty for the guest that only runs the delegated account arm.
       */
      let suiteText = '';
      /**
       Whether the guest's own no-progress bound cut this share off.
       */
      let cutOff = false;
      if (!share.accountOnly) {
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
            `setsid ${run.runner} --no-fail-fast --status-level pass --filterset ${shellQuote(filterset,)} > "$log" 2>&1 &`,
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
            `    printf 'CUT OFF BY THE LIMIT after %s s with no progress in the log; the bound is three times the slowest measured add test (94.4 s)\n' '${ADD_SUITE_NO_PROGRESS_SECONDS}' > "$marker"`,
            '    break',
            '  fi',
            '  sleep 10',
            'done',
            'if wait "$pid"; then status=0; else status=$?; fi',
            'if test -f "$marker"; then cat "$marker" >> "$log"; fi',
            'tail --lines=100 "$log"',
            'exit 0',
          ].join('\n',),
          log: 'step10-suite-command.log',
          timeout: ADD_SUITE_TRANSPORT_LIMIT_MS,
        },);
        timings.push(`${share.name} attempt ${attempt} suite ${secondsSince(suiteStart,)} s`,);
        /**
         The local path this guest's log is pulled to.
         */
        const localSuiteLog = join(
          attemptFolder,
          'step10-suite.log',
        );
        host({
          options: guestOptions,
          command: 'mvm',
          args: [
            ...options.backend
              .mvmArgumentWords,
            'pull',
            share.name,
            '/root/step10-suite.log',
            localSuiteLog,
          ],
          log: 'step10-host-pull-step10-suite.log',
          timeoutMs: LOG_PULL_TIMEOUT_MS,
        },);
        suiteText = await readFile(
          localSuiteLog,
          'utf8',
        );
        cutOff = suiteText.includes('CUT OFF BY THE LIMIT',);
      }
      /**
       The delegated account arm's own log text, when this guest runs it.
       */
      let accountText: string | undefined;
      if (share.runsAccount) {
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
            `if ${run.runner} --no-fail-fast --status-level pass --filterset ${shellQuote(`test(=zfs_add_guest::${asAccount})`,)} > "$log" 2>&1; then status=0; else status=$?; fi`,
            'tail --lines=100 "$log"',
            'exit 0',
          ].join('\n',),
          log: 'step10-account-command.log',
          timeout: SUITE_TIMEOUT_MS,
        },);
        /**
         The local path the account log is pulled to.
         */
        const localAccountLog = join(
          attemptFolder,
          'step10-account.log',
        );
        host({
          options: guestOptions,
          command: 'mvm',
          args: [
            ...options.backend
              .mvmArgumentWords,
            'pull',
            share.name,
            '/root/step10-account.log',
            localAccountLog,
          ],
          log: 'step10-host-pull-step10-account.log',
          timeoutMs: LOG_PULL_TIMEOUT_MS,
        },);
        accountText = await readFile(
          localAccountLog,
          'utf8',
        );
        timings.push(`${share.name} attempt ${attempt} account ${secondsSince(accountStart,)} s`,);
      }
      const teardownStart = Date.now();
      await step10Teardown({
        options: guestOptions,
        guest,
      },);
      timings.push(`${share.name} attempt ${attempt} teardown ${secondsSince(teardownStart,)} s`,);
      const destroyStart = Date.now();
      destroy(guestOptions,);
      machineMayExist = false;
      timings.push(`${share.name} attempt ${attempt} destroy ${secondsSince(destroyStart,)} s`,);
      return {
        log: {
          label: share.name,
          assignedNames,
          text: suiteText,
          ...(cutOff ? { cutOff: true, } : {}),
        },
        ...((accountText === undefined) ? {} : { accountText, }),
        timings,
      };
    }
    catch (error) {
      lastFailure = String(error,);
      if (machineMayExist) {
        try {
          destroy(guestOptions,);
          timings.push(`${share.name} attempt ${attempt} destroy after failure ok`,);
        }
        catch (destroyFailure) {
          console.error(`zfs add suite: destroying '${share.name}' after a failed attempt also failed: ${String(destroyFailure,)}`,);
        }
      }
      if (!archiveOutcome.ok)
        return {
          log: {
            label: share.name,
            assignedNames: partitionAddSuiteTests({
              names: await namesPromise,
              guestCount,
            },)[share.index] ?? [],
            text: null,
            failureReason: lastFailure,
          },
          timings,
        };
      console.error(`zfs add suite: '${share.name}' attempt ${attempt} failed: ${lastFailure}${attempt < GUEST_SHARE_ATTEMPTS ? '; replacing the guest and running its share again' : ''}`,);
    }
  }
  const allNames = await namesPromise;
  return {
    log: {
      label: share.name,
      assignedNames: partitionAddSuiteTests({
        names: allNames,
        guestCount,
      },)[share.index] ?? [],
      text: null,
      failureReason: lastFailure,
    },
    timings,
  };
}

//endregion One guest's share

//region The whole suite

/**
 Build the archive on a rented machine and run the add suite across several guests side by side.

 @param options - run options, including backend, name, guest count and log directory

 @throws Error when the archive build or any test failed, after every guest was destroyed and the combined log written

 @example
 ```ts
 await runAddSuiteAcrossGuests(options);
 ```
 */
export async function runAddSuiteAcrossGuests(options: Options,): Promise<void> {
  /**
   Absolute start of the whole step, for the summary and timing log.
   */
  const suiteStarted = Date.now();
  /**
   The folder the archive build writes its pulled files into.
   */
  const buildDirectory = options.addTestsBuildDir ?? join(
    options.logDir,
    'add-tests-build',
  );
  await mkdir(
    options.logDir,
    { recursive: true, },
  );
  /**
   The archive build, started before the guests so it overlaps their create and prepare.
   */
  const archivePromise = buildAddTestsOnRentedMachine({
    options,
    buildDirectory,
  },)
    .then(function archiveBuilt(): { readonly ok: true } {
      return { ok: true, };
    },)
    .catch(function archiveFailed(error: unknown,): { readonly ok: false; readonly error: unknown } {
      return {
        ok: false,
        error,
      };
    },);
  /**
   How many guests the tests are shared over.
   */
  const guestCount = options.suiteGuests ?? 2;
  /**
   The full test names the suite covers, used to partition before the list arrives only when the list fails.
   */
  const fallbackNames = [
    ...asRoot.map(function fullName(name: string,): string {
      return `zfs_add_guest::${name}`;
    },),
    ...splitArms.map(function fullName(arm: { readonly name: string },): string {
      return `zfs_add_guest::${arm.name}`;
    },),
    `zfs_add_guest::${asAccount}`,
  ];
  /**
   The archive outcome and the full test names, awaited by the guests after their prepare and by the summary.
   */
  const archiveAndNamesPromise = archivePromise.then(async function namesOf(
    outcome: { readonly ok: true } | { readonly ok: false; readonly error: unknown },
  ): Promise<{
    readonly outcome: { readonly ok: true } | { readonly ok: false; readonly error: unknown };
    readonly names: readonly string[];
  }> {
    if (!outcome.ok)
      return {
        outcome,
        names: fallbackNames,
      };
    return {
      outcome,
      names: addSuiteTestNamesFromListJson(
        await readFile(
          join(
            buildDirectory,
            'add-tests-list.json',
          ),
          'utf8',
        ),
      ),
    };
  },);
  /**
   Every listed test name, or the fallback list when the archive build failed.
   */
  const namesPromise = archiveAndNamesPromise.then(function namesOnly(answer): readonly string[] {
    return answer.names;
  },);
  /**
   The shares with their guest names and which one runs the delegated account arm.
   */
  const shares = [
    ...Array.from(
      { length: guestCount, },
      function shareOf(_, index: number,): {
        readonly name: string;
        readonly index: number;
        readonly runsAccount: boolean;
        readonly accountOnly: boolean;
      } {
        const word = PART_WORDS[index] ?? String(index + 1,);
        return {
          name: `${options.name}-part-${word}`,
          index,
          runsAccount: false,
          accountOnly: false,
        };
      },
    ),
    {
      name: `${options.name}-account`,
      index: guestCount,
      runsAccount: true,
      accountOnly: true,
    },
  ];
  /**
   The timing lines one per step, kept in a log file as evidence.
   */
  const timings: string[] = [];
  /**
   Every guest's share started before the archive finishes, so their create and prepare overlap its build.
   */
  const resultsPromise = Promise.all(shares.map(function startShare(share): Promise<GuestShareResult> {
    return runOneGuestShare({
      options,
      share,
      archivePromise,
      namesPromise,
      guestCount,
    },);
  },),);
  const {
    outcome: archiveOutcome,
    names: expectedNames,
  } = await archiveAndNamesPromise;
  /**
   Seconds the archive build took, from the step start.
   */
  timings.push(`archive run-commit ${secondsSince(suiteStarted,)} s`,);
  const results = await resultsPromise;
  for (const result of results)
    timings.push(...result.timings,);
  /**
   The guest that ran the delegated account arm, whose log says whether it passed.
   */
  const accountResult = results.find(function hasAccount(_result: GuestShareResult, index: number,): boolean {
    return shares[index]?.runsAccount === true;
  },);
  /**
   Why the delegated account arm failed, or `undefined` when it passed.
   */
  let accountFailure: string | undefined;
  if (accountResult?.accountText === undefined)
    accountFailure = 'the guest carrying the account arm returned no account log';
  else {
    const failure = accountLogFailure({
      text: accountResult.accountText,
      name: `zfs_add_guest::${asAccount}`,
    },);
    if (failure !== null)
      accountFailure = failure;
  }
  /**
   The combined log and its summary.
   */
  const merged = mergeAddSuiteLogs({
    parts: results.map(function logOf(result: GuestShareResult,): AddSuitePartLog {
      return result.log;
    },),
    expectedNames,
    splitArmNames: splitArms.map(function fullName(arm: { readonly name: string },): string {
      return arm.name;
    },),
    elapsedSeconds: (Date.now() - suiteStarted) / 1_000,
    ...((accountFailure === undefined) ? {} : { accountFailure, }),
    accountName: `zfs_add_guest::${asAccount}`,
  },);
  await writeFile(
    join(
      options.logDir,
      'step10-suite.log',
    ),
    merged.text,
    { mode: 0o600, },
  );
  if (accountResult?.accountText !== undefined)
    await writeFile(
      join(
        options.logDir,
        'step10-account.log',
      ),
      accountResult.accountText,
      { mode: 0o600, },
    );
  timings.push(`whole add suite ${secondsSince(suiteStarted,)} s`,);
  await writeFile(
    join(
      options.logDir,
      'step10-suite-timing.log',
    ),
    `${timings.join('\n',)}\n`,
    { mode: 0o600, },
  );
  for (const line of timings)
    console.log(`zfs add suite: ${line}`,);
  console.log(merged.text.split('\n',)
    .slice(-100,)
    .join('\n',),);
  if (!archiveOutcome.ok)
    throw new Error(`the add suite archive build failed: ${String(archiveOutcome.error,)}; combined log in ${join(options.logDir, 'step10-suite.log')}`,);
  if (merged.neverRanNames.length > 0)
    throw new Error(`the add suite was cut off by the limit and ${merged.neverRanNames.length} tests never ran: ${merged.neverRanNames.join(', ')}; combined log in ${join(options.logDir, 'step10-suite.log')}`,);
  if (merged.failedNames.length > 0)
    throw new Error(`the add suite failed ${merged.failedNames.length} tests: ${merged.failedNames.join(', ')}; combined log in ${join(options.logDir, 'step10-suite.log')}`,);
}

//endregion The whole suite
