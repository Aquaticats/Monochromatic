// Check the guest's own evidence rules with passing logs, incomplete logs and deliberate false positives.
// Run with the binding's test:tooling task or node e2e/the-zfs-worktree-add-logs.check.ts.

import { rejects, } from 'node:assert/strict';
import { execFile, } from 'node:child_process';
import { writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';

import { checkAddLog, } from './fixture.run-the-zfs-worktree-add-tests.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';

//region The log shape emitted by the guest's nextest with output capture off

/**
 A test name and its binary finish each nextest result row.
 */
const prefix = '        PASS [   0.006s] (10/10) monochromatic-git-policy-cli::native_binary zfs_add_guest::';

/**
 A passing checkout run also explains which arms have to run separately.
 */
const checkout = [
  `${prefix}a_dirty_checkout_is_restored_to_the_commit_the_add_asks_for`,
  `${prefix}a_full_pool_at_the_snapshot_leaves_the_claim_the_slot_and_the_registration`,
  `${prefix}a_kill_at_each_phase_leaves_that_state_and_the_next_add_resumes`,
  `${prefix}grants::every_withheld_permission_refuses_or_warns_as_the_record_says`,
  `${prefix}grants::the_whole_delegation_prints_no_line`,
  `${prefix}grants::the_adds_writes_succeed_for_the_account_with_each_removal_permission_withheld`,
  `${prefix}the_add_makes_a_verified_clone_and_a_second_add_refuses`,
  'UNRUN the boot arm is split across a reboot or a power cut',
  'UNRUN the power-loss arm is split across a reboot or a power cut',
  'UNRUN the delegated account arm: CLI_GIT_ZFS_ADD_ACCOUNT_ARM is unset',
] as const;

/**
 The delegated arm can return success after printing UNRUN even though it never added a worktree.
 */
const account = 'grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy';

/**
 The one row the account invocation needs.
 */
const added = `${prefix}${account}`;

/**
 The message from a test outside the named guest.
 */
const skipped = 'SKIP binary_zfs_add_guest: CLI_GIT_ZFS_ADD_GUEST is unset';

//endregion The log shape emitted by the guest's nextest with output capture off

//region Run the same checks the guest does, with a disposable log

/**
 Keep the subject's paths out of the developer's home.
 */
const { folder, } = await useTheHomeACheckWritesUnder({ name: 'zfs-add-logs', },);

/**
 Pass log content as data, including test output with quotes and shell metacharacters.
 */
const log = join(folder, 'guest log',);

/**
 Wait for the command and propagate a failing status.
 */
const run = promisify(execFile,);

/**
 Execute the recipe's log checks without a ZFS device.

 @param role - guest account whose evidence must be present

 @param lines - nextest output to check

 @throws Error when the guest command refuses the log or the fixture cannot run

 @example
 ```ts
 await check({ role: 'account', lines: [added] });
 ```
 */
async function check({ role, lines, }: {
  readonly role: 'checkout' | 'account';
  readonly lines: readonly string[];
},): Promise<void> {
  await writeFile(log, lines.join('\n',),);
  await run('sh', [
    '-eu',
    '-c',
    checkAddLog(role,).join('\n',),
  ], { env: { ...process.env, log, }, },);
}

await check({ role: 'checkout', lines: checkout, },);
for (const missing of checkout) {
  await rejects(check({
    role: 'checkout',
    lines: checkout.filter(row => row !== missing,),
  },), { code: 1, }, missing,);
}
await rejects(check({ role: 'checkout', lines: [ ...checkout, skipped, ], },), { code: 1, },);
await check({ role: 'account', lines: [ added, ], },);
for (const lines of [
  [ added, skipped, ],
  [ 'UNRUN the delegated account arm: CLI_GIT_ZFS_ADD_ACCOUNT_ARM is unset', added, ],
  [ `test zfs_add_guest::${account} ... ok`, ],
  [ `${added}_another_test`, ],
  [ ...checkout, ],
]) {
  await rejects(check({ role: 'account', lines, },), { code: 1, }, lines.join('\n',),);
}
console.log('ZFS add logs accepted the checkout and delegated runs and refused missing, skipped and misleading results.',);

//endregion Run the same checks the guest does, with a disposable log
