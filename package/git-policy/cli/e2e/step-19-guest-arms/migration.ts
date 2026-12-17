/**
 Plan step 19's migration and its rollback, run by `doc/runbook/zfs-checkout-migration-and-boot-setup.md`'s own steps on a
 layout the guest can throw away: its own pool, its own home dataset, a real Git history with a linked worktree at the
 checkout path, and one dataset mounted inside it.

 Each step runs as root in the disposable guest and records the commands and their answers.
 The guest must have its boot layout and checkout record. The migration pool and paths must be unused.
 Rollback keeps the migration pool, its home snapshot and both images for inspection until guest disposal.

 The runbook's unit writer takes `--replace` here because this guest already serves another checkout.
 The driver saves the boot plan before the switch, checks the manager's live checkout on each side,
 and restores the saved files and mount dependencies before it unmounts the temporary checkout.

 After that step and before the page's rollback, one step reads what a person would read next: the report the installed
 program's own `doctor` prints with the migrated checkout as its working directory, the section's marker line, one line
 per check in the design's order, the boot setup's line and the checkout's own dataset line. Each claim is printed as one
 `STEP19-MIGRATION-DOCTOR` line, and the driver refuses a log that lacks one, so a section that printed less is a failed
 run rather than a green one whose lines nobody counted
 (`package/git-policy/cli/SPEC.md`, "The ZFS route's checks"; rule `TRV`).

 The driver can plant faults named by `STEP19_MIGRATION_DOCTOR_FAULT` in its own environment and put them back before
 the step ends: a configuration naming the boot layout's checkout instead of the migrated one, the checkout record taken
 away before `doctor` runs, and one check's line dropped from the section by a build of this crate with that line removed.
 The faults exist so the reading is shown able to fail, and they change nothing a release run does: a run that names no
 fault plants none.

 After that reading and before the page's rollback, one step takes the page's own verification of the covered entry: the
 checkout is unmounted and the visible directory must be empty. Run `doctor` from a separate repository on the home
 dataset to check the immutable flag. Mount the checkout again before the rollback. A run may
 plant one fault there, named by `STEP19_MIGRATION_UNMOUNTED_FAULT`: the flag is cleared with `chattr -i` before the reading
 and set back with `chattr +i` in the same step, and the line must answer `finding: immutable:`.

 @example
 ```ts
 await migrateAndRollBack({ chosen });
 ```
 */

import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';

import { guest, } from '../../bin/mvm-guest-script.ts';

import { installThePlan, } from './boot.ts';

import {
  checkoutPath,
  fixtureRoot,
  installedProgram,
  migrationImage,
} from './fixture.ts';
import { requireFreshPool, } from './layout.ts';

import {
  migrationCheckout,
  migrationHomeDataset,
  migrationHomePath,
  migrationNested,
  migrationPool,
  migrationStaging,
} from './migration-layout-names.ts';

import {
  requireLoadedCheckout,
  theNestedMountPath,
  shellHeader,
  steps,
  migrationStepTimeoutMilliseconds,
  runTheSteps,
} from './migration-the-migration-steps.ts';

/**
 Run the migration alone with the installed handler or as part of the reboot tests.

 @param chosen - guest and log folder for this run

 @param bootPlan - use the reboot harness only for a run that exercises the reboot fixtures

 @returns every step's log, in the order the steps ran

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await migrateAndRollBack({ chosen });
 ```
 */
export async function migrateAndRollBack({
  chosen,
  bootPlan = 'installed',
}: {
  readonly chosen: GuestFacts;
  readonly bootPlan?: 'installed' | 'reboot';
},): Promise<readonly string[]> {
  /**
   Reserve the disposable home before changing any installed units.
   */
  const laidOut = await layOutTheDisposableHome({ chosen, },);
  /**
   The boot plan the page will replace and read back.
   */
  const installed = bootPlan === 'reboot'
    ? await installThePlan({ chosen, },)
    : await guest({
      chosen,
      script: [
        ...shellHeader,
        // No replacement here. A standalone run must preserve any unrecognized service files.
        `${installedProgram} monochromatic-git-policy-cli zfs-root write-boot-units --checkout ${checkoutPath}`,
        'systemctl daemon-reload',
        ...requireLoadedCheckout(checkoutPath,),
      ].join('\n',),
      log: 'guest-step19-migration-existing-checkout.log',
      timeoutMilliseconds: migrationStepTimeoutMilliseconds,
    },);
  return await runTheSteps({
    chosen,
    remaining: steps,
    said: [
      laidOut,
      installed,
    ],
  },);
}

/**
 The layout the page moves: a home dataset with a real Git history and a linked worktree at the checkout path, and one
 dataset mounted inside it.

 The source's `status` is written before the copy so the page's own comparison has something to compare against.

 @param chosen - the run's guest and log folder

 @returns the layout step's log

 @throws GuestDriverError naming the command that refused

 @example
 ```ts
 await layOutTheDisposableHome({ chosen });
 ```
 */
export async function layOutTheDisposableHome({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<string> {
  return await guest({
    chosen,
    script: [
      ...shellHeader,
      'set -x',
      ...requireFreshPool({
        name: migrationPool,
        paths: [
          migrationImage,
          migrationHomePath,
          migrationStaging,
        ],
      },),
      `if ! test -d ${fixtureRoot} || test -L ${fixtureRoot}; then`,
      `  echo 'The boot fixture needs its own directory at ${fixtureRoot}. Inspect the layout step.' >&2`,
      '  exit 1',
      'fi',
      `mkdir ${migrationHomePath}`,
      // The boot folder is shared. Reserve the image without truncating a file that appeared during setup.
      `(set -C; : > ${migrationImage})`,
      `truncate --size 1G ${migrationImage}`,
      `zpool create -O mountpoint=none ${migrationPool} ${migrationImage}`,
      `zfs create -o mountpoint=none ${migrationPool}/ROOT`,
      `zfs create -o mountpoint=none ${migrationPool}/ROOT/cos`,
      `zfs create -o mountpoint=${migrationHomePath} ${migrationHomeDataset}`,
      `mkdir --parents ${migrationCheckout}`,
      `git -C ${migrationCheckout} init --quiet --initial-branch=main`,
      `printf 'a tracked line\\n' > ${migrationCheckout}/tracked.txt`,
      `mkdir --parents ${migrationCheckout}/.claude/worktrees`,
      `git -C ${migrationCheckout} add tracked.txt`,
      `git -C ${migrationCheckout} -c user.name=step19 -c user.email=step19@example.invalid commit --quiet -m 'the tree the migration moves'`,
      `git -C ${migrationCheckout} worktree add --quiet --detach .claude/worktrees/linked`,
      `printf '/.ignored-local\\n' >> ${migrationCheckout}/.git/info/exclude`,
      `printf 'ignored local copy\\n' > ${migrationCheckout}/.ignored-local`,
      `printf 'uncommitted edit\\n' >> ${migrationCheckout}/tracked.txt`,
      `printf 'linked edit\\n' >> ${migrationCheckout}/.claude/worktrees/linked/tracked.txt`,
      // Reloading the boot plan can start zfs-mount.service between layout and inventory.
      // Only an explicit mount should bring this fixture back after the initial unmount.
      `zfs create -o canmount=noauto -o mountpoint=${theNestedMountPath} ${migrationNested}`,
      `zfs mount ${migrationNested}`,
      `printf 'the nested dataset answers\\n' > ${migrationCheckout}/package/vm-builder-output/cli-output.txt`,
      // The nested dataset is unmounted before the page's steps, because the copy must not cross into it and the page's
      // own V4 answer mounts it again by a unit ordered after the gate.
      `zfs unmount ${migrationNested}`,
      `git -C ${migrationCheckout} status --porcelain=v1 --untracked-files=all --ignored=matching`,
      `zfs list -H -o name,mountpoint,mounted -r ${migrationPool}`,
      `echo "STEP19-MIGRATION laid-out=${migrationCheckout}"`,
    ].join('\n',),
    log: 'guest-step19-migration-layout.log',
    timeoutMilliseconds: 600_000,
  },);
}
