/**
 One round's everyday command, run on a rented machine instead of on this workstation.

 The wrapper crate's build holds 2.6 to 4.8 GiB, and on 2026-11-30 up to twenty of them ran at once on the one machine
 every round shares, which kept its memory full for hours
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "Demanding work
 goes to rented machines, the firewall is opened beforehand, and paused rounds resume by search"). The project's answer
 is that a round's check, clippy and tests run on a rented machine; this script is the round's one command for each of
 them:

 ```sh
 # package/git-policy/cli: one command per action, with the machine's name after it; the sample name is refused on
 # purpose, so a pasted example reaches no provider
 mise run //package/git-policy/cli:native:rented:check -- sample-r1
 mise run //package/git-policy/cli:native:rented:clippy -- sample-r1
 mise run //package/git-policy/cli:native:rented:test -- sample-r1 <test name filter>
 mise run //package/git-policy/cli:native:rented:test:binary -- sample-r1 <test name filter>
 mise run //package/git-policy/cli:native:rented:destroy -- sample-r1
 ```

 A call makes the machine when the listing contains no machine of the round's prefix, prepares it once, checks out this
 worktree's full pushed commit from its anonymous public remote (or pushes the snapshot with one line when the remote
 does not answer) and runs the action's `cargo` line, sending the machine's own output to this call's output as it
 arrives and ending with the action's exit status. A commit that is not pushed is refused before a machine is made. The
 machine's build folder outlives the call, so a second call
 compiles only what changed. A create refuses to stand beside another machine of the round's prefix, because one round
 keeps one machine at a time, and `destroy` ends every machine of that prefix: it lists the prefix, ends one name at a
 time, says which machine a failed step left and goes on to the names after it, and lists the prefix again before it says
 nothing is left, so a round that typed two names leaves neither behind. A listing that fails ends the call nonzero in
 the words of the step that asked it, which names the listing and what a person runs next. A call that is interrupted
 says which machine stands and the line that deletes it.

 The machine is made and taken away by the guest recipe this package already borrows for its guest arms
 (`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`): its `create` refuses a name a listing already
 holds and removes a machine its own create could not finish, and its `destroy` waits until the provider's listing lets
 the machine go. Its `prepare` is not this crate's preparation, because it builds OpenZFS; see
 `bin/native-rented-machine-prepare.ts` for what a rented machine installs instead and what is left out.

 Unapproved and non-final: the owner declares completion.
 */
import { caughtValueStack, } from '@monochromatic-dev/caught-value-core/ts';
import {
  mkdir,
} from 'node:fs/promises';
import { resolve, } from 'node:path';

import {
  FOLDER_MODE,
} from './mvm-guest-bounds.ts';
import {
  type GuestBackend,
  guestBackendWordOf,
  resolveGuestBackend,
} from './mvm-guest-backend.ts';
import { startDetachedGuestScript, } from './mvm-guest-detached-script.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import {
  RENTED_REPOSITORY_DIR,
  type RentedAction,
  actionScriptOf,
  cargoWordsOf,
} from './native-rented-machine-command.ts';
import { commitFetchScriptOf, } from './native-rented-commit-checkout.ts';
import {
  type RentedCommitSource,
  type RentedFetchedCommit,
  commitSourceOf,
} from './native-rented-commit-source.ts';
import { makeTheMachineWhenNoneIsListed, } from './native-rented-machine-create-of-the-round.ts';
import {
  peakMemoryOfTheMachine,
  writeToThisCall,
} from './native-rented-machine-peak-memory.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import { destroyTheMachinesOfTheRound, } from './native-rented-machine-destroy-of-the-round.ts';
import {
  announceTheMachineOnInterrupt,
  deleteRequestOf,
} from './native-rented-machine-interrupt-notice.ts';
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
import {
  pushTheWorktreeSnapshot,
  SNAPSHOT_ARCHIVE,
} from './native-rented-machine-worktree-snapshot.ts';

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
const WORKTREE_ROOT: string = resolve(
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

//region The steps of one call

/**
 The step that makes one round's machine, which stands in `bin/native-rented-machine-create-of-the-round.ts` and is named
 here because the rented gate's call makes its machine through this module's name.

 {@inheritDoc makeTheMachineWhenNoneIsListed}
 */
export { makeTheMachineWhenNoneIsListed, } from './native-rented-machine-create-of-the-round.ts';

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
}: {
  readonly chosen: GuestFacts;
  readonly script: string;
  readonly log: string;
  readonly timeoutMilliseconds: number;
  readonly backend: GuestBackend;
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
  },);
}

//endregion The steps of one call

//region The call

/**
 Run one call of a rented machine and answer the status it ends with.

 @param argv - the words after the script's path

 @returns the action's own exit status, and for a `destroy` zero when the listing read after it named no machine of the
   round's prefix and a nonzero status while one stands

 @throws RentedMachineError when the call cannot go on, which names the machine and what a person does next

 @example
 ```ts
 // The page's sample name is refused before any machine is asked about, so a pasted example rents nothing.
 const status = await main({ argv: ['check', 'sample-r1'] });
 ```
 */
export async function main({
  argv,
  root = WORKTREE_ROOT,
  commitSource,
}: {
  readonly argv: readonly string[];
  readonly root?: string;
  readonly commitSource?: RentedCommitSource;
},): Promise<number> {
  /**
   What this call was asked for.
   */
  const options = rentedOptionsOf({ argv, },);
  /**
   The backend this call drives, read from this call's own words and the environment before anything reaches a
   provider, so a call that names none or names one this package cannot drive is refused here. Every step below is handed
   this record rather than reading the same two inputs again: a helper's own read cannot see a flag the line put first,
   because `runArguments` reads the first word as the step (`bin/mvm-guest-options.ts`).
   */
  const backend = resolveGuestBackend({
    raw: guestBackendWordOf({ argv, },),
    env: process.env,
  },);
  /**
   The machine this call names and the folder its logs go in.
   */
  const chosen: GuestFacts = {
    name: options.name,
    logDir: DEFAULT_LOG_DIR,
  };
  await mkdir(
    chosen.logDir,
    {
      recursive: true,
      mode: FOLDER_MODE,
    },
  );
  if (options.step === 'destroy') {
    return await destroyTheMachinesOfTheRound({
      chosen,
      backend,
    },);
  }
  // The commit source is decided before any machine is made: an unpushed commit is refused here, and a remote that
  // does not answer answers the old archive push with one line.
  /**
   The commit source this call uses, fetched from its remote or pushed as an archive.
   */
  const source = commitSource ?? await commitSourceOf({ root, },);
  if (source.kind === 'push')
    console.error(`git-policy rented machine: ${source.reason}`,);
  // The watch is kept from before the first step, because an interrupt can arrive while a create or a preparation is
  // the only thing running.
  /**
   The watch every interrupt of this call is answered by, taken away as this call ends.
   */
  using _watch = announceTheMachineOnInterrupt({
    name: chosen.name,
    removeWords: backend.mvmArgumentWords,
  },);
  await makeTheMachineWhenNoneIsListed({
    chosen,
    backend,
  },);
  /**
   The word every log of this call on the machine carries, so two calls of one machine write two sets of logs.
   */
  const callToken = callTokenOf();
  console.error(`git-policy rented machine: preparing '${chosen.name}', whose log of this call is ${backend.guestSharedFolder}/${prepareLogOf({ callToken, },)}`,);
  await prepareTheMachine({
    chosen,
    backend,
    callToken,
  },);
  if (source.kind === 'fetch')
    console.error(`git-policy rented machine: checking out commit ${source.commit} on '${chosen.name}'`,);
  /**
   The source after the machine tried the fetch: a failed fetch becomes the archive path with its one reason line.
   */
  const preparedSource: RentedCommitSource = ((source.kind === 'fetch') && !(await fetchTheCommitInTheMachine({
    chosen,
    backend,
    fetched: source,
    callToken,
  },)))
    ? {
      kind: 'push',
      reason: `the machine could not fetch commit ${source.commit} from the remote, so this call pushes the worktree snapshot as before`,
    }
    : source;
  if ((source.kind === 'fetch') && (preparedSource.kind === 'push'))
    console.error(`git-policy rented machine: ${preparedSource.reason}`,);
  if (preparedSource.kind === 'push') {
    console.error('git-policy rented machine: pushing the worktree snapshot',);
    await pushTheWorktreeSnapshot({
      chosen,
      root,
    },);
  }
  console.error(`git-policy rented machine: running ${options.step} on '${chosen.name}', whose log of this call is ${backend.guestSharedFolder}/${actionLogOf({
    action: options.step,
    callToken,
  },)}`,);
  /**
   The status the action's own `cargo` line exited with.
   */
  const status = await runTheAction({
    chosen,
    action: options.step,
    backend,
    filterWords: options.filterWords,
    callToken,
    ...(preparedSource.kind === 'fetch' ? { fetchedCommit: preparedSource, } : {}),
  },);
  /**
   The highest memory the machine's own `/proc/meminfo` showed in use while the action ran.
   */
  const peak = await peakMemoryOfTheMachine({
    chosen,
    backend,
  },);
  if (peak.found)
    console.error(`git-policy rented machine: '${chosen.name}' had ${String(peak.peakMib,)} MiB in use at its highest, from its own /proc/meminfo, sampled once a second`,);
  console.error(`git-policy rented machine: '${chosen.name}' stands with its build folder, so the next call compiles only what changed; delete it with: ${deleteRequestOf({
    name: chosen.name,
    removeWords: backend.mvmArgumentWords,
  },)}`,);
  return status;
}

//endregion The call

if (import.meta.main) {
  try {
    /**
     The words the command line gave this script.
     */
    const argv = process.argv
      .slice(2,);
    process.exitCode = await main({ argv, },);
  }
  catch (error) {
    console.error(caughtValueStack(error,),);
    process.exitCode = 1;
  }
}
