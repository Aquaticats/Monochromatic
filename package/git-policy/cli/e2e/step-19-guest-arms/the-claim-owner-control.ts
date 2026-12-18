/**
 The control issue 7036 asks for, run as root in a real guest:

 A removal's own writers make the staging claim and unmount request for a live attempt,
 the claim folders are chowned to another account,
 and the handler's removal-request check answers the request instead of refusing it.

 The library test runs as root here so its owner-mismatch fixture needs no newuidmap on this guest;
 it prints no marker of its own beyond libtest's one passing test line, which `runOneGuestTest` requires.

 @example
 ```ts
 await theClaimOwnerControl({ chosen });
 ```
 */

import type {
  GuestFacts,
} from '../../bin/mvm-guest-guest-facts.ts';

import { runOneGuestTest, } from './guest-test-run.ts';

/**
 The library test this arm runs, as libtest prints it.
 */
const claimOwnerTest =
  'removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::sweep_one_clone::tests::an_account_owned_claim_is_answered_by_a_handler_of_another_user';

/**
 Run the account-owned-claim control by its exact name in the guest.

 @param chosen - the run's guest and log folder

 @returns the guest's log for the one test

 @throws GuestDriverError when the test failed, did not run, or its log holds no passing line

 @example
 ```ts
 const pulled = await theClaimOwnerControl({ chosen });
 ```
 */
export async function theClaimOwnerControl({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  return await runOneGuestTest({
    chosen,
    test: claimOwnerTest,
    environment: [],
    log: 'guest-step19-claim-owner.log',
  },);
}
