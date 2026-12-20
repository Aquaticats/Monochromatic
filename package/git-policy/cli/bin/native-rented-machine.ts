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
 pants --no-pantsd run //package/git-policy/cli:native.rented.check -- sample-r1
 pants --no-pantsd run //package/git-policy/cli:native.rented.clippy -- sample-r1
 pants --no-pantsd run //package/git-policy/cli:native.rented.test -- sample-r1 <test name filter>
 pants --no-pantsd run //package/git-policy/cli:native.rented.test.binary -- sample-r1 <test name filter>
 pants --no-pantsd run //package/git-policy/cli:native.rented.destroy -- sample-r1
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
import { mkdir, } from 'node:fs/promises';

import { FOLDER_MODE, } from './mvm-guest-bounds.ts';
import {
  guestBackendWordOf,
  machineProviderNameOf,
  resolveGuestBackend,
} from './mvm-guest-backend.ts';

import type { GuestFacts, } from './mvm-guest-guest-facts.ts';

import {
  type RentedCommitSource,
  commitSourceOf,
} from './native-rented-commit-source.ts';
import { makeTheMachineWhenNoneIsListed, } from './native-rented-machine-create-of-the-round.ts';
import { peakMemoryOfTheMachine, } from './native-rented-machine-peak-memory.ts';

import { destroyTheMachinesOfTheRound, } from './native-rented-machine-destroy-of-the-round.ts';
import {
  announceTheMachineOnInterrupt,
  deleteRequestOf,
} from './native-rented-machine-interrupt-notice.ts';

import {
  actionLogOf,
  callTokenOf,
  prepareLogOf,
} from './native-rented-machine-log-names.ts';

import { pushTheWorktreeSnapshot, } from './native-rented-machine-worktree-snapshot.ts';
import {
  DEFAULT_LOG_DIR,
  WORKTREE_ROOT,
  rentedOptionsOf,
  fetchTheCommitInTheMachine,
  prepareTheMachine,
  runTheAction,
} from './native-rented-machine-the-machine-steps.ts';

export {
  type RentedStep,
  type RentedOptions,
  RENTED_STEPS,
  ACTION_TIMEOUT_MS,
  DEFAULT_LOG_DIR,
  rentedOptionsOf,
  asTheAccount,
  runInTheMachine,
  fetchTheCommitInTheMachine,
  prepareTheMachine,
  runTheAction,
} from './native-rented-machine-the-machine-steps.ts';

//region The steps of one call

/**
 The step that makes one round's machine, which stands in `bin/native-rented-machine-create-of-the-round.ts` and is named
 here because the rented gate's call makes its machine through this module's name.

 {@inheritDoc makeTheMachineWhenNoneIsListed}
 */
export { makeTheMachineWhenNoneIsListed, } from './native-rented-machine-create-of-the-round.ts';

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
  logDir = DEFAULT_LOG_DIR,
  callToken: givenCallToken,
}: {
  readonly argv: readonly string[];
  readonly root?: string;
  readonly commitSource?: RentedCommitSource;
  readonly logDir?: string;
  readonly callToken?: string;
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
    logDir,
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
    providerOf: function providerOfTheMachine(): string {
      return machineProviderNameOf({
        backend,
        name: chosen.name,
      },);
    },
  },);
  await makeTheMachineWhenNoneIsListed({
    chosen,
    backend,
  },);
  /**
   The word every log of this call on the machine carries, so two calls of one machine write two sets of logs.
   */
  const callToken = givenCallToken ?? callTokenOf();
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
  const preparedSource: RentedCommitSource = ((source.kind === 'fetch') && (!(await fetchTheCommitInTheMachine({
    chosen,
    backend,
    fetched: source,
    callToken,
  },))))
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
