/**
 The cleanup one wrapper branch check runs after its steps: destroy both machine slots' prefixes and list each prefix
 again to prove no machine of the round stands.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { HOST_COMMAND_TIMEOUT_MS, } from './mvm-guest-bounds.ts';
import type { GuestBackend, } from './mvm-guest-backend.ts';
import { namesOfThePrefixInAListing, } from './mvm-guest-listing.ts';
import { runGateCommand, } from './native-gate-run.ts';
import { maskMachineText, } from './native-rented-branch-mask.ts';
import type { RentedTaskRunner, } from './native-rented-branch-task.ts';
import type { BranchEnvironment, } from './native-rented-branch-worktree.ts';

/**
 How many trailing characters of a prefix listing the check prints after the destroys.
 */
const LISTING_TAIL_WIDTH = 160;

/**
 The state the cleanup leaves for the check's landing decision.
 */
export type CleanupState = {
  /**
   Whether both listings answered and named no machine of either prefix.
   */
  proved: boolean;
};

/**
 One prefix's listing after the destroys, as the provider answered it and as the tool's cut reads it.

 The listing is asked through the backend the branch check resolved, with the backend's own words and variable, so a
 round that ran through `local-beam-gcloud` reads every provider of the chain and its rows name the provider after the
 state.

 @param prefix - the two letters and the hyphen

 @param repositoryRoot - the main checkout the command runs in

 @param environment - the environment `mvm` runs with

 @param backend - the backend the branch check resolved from its environment

 @returns the status, the raw combined output, and every machine name the listing held under the prefix

 @example
 ```ts
 const listed = await listPrefixOf({ prefix: 'ab-', repositoryRoot: '/repo', environment: process.env, backend: GUEST_BACKENDS.ovh, });
 ```
 */
export async function listPrefixOf({
  prefix,
  repositoryRoot,
  environment,
  backend,
}: {
  readonly prefix: string;
  readonly repositoryRoot: string;
  readonly environment: BranchEnvironment;
  readonly backend: GuestBackend;
},): Promise<{
  readonly status: number;
  readonly output: string;
  readonly names: readonly string[];
}> {
  /**
   What `mvm <backend words> list --prefix <prefix>` answered.
   */
  const answer = await runGateCommand({
    program: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'list',
      '--prefix',
      prefix,
    ],
    deadlineMilliseconds: HOST_COMMAND_TIMEOUT_MS,
    environment: {
      ...environment,
      MVM_BACKEND: backend.kind,
    },
    workingDirectory: repositoryRoot,
  },);
  return {
    status: answer.status,
    output: `${answer.stdout}${answer.stderr}`,
    names: answer.status === 0
      ? namesOfThePrefixInAListing({
        listing: answer.stdout,
        prefix,
      },)
      : [],
  };
}

/**
 Destroy both machine slots' prefixes and list both prefixes after, as one disposable cleanup.

 @param worktree - the branch's worktree, where the rented destroy runs

 @param repositoryRoot - the main checkout the listings run in

 @param machines - the two machine slots' prefixed names

 @param letters - the lint machine's two letters

 @param testLetters - the test machine's two letters

 @param environment - the environment the commands run with

 @param backend - the backend the branch check resolved from its environment

 @param runTask - how one rented task is run

 @param print - where the destroy and listing lines go

 @param state - the state whose `proved` the two listings decide

 @returns a disposable whose end destroys the machines and lists the prefixes

 @example
 ```ts
 const state = { proved: true, };
{
  await using _cleanup = machineCleanupOf({ worktree: '/work', repositoryRoot: '/repo', machines: { r1: 'ab-r1', r2: 'cd-r2', }, letters: 'ab', testLetters: 'cd', environment: process.env, backend: GUEST_BACKENDS.ovh, runTask, print: console.log, state, });
}
 ```
 */
export function machineCleanupOf({
  worktree,
  repositoryRoot,
  machines,
  letters,
  testLetters,
  environment,
  backend,
  runTask,
  print,
  state,
}: {
  readonly worktree: string;
  readonly repositoryRoot: string;
  readonly machines: {
    readonly r1: string;
    readonly r2: string
  };
  readonly letters: string;
  readonly testLetters: string;
  readonly environment: BranchEnvironment;
  readonly backend: GuestBackend;
  readonly runTask: RentedTaskRunner;
  readonly print: (line: string,) => void;
  readonly state: CleanupState;
},): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      /* oxlint-disable eslint/no-await-in-loop -- the destroy and listing steps of the two prefixes run one after another so each line stands beside the machine or prefix it names */
      for (const slot of [
        'r1',
        'r2',
      ] as const) {
        // Every machine of both prefixes is destroyed even when a step failed or threw, as the scratch script's own
        // finally did, so no machine bills after the check ends.
        /**
         What the destroy call answered.
         */
        const destroyed = await runTask({
          worktree,
          backend,
          action: 'destroy',
          slot,
          machine: machines[slot],
          filterWords: [],
          environment,
        },);
        print(`destroy ${slot} exit ${String(destroyed.status,)}`,);
      }
      for (const prefix of [
        `${letters}-`,
        `${testLetters}-`,
      ]) {
        /**
         What the prefix's listing answered.
         */
        const listed = await listPrefixOf({
          prefix,
          repositoryRoot,
          environment,
          backend,
        },);
        print(`listing after on the ${backend.kind} backend: ${maskMachineText({
          text: listed.output,
          letters,
          testLetters,
        },)
          .trim()
          .slice(-LISTING_TAIL_WIDTH,)}`,);
        if ((listed.status !== 0) || (listed.names
          .length
          > 0))
          state.proved = false;
      }
      /* oxlint-enable eslint/no-await-in-loop */
    },
  };
}
