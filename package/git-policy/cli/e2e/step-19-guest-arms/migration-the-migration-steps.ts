/**
 The migration steps and their nested-mount inventory.
 */

import type { GuestFacts, } from '../../bin/mvm-guest-guest-facts.ts';
import { requireMarkers, } from '../../bin/mvm-guest-arm-log.ts';
import { guest, } from '../../bin/mvm-guest-script.ts';
import {
  checkoutPath,
  installedProgram,
  openZfsLibrary,
  openZfsPath,
} from './fixture.ts';
import {
  checkoutRecord,
  configurationPath,
} from './layout.ts';
import { theDoctorReportStep, } from './migration-doctor-report.ts';
import {
  restoreBootPlan,
  saveBootPlan,
} from './migration-boot-plan.ts';
import {
  restoreTheOriginal,
  theCheckoutSwitchStep,
} from './migration-checkout-switch.ts';
import { theUnmountedEntryStep, } from './migration-unmounted-entry.ts';
import {
  migrationCheckout,
  migrationCheckoutDataset,
  migrationHomeDataset,
  migrationNested,
  migrationPool,
  migrationStaging,
} from './migration-layout-names.ts';
import type { MigrationStep, } from './migration-step.ts';

/**
 What:
  The command that writes the route's root-owned configuration naming the checkout this page's own acts migrated.
 Why:
  the file is the one the report's gather reads the route's layout from, and the page's root-owned-files step and the one
  fault that names another checkout both write it, so its text is stated once
  (`the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/the_route_layout.rs`, `the_routes_layout`).

 In TS you'd write (pseudocode):
 ```ts
 const writeTheMigratedConfiguration = `printf '{...}' > ${configurationPath}`;
 ```
 */
const writeTheMigratedConfiguration: string = `printf '{\\n  "cloneMounts": {\\n    "checkout": "${migrationCheckout}",\\n    "checkoutDataset": "${migrationCheckoutDataset}",\\n    "parent": "${migrationHomeDataset}/monochromatic-git-worktree-clone-datasets"\\n  }\\n}\\n' > ${configurationPath}`;

/**
 What:
  The page's own command that writes the boot setup's plan for the migrated checkout.
 Why:
  the mode refuses a file another writer left unless `--replace` is passed, and this guest's unit folder already holds the
  plan written for the boot layout's checkout (the boot arm's own `installThePlan`), which names another checkout and so
  differs from the plan this step builds. The page's line has no `--replace` because a person's machine holds no earlier
  plan; the flag is this guest's, and the command's own answer names it.

 In TS you'd write (pseudocode):
 ```ts
 const writeTheUnits = `${installedProgram} monochromatic-git-policy-cli zfs-root write-boot-units --checkout ${migrationCheckout} --replace`;
 ```
 */
const writeTheUnitsForTheMigratedCheckout: string = `${installedProgram} monochromatic-git-policy-cli zfs-root write-boot-units --checkout ${migrationCheckout} --replace`;

/**
 A preexisting service file can survive rollback even after Git and the checkout record look right.
 Ask the running manager which checkout would trigger the boot service.

 @param checkout - expected path for this phase of the switch

 @returns commands that refuse a stale dependency even if the service file looks correct

 @example
 ```ts
 requireLoadedCheckout();
 ```
 */
export function requireLoadedCheckout(checkout: string,): readonly string[] {
  return [
    'loaded_checkout=$(systemctl show --value --property=RequiresMountsFor reconcile-git-worktree-clone-mounts.service)',
    `test "$loaded_checkout" = "${checkout}"`,
  ];
}

/**
 The path the layout mounts the nested dataset at, inside the checkout, where the page's inventory must find it.
 */
export const theNestedMountPath: string = `${migrationCheckout}/package/vm-builder-output`;

/**
 The whole mount table the inventory reads, saved rather than piped because the guest's `sh` has no `pipefail`: a
 `findmnt` that failed in the page's pipeline would leave `jq` reading nothing and exiting zero.
 */
const theMountTablePath: string = '/root/step19-migration-mount-table.json';

/**
 The file the page's own selection is written to, which the readings below compare against.
 */
const theNestedMountsPath: string = '/root/step19-migration-nested-mounts.json';

/**
 The page's selection as the `jq` program its own line carries, so the readings below cannot disagree with the page.
 */
const selectTheCheckoutsMounts: string =
  '[.filesystems[] | select(.target == $root or (.target | startswith($root + "/")))]';

/**
 The line this step prints for its inventory, which the driver requires: a step that took no inventory is a failed run.
 */
const theNestedMountMarker: string = `STEP19-MIGRATION nested-mount=${migrationNested} at=${theNestedMountPath} type=zfs`;

/**
 What:
  The page's inventory of the checkout's nested mounts, taken for the fixture's own nested dataset: the page's corrected
  selection must answer precisely that dataset's row, and nothing once the dataset is detached.
 Why:
  this step's first read asked `findmnt --submounts <checkout>`, which prints no row and exits one when the path is not
  itself a mount, and the checkout is a folder on the home dataset until the page's own switch, so that read could not
  name the nested dataset it was asked for and the step that ignored its status reported an inventory it never took.
  The corrected page filters the whole mount table by path instead
  (`doc/runbook/zfs-checkout-migration-and-boot-setup.md`, "Record what is there", read at 2026-12-13T16:24:45+00:00),
  which is the read the design's inventory of nested mounts and required free space, and its "Preserve nested mounts
  separately", come from (`doc/planning/cli-git-zfs-worktree-design-proposal.md`, "One-time move and checkout boot
  protection"), and the dataset under the checkout is the one the decision puts under a control of its own
  (`doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`, "V4 and V9, nested datasets under the
  checkout").
  The layout detaches the nested dataset so the copy never crosses into it, so this step mounts it for the reading,
  requires its row, and detaches it again, which is the state the copy and its own status comparison need.
  `jq`, the tool the page's corrected line reads the table with, is installed by this step's own packages line.

 @returns commands that mount the nested dataset, require the corrected selection to answer precisely its row, and
 answer nothing for the same selection once the dataset is detached

 @example
 ```ts
 ...requireTheNestedMountInventory(),
 ```
 */
function requireTheNestedMountInventory(): readonly string[] {
  return [
    // The layout detaches the nested dataset before the page's steps so the copy never crosses it, and the page's
    // inventory is taken with the mounts a machine holds: this mounts it for the reading alone, and detaches it below.
    `zfs mount ${migrationNested}`,
    // The page's corrected read of what is there: the whole mount table, which `--submounts` never reached at a path
    // that is not a mount itself.
    `findmnt --list --json --output TARGET,SOURCE,FSTYPE > ${theMountTablePath}`,
    `jq --arg root ${migrationCheckout} '${selectTheCheckoutsMounts}' ${theMountTablePath} > ${theNestedMountsPath}`,
    `cat ${theNestedMountsPath}`,
    // Precisely the nested dataset's own row: one mount, at the layout's path, of this fixture's dataset, on ZFS.
    `jq --exit-status --arg target ${theNestedMountPath} --arg source ${migrationNested} 'length == 1 and .[0].target == $target and .[0].source == $source and .[0].fstype == "zfs"' ${theNestedMountsPath}`,
    // One character past the nested mount is no mount at all, so a selection that matched more than the path it was
    // given fails here instead of answering every row the table holds.
    `jq --exit-status --arg root ${theNestedMountPath}x '[.[] | select(.target == $root or (.target | startswith($root + "/")))] | length == 0' ${theNestedMountsPath}`,
    `zfs unmount ${migrationNested}`,
    // The same selection over the table read again with the dataset detached answers nothing: the reading is shown able
    // to tell a nested mount from none, and the copy finds the tree as the layout left it.
    `findmnt --list --json --output TARGET,SOURCE,FSTYPE > ${theMountTablePath}`,
    `jq --exit-status --arg root ${migrationCheckout} '${selectTheCheckoutsMounts} | length == 0' ${theMountTablePath}`,
    `echo "${theNestedMountMarker}"`,
  ];
}

/**
 The environment every step starts with.
 */
export const shellHeader: readonly string[] = [
  `export PATH=${openZfsPath}`,
  `export LD_LIBRARY_PATH=${openZfsLibrary}`,
  'set -eu',
];

/**
 What:
  The page's steps, in its own order, each with the one correction this run found: the checkout dataset is made at the
  staging mountpoint and not at the checkout path.
 Why:
  the page's "Create the two datasets" section made the dataset with `-o mountpoint=<the checkout path>`, which mounts it
  over the tree the "Copy the checkout" section still has to read, and that section then creates the same dataset again at
  a temporary mount point,
  which answers `dataset already exists`.
  The mountpoint moves in the page's own switch step, which is the only place a switch can happen.
 */
export const steps: readonly MigrationStep[] = [
  {
    name: 'before-anything',
    section: 'Before anything',
    commands: [
      ...requireLoadedCheckout(checkoutPath,),
      ...saveBootPlan,
      // The cached kernel image can run offline with these programs already installed.
      'if ! command -v jq >/dev/null || ! command -v lsof >/dev/null || ! command -v rsync >/dev/null; then',
      '  apt-get --option Acquire::Retries=2 --yes install jq lsof rsync > /root/step19-migration-packages.log 2>&1',
      'fi',
      // The page's step 1: a holder is a session to end first, so a holder stops the page rather than being forced.
      // lsof also exits 1 with a warning for an unreadable path. Only a silent 1 means no matches.
      'status=0',
      `holders=$(lsof +D "${migrationCheckout}" 2>&1) || status=$?`,
      String.raw`printf '%s\n' "$holders"`,
      'test "$status" = 1',
      'test -z "$holders"',
      'echo "STEP19-MIGRATION no-holder"',
      `git -C ${migrationCheckout} worktree list --porcelain`,
      // The page's inventory of the mounts under the checkout, required to find the fixture's nested dataset itself.
      ...requireTheNestedMountInventory(),
      `zfs list -H -o name,mountpoint,used,avail -r ${migrationHomeDataset}`,
      // The page's size estimate: `--apparent-size` counts the bytes the copy reads, where allocation alone answered a
      // sparse file's 512 bytes for a 1 MiB file (`doc/runbook/zfs-checkout-migration-and-boot-setup.md`, "Estimate how
      // much data the copy needs to read").
      `du --one-file-system --summarize --apparent-size --block-size=1 ${migrationCheckout}`,
    ],
    markers: [
      theNestedMountMarker,
    ],
  },
  {
    name: 'backup',
    section: 'Before anything',
    commands: [
      `zfs snapshot "${  migrationHomeDataset  }@before-checkout-migration-$(date --iso-8601=date)"`,
      `zfs list -H -o name,used,refer -t snapshot -r ${  migrationHomeDataset}`,
      `zfs list -H -o name,avail ${migrationHomeDataset}`,
    ],
  },
  {
    name: 'create-the-datasets',
    section: 'Create the two datasets',
    commands: [
      `zfs create -o canmount=noauto -o mountpoint=${migrationStaging} -o snapdir=disabled ${migrationCheckoutDataset}`,
      `zfs mount ${migrationCheckoutDataset}`,
      `zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off -o snapdir=disabled ${migrationHomeDataset}/monochromatic-git-worktree-clone-datasets`,
      `zfs get -H -o property,value,source snapdir ${migrationCheckoutDataset} ${migrationHomeDataset}/monochromatic-git-worktree-clone-datasets`,
    ],
  },
  {
    name: 'copy-the-checkout',
    section: 'Copy the checkout',
    commands: [
      `rsync --archive --hard-links --acls --xattrs --numeric-ids --one-file-system --sparse ${migrationCheckout}/ ${migrationStaging}/`,
      `test ! -e ${migrationStaging}/package/vm-builder-output/cli-output.txt`,
      `zfs list -H -o name,mounted -r ${migrationHomeDataset}`,
    ],
  },
  {
    name: 'verify-before-the-switch',
    section: 'Verify before the switch',
    commands: [
      // An unchanged Git status cannot detect different bytes in an ignored file.
      `rsync --archive --hard-links --acls --xattrs --numeric-ids --one-file-system --sparse --dry-run --checksum --itemize-changes --delete ${migrationCheckout}/ ${migrationStaging}/ > /root/step19-migration-differences.txt`,
      'test ! -s /root/step19-migration-differences.txt',
      `git --no-optional-locks -C ${migrationCheckout} status --porcelain=v1 --untracked-files=all --ignored=matching > /root/step19-migration-source-status.txt`,
      `git --no-optional-locks -C ${migrationStaging} status --porcelain=v1 --untracked-files=all --ignored=matching > /root/step19-migration-copy-status.txt`,
      'diff --unified /root/step19-migration-source-status.txt /root/step19-migration-copy-status.txt',
      `git -C ${migrationStaging} fsck --no-progress --connectivity-only`,
      `git -C ${migrationCheckout} worktree list --porcelain > /root/step19-migration-source-worktrees.txt`,
      `git -C ${migrationStaging} worktree list --porcelain > /root/step19-migration-copy-worktrees.txt`,
      // Only the first entry names the staging directory. All linked worktrees still name their original paths.
      `sed '1s|^worktree ${migrationStaging}$|worktree ${migrationCheckout}|' /root/step19-migration-copy-worktrees.txt > /root/step19-renamed-worktrees.txt`,
      'diff --unified /root/step19-migration-source-worktrees.txt /root/step19-renamed-worktrees.txt',
      `cmp ${migrationCheckout}/.claude/worktrees/linked/.git ${migrationStaging}/.claude/worktrees/linked/.git`,
      `cmp ${migrationCheckout}/.git/worktrees/linked/gitdir ${migrationStaging}/.git/worktrees/linked/gitdir`,
      'echo "STEP19-MIGRATION registration-names-the-source-path=true"',

      'echo "STEP19-MIGRATION verified=status-worktrees-and-fsck"',
    ],
  },
  theCheckoutSwitchStep,
  {
    name: 'the-route-s-root-owned-files',
    section: "Write the route's root-owned files",
    commands: [
      'mkdir --parents /etc/monochromatic-git-policy-cli',
      writeTheMigratedConfiguration,
      `chmod 0644 ${configurationPath}`,
      `chown root:root ${configurationPath}`,
      // One machine serves one checkout, and this guest's own served checkout is the boot arm's:
      // the record is taken away so this step can record the migrated one, and the last step puts the boot layout's
      // back.
      `rm --force ${checkoutRecord}`,
      `${installedProgram} monochromatic-git-policy-cli zfs-root record-checkout --checkout ${migrationCheckout}`,
      `cat ${checkoutRecord}`,
      `test "$(zfs get -H -o value canmount ${migrationNested})" = noauto`,
      `zfs get -H -o property,value canmount,mountpoint ${migrationNested}`,
      'echo "STEP19-MIGRATION root-files=written"',
    ],
  },
  {
    name: 'read-what-the-manager-loaded',
    section: 'Write the units',
    commands: [
      // The page's own command, which no run of this arm typed before this round: the mode writes every file of the plan
      // at the paths systemd reads from (`package/git-policy/cli/SPEC.md`, "The boot and shutdown units, written by one
      // root mode").
      writeTheUnitsForTheMigratedCheckout,
      'systemctl daemon-reload',
      ...requireLoadedCheckout(migrationCheckout,),
      'systemctl show --property=TimeoutStartUSec,TimeoutStopUSec,DropInPaths,CanReload reconcile-git-worktree-clone-mounts.service',
      // The page's own note: verify reports one line per unit whose mount unit the manager learned from the mount table,
      // and this checkout is a mount the manager learns that way.
      'systemd-analyze verify /etc/systemd/system/reconcile-git-worktree-clone-mounts.service',
      'echo "STEP19-MIGRATION units=read-back"',
    ],
  },
  // The reading a person takes after the page's last step, with the bound and the log a planted fault needs
  // (`migration-doctor-report.ts`). It runs after the units are written, because its first claim is that the boot
  // setup's line answers the plan those units were written from.
  theDoctorReportStep,
  // The page's own verification of the covered entry, taken where the flag can be read: the checkout unmounted, the
  // route's configuration and units standing, and the machine put back before the rollback runs.
  theUnmountedEntryStep(),
  {
    name: 'roll-back',
    section: 'Roll back, if a check fails',
    commands: [
      ...restoreBootPlan,
      ...requireLoadedCheckout(checkoutPath,),
      ...restoreTheOriginal,
      `zfs list -H -o name -r ${migrationPool}`,
      ...requireLoadedCheckout(checkoutPath,),
      'echo "STEP19-MIGRATION rolled-back=yes"',
    ],
    markers: [
      'STEP19-MIGRATION restored=original-and-linked-worktree preserved=copy-and-nested-dataset',
      'STEP19-MIGRATION rolled-back=yes',
    ],
  },
];

/**
 Milliseconds one of the page's own steps may take inside the guest, which is the bound every step but the one that
 rebuilds the release executable runs under.
 */
export const migrationStepTimeoutMilliseconds: number = 900_000;

/**
 Run the page's steps one after another, each in its own guest command with `set -x`.

 Why a call of its own:
  the page's steps change one machine in a fixed order,
 so each step waits for the one before it,
 and a step is asked for only once the one before it answered.

 @param chosen - the run's guest and log folder

 @param remaining - the steps this run has not reached yet

 @param said - what the steps before this one wrote

 @returns every step's log, in the order the steps ran

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await runTheSteps({ chosen, remaining: steps, said: [] });
 ```
 */
export async function runTheSteps({
  chosen,
  remaining,
  said,
}: {
  readonly chosen: GuestFacts;
  readonly remaining: readonly MigrationStep[];
  readonly said: readonly string[];
},): Promise<readonly string[]> {
  /**
   The step this call runs, absent when every one was reached.
   */
  const [step, ...rest] = remaining;
  if (step === undefined)
    return said;
  /**
   What this step wrote, which its own log holds whole.
   */
  const wrote = await guest({
    chosen,
    script: [
      ...shellHeader,
      `echo "STEP19-MIGRATION section=${step.section} step=${step.name}"`,
      'set -x',
      ...step.commands,
    ].join('\n',),
    log: step.log ?? `guest-step19-migration-${step.name}.log`,
    timeoutMilliseconds: step.timeoutMilliseconds ?? migrationStepTimeoutMilliseconds,
  },);
  // What:     the markers this step's log must hold, one per claim the step makes.
  // Why:      a step that returned without its own lines proved nothing, and the guest's exit status says nothing of the
  //           lines it was asked for.
  if (step.markers !== undefined) {
    requireMarkers({
      text: wrote,
      markers: step.markers,
      subject: `the pulled log of the migration's ${step.name} step`,
      because: 'the guest ran the step without printing every line the step is named for',
    },);
  }
  return await runTheSteps({
    chosen,
    remaining: rest,
    said: [
      ...said,
      wrote,
    ],
  },);
}
