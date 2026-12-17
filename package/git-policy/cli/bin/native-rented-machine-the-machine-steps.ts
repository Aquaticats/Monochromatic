/**
 The machine steps and options of a rented machine call.
 */

import { resolve, } from 'node:path';
import type { GuestBackend, } from './mvm-guest-backend.ts';
import { startDetachedGuestScript, } from './mvm-guest-detached-script.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import {
  RENTED_REPOSITORY_DIR,
  type RentedAction,
  actionScriptOf,
  cargoWordsOf,
} from './native-rented-machine-command.ts';
import { commitFetchScriptOf, } from './native-rented-commit-checkout.ts';
import type { RentedFetchedCommit, } from './native-rented-commit-source.ts';
import { writeToThisCall, } from './native-rented-machine-peak-memory.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import { deleteRequestOf, } from './native-rented-machine-interrupt-notice.ts';
import { followGuestLog, } from './native-rented-machine-log-follow.ts';
import {
  actionLogOf,
  callTokenOf,
  fetchLogOf,
  prepareLogOf,
} from './native-rented-machine-log-names.ts';
import { gitDeadlineMilliseconds, } from './native-gate-paths.ts';
import {
  prepareScriptOf,
  RENTED_MACHINE_ACCOUNT,
} from './native-rented-machine-prepare.ts';
import { rentedMachinePins, } from './native-rented-machine-pins.ts';
import { SNAPSHOT_ARCHIVE, } from './native-rented-machine-worktree-snapshot.ts';

/**
 What one command line asks this script to do: one action, or the removal of every machine of the round's prefix.
 */
export type RentedStep = RentedAction | 'destroy';

/**
 The steps a command line may name, which is every step of one round's rented machine.
 */
export const RENTED_STEPS: readonly RentedStep[] = [
  'check',
  'clippy',
  'test',
  'test-binary',
  'destroy',
];

/**
 The steps that take test-name filters after the machine's name.

 The crate has two test targets, and a round narrows either one the same way: the words after the machine's name reach
 `nextest` as positional filters. Every other step takes nothing after the machine's name, so a stray word there is
 refused rather than dropped.
 */
const FILTERED_STEPS: ReadonlySet<RentedStep> = new Set<RentedStep>([
  'test',
  'test-binary',
],);

/**
 The flag that names the backend on this script's own command line, where `mvm` reads it too.

 The machine's backend is read the way every guest driver reads it (`bin/mvm-guest-backend.ts`): this word wins over
 `MVM_BACKEND`, and a call that names neither is refused before anything reaches a provider.
 */
const BACKEND_WORD = '--backend';

/**
 Milliseconds one action's own script may take inside the machine, which its own `timeout` is sized from.

 The same bound the adoption driver gives this crate's guest build (`e2e/adoption-guest-arms/adoption-fixture.ts`,
 `crateBuildTimeoutMilliseconds`, measured 2026-11-25 on a guest of this crate's own): the four actions compile the
 same crate, and a cold build of it is what the bound was measured for. The measured first calls of each action sit far
 below it; see `doc/how-to-write-this-packages-code-and-tests.md`, "One round's check, clippy and tests run on a rented
 machine".
 */
export const ACTION_TIMEOUT_MS = 2_400_000;

/**
 Milliseconds this host keeps asking for a finished action past the machine's own bound.

 The machine's `timeout` fires a minute before the bound the host gave it (`bin/mvm-guest-command-line.ts`,
 `guestSecondsOf`), and the log's last lines and the status line still have to be read after that, so the follower is
 given one margin more than the whole bound.
 */
const FOLLOW_FINISH_MARGIN_MS = 120_000;

/**
 Milliseconds one preparation may take inside the machine.

 The ZFS guest recipe gives its package install 1,900,000 ms and the toolchain it installs 1,600,000 ms
 (`run-fixture.ts`, `PREPARE_PACKAGES_TIMEOUT_MS` and `PREPARE_TOOLCHAIN_TIMEOUT_MS`), and this preparation installs the
 smaller set of packages and a toolchain that is downloaded rather than compiled. The bound is half an hour, which no
 preparation of this script has come near.
 */
const PREPARE_TIMEOUT_MS = 1_800_000;

/**
 The folder this host keeps each step's logs in, which a call replaces with its own.

 The path is under this package's `target`, as every guest driver's is, so nothing a call writes sits in the worktree's
 tracked files.
 */
export const DEFAULT_LOG_DIR: string = resolve(
  import.meta.dirname,
  '..',
  'target',
  'rented-machine-logs',
);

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
 What one command line asks for.
 */
export type RentedOptions = {
  /**
   The action, or the removal of the machine.
   */
  readonly step: RentedStep;
  /**
   The machine the call names, whose first three characters are the round's machine-name prefix and which every step of
   the call reaches first.
   */
  readonly name: string;
  /**
   The test-name filters a test action runs, which nextest takes as positional filters.
   */
  readonly filterWords: readonly string[];
};

/**
 Whether one word names a step this script runs.

 @param word - the candidate word

 @returns whether the word is one of {@link RENTED_STEPS}

 @example
 ```ts
 isRentedStep('check'); // true
 isRentedStep('prepare'); // false
 ```
 */
function isRentedStep(word: string,): word is RentedStep {
  return RENTED_STEPS.some(function names(step: RentedStep,): boolean {
    return step === word;
  },);
}

/**
 The words after the action with the backend flag and its value taken out, so the positionals are the name and filters.

 Only the first occurrence is taken: that is the one `mvm` reads, and a later `--backend` word is a filter of a test
 run.

 @param words - the words after the action

 @returns those words without the flag and its value

 @example
 ```ts
 withoutTheBackendWord({ words: ['--backend', 'ovh', 'sample-r1'] }); // ['sample-r1']
 ```
 */
function withoutTheBackendWord({ words, }: { readonly words: readonly string[]; },): readonly string[] {
  /**
   Where the first backend flag stands, which is no place at all when the line gave none.
   */
  const at = words.indexOf(BACKEND_WORD,);
  if (at === (-1))
    return words;
  return [
    ...words.slice(
      0,
      at,
    ),
    // The word after the flag is its value, which the backend reader takes. A flag with no word after it names
    // nothing, and the environment decides as `mvm` reads it.
    ...words.slice(at + 2,),
  ];
}

/**
 Read one command line into the action, the machine's name and any filter words.

 @param argv - the words after the script's path, as `process.argv.slice(2)` gives them

 @returns the step, the machine's name and the filter words

 @throws RentedMachineError when the step is unknown, the name is empty, or an action that takes no filter words is
 given some

 @example
 ```ts
 rentedOptionsOf({ argv: ['check', '--backend', 'ovh', 'sample-r1'] }); // { step: 'check', name: 'sample-r1', filterWords: [] }
 ```
 */
export function rentedOptionsOf({ argv, }: { readonly argv: readonly string[]; },): RentedOptions {
  /**
   The action the line names first, which is no action at all for an empty command line.
   */
  const step = argv[0] ?? '';
  /**
   Every word after the action.
   */
  const afterStep = argv.slice(1,);
  if (!isRentedStep(step,)) {
    throw new RentedMachineError(
      `'${step}' is no action: a rented machine runs check, clippy, test, test-binary or destroy, and the machine's name follows it`,
    );
  }
  /**
   The words after the action with the backend flag and its value taken out, which are the name and any filters.
   */
  const positionals = withoutTheBackendWord({ words: afterStep, },);
  /**
   The machine's name, which is the first of them.
   */
  const name = positionals[0] ?? '';
  /**
   Every word after the machine's name, which are a test run's filters.
   */
  const afterName = positionals.slice(1,);
  if (name.length === 0) {
    throw new RentedMachineError(
      `no machine named: give the machine after the action, as 'native:rented:${step} -- <machine>' does`,
    );
  }
  /**
   Whether this step takes nothing after the machine's name, which is every step but the two that take filters.
   */
  const takesNothingAfterTheName = !FILTERED_STEPS.has(step,);
  if (takesNothingAfterTheName && (afterName.length > 0)) {
    throw new RentedMachineError(
      `${step} takes no words after the machine's name, and this call gave ${afterName.map(function quoted(word,) {
        return `'${word}'`;
      },)
        .join(', ',)}`,
    );
  }
  return {
    step,
    name,
    filterWords: afterName,
  };
}

/**
 The backend whose commands run as the machine's own account, which is the account the container gate's controls run as.

 Two things are in these words, and the second is the one a measurement asked for. The command is started through the
 backend's own root words, because a script a plain `setsid` detaches from a machine reached over `ssh` does not outlive
 the session that started it: measured on 2026-11-30, a detached script with no root in front of it never ran at all.
 `runuser` then hands that command to the account, so the crate's controls meet the same world here as in the gate,
 where a control that proves a folder cannot be written or that a process cannot be inspected is written for an
 account rather than for root. Measured the same day, running them as root instead failed 278 controls of a
 whole-library run and running them as the account failed the same 278, two of them different ones: this is parity
 with the gate, not a count that moved.

 @param backend - the backend this call drives

 @returns the same backend, starting a command through its root words and then as the account

 @example
 ```ts
 const account = asTheAccount({ backend: guestBackend() });
 ```
 */
export function asTheAccount({ backend, }: { readonly backend: GuestBackend; },): GuestBackend {
  /**
   Words that run the action script as the machine's account.
   */
  const accountWords: readonly string[] = [
    ...backend.rootWords,
    'runuser',
    '--user',
    RENTED_MACHINE_ACCOUNT,
    '--',
  ];
  if (backend.commandsRunAsRoot === true) {
    // A backend whose commands already start as root keeps the launcher and step file as root and drops only the
    // action script; `runuser` cannot be nested as the account, and the Beam image's account has no passwordless sudo.
    return {
      ...backend,
      actionWords: accountWords,
    };
  }
  return {
    ...backend,
    rootWords: accountWords,
  };
}

/**
 Run one script inside the machine, streamed to this call's own output, and answer its status.

 @param chosen - the machine the call drives and its host-side log folder

 @param script - the shell script the machine runs

 @param log - the log's name inside the machine's shared folder

 @param timeoutMilliseconds - how long the machine's own `timeout` gives the script

 @param backend - the backend whose command starts the script, which a preparation leaves as root and an action gives the
 account's own

 @returns the status the script exited with

 @example
 ```ts
 const status = await runInTheMachine({ chosen, backend, script: prepareScriptOf({ pins }), log: prepareLogOf({ callToken: callTokenOf() }), timeoutMilliseconds: 1_800_000 });
 ```
 */
export async function runInTheMachine({
  chosen,
  script,
  log,
  timeoutMilliseconds,
  backend,
  summarizeNotRunControls = false,
}: {
  readonly chosen: GuestFacts;
  readonly script: string;
  readonly log: string;
  readonly timeoutMilliseconds: number;
  readonly backend: GuestBackend;
  readonly summarizeNotRunControls?: boolean;
},): Promise<number> {
  await startDetachedGuestScript({
    chosen,
    script,
    log,
    timeoutMilliseconds,
    backend,
    // The machine's own name is checked in the launcher, so a command that reached another machine starts nothing
    // there (`bin/mvm-guest-command-line.ts`, `GuestNameCheck`).
    nameCheck: 'launcher',
  },);
  return await followGuestLog({
    chosen,
    log,
    finishTimeoutMilliseconds: timeoutMilliseconds + FOLLOW_FINISH_MARGIN_MS,
    write: writeToThisCall,
    backend,
    summarizeNotRunControls,
  },);
}

/**
 Check out one exact commit in the machine through its anonymous remote, and answer whether it checked out.

 The full hash is compared by the machine's own script before anything builds. A false answer is the old archive path's
 cue: the call pushes this workstation's snapshot and prints one line saying so.

 @param chosen - the machine the call drives and its host-side log folder

 @param backend - the backend this call drives

 @param fetched - the full commit hash and the anonymous remote URL

 @param callToken - the word this call alone has, which its fetch log carries

 @returns whether the machine checked out that full commit

 @example
 ```ts
 const fetched = await fetchTheCommitInTheMachine({ chosen, backend, fetched: { commit, remoteUrl }, callToken });
 ```
 */
export async function fetchTheCommitInTheMachine({
  chosen,
  backend,
  fetched,
  callToken = callTokenOf(),
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
  readonly fetched: RentedFetchedCommit;
  readonly callToken?: string;
},): Promise<boolean> {
  /**
   The status the fetch script exited with.
   */
  const status = await runInTheMachine({
    chosen,
    backend: asTheAccount({ backend, },),
    script: commitFetchScriptOf({
      repositoryDir: RENTED_REPOSITORY_DIR,
      remoteUrl: fetched.remoteUrl,
      commit: fetched.commit,
    },),
    log: fetchLogOf({ callToken, },),
    timeoutMilliseconds: gitDeadlineMilliseconds,
  },);
  return status === 0;
}

/**
 Prepare one machine once: the packages this crate's build needs and the toolchain this repository pins.

 @param chosen - the machine the call drives and its host-side log folder

 @param callToken - the word this call alone has, which its preparation's log carries

 @param backend - the backend this call drives, which starts the preparation's script

 @throws RentedMachineError when the preparation exited nonzero, naming the machine and its log

 @example
 ```ts
 await prepareTheMachine({ chosen, backend });
 ```
 */
export async function prepareTheMachine({
  chosen,
  backend,
  callToken = callTokenOf(),
}: {
  readonly chosen: GuestFacts;
  readonly backend: GuestBackend;
  readonly callToken?: string;
},): Promise<void> {
  /**
   The releases this repository pins, read from the lockfile that owns them.
   */
  const pins = await rentedMachinePins();
  /**
   The log this call's preparation writes, which no other call of this machine can be at.
   */
  const log = prepareLogOf({ callToken, },);
  /**
   The status the preparation's script exited with.
   */
  const status = await runInTheMachine({
    chosen,
    backend,
    script: prepareScriptOf({ pins, },),
    log,
    timeoutMilliseconds: PREPARE_TIMEOUT_MS,
  },);
  if (status !== 0) {
    throw new RentedMachineError(
      `preparing '${chosen.name}' exited ${String(status,)}; see ${log} in the machine's shared folder, or delete the machine with ${deleteRequestOf({
        name: chosen.name,
        removeWords: backend.mvmArgumentWords,
      },)}`,
    );
  }
}

/**
 Run one action in the machine and answer the status its `cargo` line exited with.

 @param chosen - the machine the call drives and its host-side log folder

 @param action - the action being run

 @param filterWords - the test-name filters a `test` run takes

 @param callToken - the word this call alone has, which its action's log carries

 @param backend - the backend this call drives, which decides where the pushed archive sits and how the action is
   started

 @returns the status the action exited with

 @example
 ```ts
 const status = await runTheAction({ chosen, action: 'check', backend });
 ```
 */
export async function runTheAction({
  chosen,
  action,
  backend,
  filterWords = [],
  callToken = callTokenOf(),
  fetchedCommit,
}: {
  readonly chosen: GuestFacts;
  readonly action: RentedAction;
  readonly backend: GuestBackend;
  readonly filterWords?: readonly string[];
  readonly callToken?: string;
  readonly fetchedCommit?: RentedFetchedCommit;
},): Promise<number> {
  return await runInTheMachine({
    chosen,
    // The crate's controls are written for an account that is not root, as the container gate's are, so the action
    // runs as the one `mvm` reaches the machine as.
    backend: asTheAccount({ backend, },),
    script: actionScriptOf({
      words: cargoWordsOf({
        action,
        filterWords,
      },),
      archivePath: `${backend.guestSharedFolder}/${SNAPSHOT_ARCHIVE}`,
      action,
      ...(fetchedCommit === undefined ? {} : { fetchedCommit, }),
    },),
    log: actionLogOf({
      action,
      callToken,
    },),
    timeoutMilliseconds: ACTION_TIMEOUT_MS,
    summarizeNotRunControls: (action === 'test') || (action === 'test-binary'),
  },);
}
