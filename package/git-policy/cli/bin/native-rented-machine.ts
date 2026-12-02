/**
 One round's everyday command, run on a rented machine instead of on this workstation.

 The wrapper crate's build holds 2.6 to 4.8 GiB, and on 2026-11-30 up to twenty of them ran at once on the one machine
 every round shares, which kept its memory full for hours
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`, "Demanding work
 goes to rented machines, the firewall is opened beforehand, and paused rounds resume by search"). The project's answer
 is that a round's check, clippy and tests run on a rented machine; this script is the round's one command for each of
 them:

 ```sh
 # package/git-policy/cli: one command per action, with the machine's name after it
 mise run //package/git-policy/cli:native:rented:check -- zh-r1
 mise run //package/git-policy/cli:native:rented:clippy -- zh-r1
 mise run //package/git-policy/cli:native:rented:test -- zh-r1 <test name filter>
 mise run //package/git-policy/cli:native:rented:test:binary -- zh-r1 <test name filter>
 mise run //package/git-policy/cli:native:rented:destroy -- zh-r1
 ```

 A call makes the machine when no machine of that name is listed, prepares it once, pushes this worktree's snapshot and
 runs the action's `cargo` line, sending the machine's own output to this call's output as it arrives and ending with
 the action's exit status. The machine's build folder outlives the call, so a second call compiles only what changed,
 and `destroy` takes the machine away. A call that is interrupted says which machine stands and the line that deletes
 it.

 The machine is made and taken away by the guest recipe this package already borrows for its guest arms
 (`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`): its `create` refuses a name a listing already
 holds and removes a machine its own create could not finish, and its `destroy` waits until the provider's listing lets
 the machine go. Its `prepare` is not this crate's preparation, because it builds OpenZFS; see
 `bin/native-rented-machine-prepare.ts` for what a rented machine installs instead and what is left out.

 Unapproved and non-final: the owner declares completion.
 */
import { caughtValueStack, } from '@monochromatic-dev/caught-value-core/ts';
import {
  randomBytes,
} from 'node:crypto';
import {
  mkdir,
} from 'node:fs/promises';
import { resolve, } from 'node:path';

import {
  FOLDER_MODE,
  HOST_COMMAND_TIMEOUT_MS,
} from './mvm-guest-bounds.ts';
import {
  type GuestBackend,
  guestBackend,
  guestBackendWordOf,
  resolveGuestBackend,
} from './mvm-guest-backend.ts';
import { startDetachedGuestScript, } from './mvm-guest-detached-script.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import { recipe as runRecipeStep, } from './mvm-guest-host-command.ts';
import { runGuestRecipeStep, } from './mvm-guest-recipe-step.ts';
import { captureHostCommand, } from './mvm-guest-step-command.ts';
import {
  type MemoryPeak,
  type RentedAction,
  actionScriptOf,
  cargoWordsOf,
  peakMemoryOfSamples,
  samplesReadWordsOf,
} from './native-rented-machine-command.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import {
  machineListing,
  refusalOfAListingThatCouldNotBeRead,
} from './native-rented-machine-listing.ts';
import {
  announceTheMachineOnInterrupt,
  deleteRequestOf,
} from './native-rented-machine-interrupt-notice.ts';
import { followGuestLog, } from './native-rented-machine-log-follow.ts';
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
 What one command line asks this script to do: one action, or the removal of the machine.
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
 The prefix of the log one call's action writes inside the machine's shared folder.

 The name a call writes is the prefix, the action and that call's own token (`{@link actionLogOf}`): the machine's
 folder outlives many calls, and a name one call alone can be at is what keeps two calls from reading each other's lines
 and each other's status line (issue 6863).
 */
const ACTION_LOG_PREFIX = 'rented-action';

/**
 The prefix of the log one call's shared preparation writes inside the machine's shared folder.

 The preparation runs for every call, not once per machine, so two calls of one machine prepare at once and would read
 each other's status line the same way an action's log did (`{@link prepareLogOf}`).
 */
const PREPARE_LOG_PREFIX = 'rented-prepare';

/**
 The bytes of one call's token, which is the part of a log's name only that call has.

 Sixteen bytes is 128 random bits, so no two calls of a machine, of a worktree or of the whole project share a word; the
 token is written as hex, which every shell and every file system reads as one word.
 */
const CALL_TOKEN_BYTES = 16;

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
   The machine the call names, which every step of the call reaches and no other.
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
 withoutTheBackendWord({ words: ['--backend', 'ovh', 'zh-r1'] }); // ['zh-r1']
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
 rentedOptionsOf({ argv: ['check', '--backend', 'ovh', 'zh-r1'] }); // { step: 'check', name: 'zh-r1', filterWords: [] }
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

//region The names one call's logs have on the machine

/**
 The word that tells one call from every other call, in the names of the logs it writes.

 A machine's shared folder outlives many calls: a round's second call finds it as the first left it, and another round
 may adopt the same machine. So the one thing that makes a log a call's own is a word only that call has, which is this
 token: 128 random bits, written as hex, so it is one word to every shell and one name to every file system.

 @returns the token this call's logs carry

 @example
 ```ts
 const callToken = callTokenOf(); // '9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f'
 ```
 */
export function callTokenOf(): string {
  return randomBytes(CALL_TOKEN_BYTES,)
    .toString('hex',);
}

/**
 The log one call's action writes inside the machine's shared folder.

 The action is in the name so a person who reads a machine's folder knows what the file holds, and the call's own token
 is in it so no other call of this machine shares the path: two calls of one action write two files, and a call reads
 only the file its own step wrote.

 @param action - the action the call runs

 @param callToken - the word this call alone has

 @returns the log's name inside the machine's shared folder

 @example
 ```ts
 actionLogOf({ action: 'clippy', callToken: '9f2c' }); // 'rented-action-clippy-9f2c.log'
 ```
 */
export function actionLogOf({
  action,
  callToken,
}: {
  readonly action: RentedAction;
  readonly callToken: string;
},): string {
  return `${ACTION_LOG_PREFIX}-${action}-${callToken}.log`;
}

/**
 The log one call's shared preparation writes inside the machine's shared folder.

 The preparation runs for every call rather than once per machine, so two calls of one machine prepare at once, and each
 reads its own log's status line rather than the other's.

 @param callToken - the word this call alone has

 @returns the log's name inside the machine's shared folder

 @example
 ```ts
 prepareLogOf({ callToken: '9f2c' }); // 'rented-prepare-9f2c.log'
 ```
 */
export function prepareLogOf({ callToken, }: { readonly callToken: string; },): string {
  return `${PREPARE_LOG_PREFIX}-${callToken}.log`;
}

//endregion The names one call's logs have on the machine

//region Reading the machine back

/**
 The samples file's own text, read out of the machine.

 @param chosen - the machine the call drives

 @returns one memory reading per line, as the machine wrote them

 @example
 ```ts
 const text = await readTheSamples({ chosen });
 ```
 */
async function readTheSamples({ chosen, }: { readonly chosen: GuestFacts; },): Promise<string> {
  /**
   The backend this call drives, which decides where the samples file is.
   */
  const backend = guestBackend();
  return await captureHostCommand({
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'exec',
      chosen.name,
      '--',
      ...samplesReadWordsOf(),
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
}

/**
 The memory one call's action read from the machine's own `/proc/meminfo` at its highest, in MiB.

 @param chosen - the machine the call drives

 @param readSamples - how the samples are read back, which a control replaces to read a fixture

 @returns the highest reading, or that the machine answered nothing

 @example
 ```ts
 const peak = await peakMemoryOfTheMachine({ chosen });
 ```
 */
export async function peakMemoryOfTheMachine({
  chosen,
  readSamples = readTheSamples,
}: {
  readonly chosen: GuestFacts;
  readonly readSamples?: (page: { readonly chosen: GuestFacts; },) => Promise<string>;
},): Promise<MemoryPeak> {
  return peakMemoryOfSamples({ text: await readSamples({ chosen, },), },);
}

/**
 Write the machine's own lines to this call's standard output as they arrive.

 @param text - the whole lines a page held

 @example
 ```ts
 writeToThisCall('compiling one\n');
 ```
 */
function writeToThisCall(text: string,): void {
  process.stdout
    .write(text,);
}

//endregion Reading the machine back

//region The steps of one call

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
  return {
    ...backend,
    rootWords: [
      ...backend.rootWords,
      'runuser',
      '--user',
      RENTED_MACHINE_ACCOUNT,
      '--',
    ],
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
 const status = await runInTheMachine({ chosen, script: prepareScriptOf({ pins }), log: prepareLogOf({ callToken: callTokenOf() }), timeoutMilliseconds: 1_800_000 });
 ```
 */
export async function runInTheMachine({
  chosen,
  script,
  log,
  timeoutMilliseconds,
  backend = guestBackend(),
}: {
  readonly chosen: GuestFacts;
  readonly script: string;
  readonly log: string;
  readonly timeoutMilliseconds: number;
  readonly backend?: GuestBackend;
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
  },);
}

/**
 Prepare one machine once: the packages this crate's build needs and the toolchain this repository pins.

 @param chosen - the machine the call drives and its host-side log folder

 @param callToken - the word this call alone has, which its preparation's log carries

 @throws RentedMachineError when the preparation exited nonzero, naming the machine and its log

 @example
 ```ts
 await prepareTheMachine({ chosen });
 ```
 */
export async function prepareTheMachine({
  chosen,
  callToken = callTokenOf(),
}: {
  readonly chosen: GuestFacts;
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
    script: prepareScriptOf({ pins, },),
    log,
    timeoutMilliseconds: PREPARE_TIMEOUT_MS,
  },);
  if (status !== 0) {
    /**
     The backend this call drives, whose words the deletion line spells.
     */
    const backend = guestBackend();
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

 @returns the status the action exited with

 @example
 ```ts
 const status = await runTheAction({ chosen, action: 'check' });
 ```
 */
export async function runTheAction({
  chosen,
  action,
  filterWords = [],
  callToken = callTokenOf(),
}: {
  readonly chosen: GuestFacts;
  readonly action: RentedAction;
  readonly filterWords?: readonly string[];
  readonly callToken?: string;
},): Promise<number> {
  /**
   The backend this call drives, which decides where the pushed archive sits.
   */
  const backend = guestBackend();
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
    },),
    log: actionLogOf({
      action,
      callToken,
    },),
    timeoutMilliseconds: ACTION_TIMEOUT_MS,
  },);
}

/**
 Make the machine when none of this name is listed, and leave every other call's machine alone.

 A listing that could not be read is an answer of its own and never a listing that names no machine: the provider
 answered, `mvm` failed, and this call has nothing to say about which machines stand. So it refuses, says what the
 listing said, and creates nothing, which is what the record of issue 6829 asks for: a call whose listing met a 500
 tried to make the machine it already had, and ended on the recipe's `already exists` guard with no provider named
 anywhere in its output.

 @param chosen - the machine the call names and its host-side log folder

 @param backend - the backend whose listing answers and whose recipe step creates, which a control hands in

 @param createWords - the words the recipe's `create` step takes beside the machine's name and log folder, which is where
   a caller chooses what the machine is made from; a call that names none leaves the recipe's own default

 @returns whether this call made the machine

 @throws RentedMachineError when the listing could not be read, which creates nothing

 @throws RentedMachineError when the recipe's create step refused, which removes what it asked a provider for

 @example
 ```ts
 const made = await makeTheMachineWhenNoneIsListed({ chosen });
 ```
 */
export async function makeTheMachineWhenNoneIsListed({
  chosen,
  backend = guestBackend(),
  createWords = [],
}: {
  readonly chosen: GuestFacts;
  readonly backend?: GuestBackend;
  readonly createWords?: readonly string[];
},): Promise<boolean> {
  /**
   What the backend's listing says about this call's machine.
   */
  const listing = await machineListing({
    chosen,
    backend,
  },);
  if (listing.kind === 'unreadable') {
    throw new RentedMachineError(refusalOfAListingThatCouldNotBeRead({
      name: chosen.name,
      listing,
    },),);
  }
  if (listing.kind === 'listed') {
    console.error(`git-policy rented machine: '${chosen.name}' is listed already, so this call uses it`,);
    return false;
  }
  console.error(`git-policy rented machine: making '${chosen.name}'`,);
  await runGuestRecipeStep({
    name: chosen.name,
    logDirectory: chosen.logDir,
    step: 'create',
    extraArgumentWords: createWords,
  },);
  return true;
}

//endregion The steps of one call

//region The call

/**
 Run one call of a rented machine and answer the status it ends with.

 @param argv - the words after the script's path

 @returns the action's own exit status, and zero for a `destroy`

 @throws RentedMachineError when the call cannot go on, which names the machine and what a person does next

 @example
 ```ts
 const status = await main({ argv: ['check', 'zh-r1'] });
 ```
 */
export async function main({ argv, }: { readonly argv: readonly string[]; },): Promise<number> {
  /**
   What this call was asked for.
   */
  const options = rentedOptionsOf({ argv, },);
  /**
   The backend this call drives, read from this call's own words and the environment before anything reaches a
   provider, so a call that names none or names one this package cannot drive is refused here. The steps below read the
   same two inputs the same way (`bin/mvm-guest-backend.ts`), and in a run of this script the words are its own.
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
    await runRecipeStep({
      chosen,
      step: 'destroy',
    },);
    console.error(`git-policy rented machine: '${chosen.name}' is destroyed and nothing of it is left`,);
    return 0;
  }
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
    callToken,
  },);
  console.error('git-policy rented machine: pushing the worktree\'s snapshot',);
  await pushTheWorktreeSnapshot({
    chosen,
    root: WORKTREE_ROOT,
  },);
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
    filterWords: options.filterWords,
    callToken,
  },);
  /**
   The highest memory the machine's own `/proc/meminfo` showed in use while the action ran.
   */
  const peak = await peakMemoryOfTheMachine({ chosen, },);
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
