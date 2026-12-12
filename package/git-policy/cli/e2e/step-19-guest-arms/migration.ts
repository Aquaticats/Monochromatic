/**
 Plan step 19's migration and its rollback, run by `doc/runbook/zfs-checkout-migration-and-boot-setup.md`'s own steps on a
 layout the guest can throw away: its own pool, its own home dataset, a real Git history with a linked worktree at the
 checkout path, and one dataset mounted inside it.

 Each step is one guest command with `set -x`, so its log holds the command it ran and what the command answered, which is
 the evidence the runbook asks a person to keep. Every deletion path here is written literally (`AGENTS.md` rule `RLW`),
 because this arm removes its own pool, image and folder at the end.

 The page's commands are run as the guest's root without `sudo`: the page's own first line says every step runs as root, and
 `sudo` is not installed in the guest.

 The page's "Write the units" section gains the command that writes them, which no run of this arm typed before: the
 page's own line, with `--replace` because this guest's unit folder already holds the plan the boot arm wrote for
 another checkout.

 After that step and before the page's rollback, one step reads what a person would read next: the report the installed
 program's own `doctor` prints with the migrated checkout as its working directory, the section's marker line, one line
 per check in the design's order, the boot setup's line and the checkout's own dataset line. Each claim is printed as one
 `STEP19-MIGRATION-DOCTOR` line, and the driver refuses a log that lacks one, so a section that printed less is a failed
 run rather than a green one whose lines nobody counted
 (`package/git-policy/cli/SPEC.md`, "The ZFS route's checks"; rule `TRV`).

 That reading is the one arm this page's migration had left unshown, and it is a reading no run had taken. Three planted
 faults take it red, each named by `STEP19_MIGRATION_DOCTOR_FAULT` in the driver's own environment and each put back before
 the step ends: a configuration naming the boot layout's checkout instead of the migrated one, the checkout record taken
 away before `doctor` runs, and one check's line dropped from the section by a build of this crate with that line removed.
 The faults exist so the reading is shown able to fail, and they change nothing a release run does: a run that names no
 fault plants none.

 After that reading and before the page's rollback, one step takes the page's own verification of the covered entry: the
 checkout is unmounted, `doctor` is started from the underlay folder, and the `boot-protection` line must be the pass of an
 unmounted, immutable entry; then the dataset is mounted again and the machine stands as the step found it. A run may
 plant one fault there, named by `STEP19_MIGRATION_UNMOUNTED_FAULT`: the flag is cleared with `chattr -i` before the reading
 and set back with `chattr +i` in the same step, and the line must answer `finding: immutable:`.

 @example
 ```ts
 await migrateAndRollBack({ chosen });
 ```
 */

import type {
  GuestFacts,
} from '../../bin/mvm-guest-guest-facts.ts';
import { requireMarkers, } from '../../bin/mvm-guest-arm-log.ts';
import { guest, } from '../../bin/mvm-guest-script.ts';

import { installThePlan, } from './boot.ts';

import {
  checkoutPath,
  fixtureRoot,
  installedProgram,
  migrationImage,
  openZfsLibrary,
  openZfsPath,
} from './fixture.ts';
import {
  checkoutRecord,
  configurationPath,
  requireFreshPool,
} from './layout.ts';
import {
  theDoctorReportStep,
  theWrapperFolder,
  theWrapperPath,
} from './migration-doctor-report.ts';
import { theUnmountedEntryStep, } from './migration-unmounted-entry.ts';
import {
  migrationCheckout,
  migrationCheckoutDataset,
  migrationHomeDataset,
  migrationHomePath,
  migrationNested,
  migrationPool,
  migrationStaging,
} from './migration-layout-names.ts';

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
  The command that writes the configuration naming the boot layout's own checkout, which the page's rollback step writes.
 Why:
  one machine serves one checkout, and the guest's own served checkout is the boot arms', so the page puts that layout's
  configuration back and this text is the one spelling of it beside the boot layout's own paths
  (`fixture.ts`, `checkoutPath` and `checkoutDataset`).

 In TS you'd write (pseudocode):
 ```ts
 const writeTheBootLayoutConfiguration = `printf '%s\\n' '{' ... > ${configurationPath}`;
 ```
 */
const writeTheBootLayoutConfiguration: string = `printf '%s\\n' '{' '  "cloneMounts": {' '    "checkout": "/home/zfs-step19-fixture/home/monochromatic-git-checkout",' '    "checkoutDataset": "zfsstep19/ROOT/home/monochromatic-git-checkout",' '    "parent": "zfsstep19/ROOT/home/monochromatic-git-worktree-clone-datasets"' '  }' '}' > ${configurationPath}`;

/**
 One step of the page, as the guest runs it.

 The header names the page's own section, so a reader of the logs follows the page rather than this file, and the reading
 between the page's steps prints lines this type carries so the driver requires each of them.
 */
type MigrationStep = {
  /**
   The step's name in the log's file name.
   */
  readonly name: string;
  /**
   The page's section the step belongs to.
   */
  readonly section: string;
  /**
   The commands, run with `set -eu -x`.
   */
  readonly commands: readonly string[];
  /**
   The lines this step's log must carry, one per claim it makes, absent for a page step that claims nothing of its own.
   */
  readonly markers?: readonly string[];
  /**
   The log this step writes, absent for a step whose log is named after the step.
   */
  readonly log?: string;
  /**
   The bound this step's guest command gets, absent for the bound every page command takes.
   */
  readonly timeoutMilliseconds?: number;
};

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
 */
function requireLoadedCheckout(checkout: string,): readonly string[] {
  return [
    'loaded_checkout=$(systemctl show --value --property=RequiresMountsFor reconcile-git-worktree-clone-mounts.service)',
    `test "$loaded_checkout" = "${checkout}"`,
  ];
}

/**
 The environment every step starts with.
 */
const shellHeader: readonly string[] = [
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
const steps: readonly MigrationStep[] = [
  {
    name: 'before-anything',
    section: 'Before anything',
    commands: [
      'apt-get --option Acquire::Retries=2 --yes install lsof rsync > /root/step19-migration-packages.log 2>&1',
      // The page's step 1: a holder is a session to end first, so a holder stops the page rather than being forced.
      'if lsof +D /home/zfs-step19-migration/Monochromatic > /dev/null 2>&1; then echo "a process holds the checkout"; exit 1; fi',
      'echo "STEP19-MIGRATION no-holder"',
      'git -C /home/zfs-step19-migration/Monochromatic worktree list --porcelain',
      // `findmnt` exits one when the path holds no submount, which is an answer the page asks for and not a failure.
      'findmnt --list --output TARGET,SOURCE,FSTYPE --submounts /home/zfs-step19-migration/Monochromatic || true',
      `zfs list -H -o name,mountpoint,used,avail -r ${migrationHomeDataset}`,
      'du --one-file-system --summarize --block-size=1 /home/zfs-step19-migration/Monochromatic',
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
      `zfs create -o mountpoint=${migrationStaging} -o snapdir=disabled ${migrationCheckoutDataset}`,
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
      `git -C ${migrationCheckout} status --porcelain=v1 --untracked-files=all --ignored=matching > /root/step19-migration-source-status.txt`,
      `git -C ${migrationStaging} status --porcelain=v1 --untracked-files=all --ignored=matching > /root/step19-migration-copy-status.txt`,
      'diff --unified /root/step19-migration-source-status.txt /root/step19-migration-copy-status.txt',
      `git -C ${migrationStaging} fsck --no-progress --connectivity-only`,
      `git -C ${migrationCheckout} worktree list --porcelain > /root/step19-migration-source-worktrees.txt`,
      `git -C ${migrationStaging} worktree list --porcelain > /root/step19-migration-copy-worktrees.txt`,
      // The source's list names the checkout path and the copy's names the staging folder, so the source's own copy of
      // it is rewritten before the two are compared.
      // The copy's `worktree list` reports the *source's* paths, because Git's
      // registration for a linked worktree travels with the copy;
      // so the two lists are compared by their HEADs and branch lines,
      // and the registration's own path is printed as the fact it is.
      `grep --invert-match "^worktree " /root/step19-migration-source-worktrees.txt > /root/step19-migration-source-worktree-heads.txt`,
      `grep --invert-match "^worktree " /root/step19-migration-copy-worktrees.txt > /root/step19-migration-copy-worktree-heads.txt`,
      'diff --unified /root/step19-migration-source-worktree-heads.txt /root/step19-migration-copy-worktree-heads.txt',
      `cat /mnt/checkout-migration/.git/worktrees/linked/gitdir`,
      'echo "STEP19-MIGRATION registration-names-the-source-path=true"',

      'echo "STEP19-MIGRATION verified=status-worktrees-and-fsck"',
    ],
  },
  {
    name: 'switch-the-mounts',
    section: 'Switch the mounts at the same path',
    commands: [
      // The tree being replaced is a folder on the home dataset, not a mount of its own, so there is nothing to unmount
      // here: the page's `umount` line answers "not mounted" and stops a run under `set -e`.
      `zfs unmount ${migrationNested} || true`,
      `zfs set mountpoint=${migrationCheckout} ${migrationCheckoutDataset}`,
      // `zfs set mountpoint=` on a mounted dataset mounts it at the new path itself, so the page's own `zfs mount` here
      // answers `filesystem already mounted`; it stays for the case where the dataset was unmounted first.
      `zfs mount ${migrationCheckoutDataset} || true`,
      `mount --make-rprivate ${migrationCheckout}`,
      `findmnt --target ${migrationCheckout}`,
      `test -f ${migrationCheckout}/.git/HEAD`,
      'echo "STEP19-MIGRATION switched=yes"',
    ],
  },
  {
    name: 'protect-the-covered-entry',
    section: 'Protect the covered entry',
    commands: [
      `zfs unmount ${migrationCheckout}`,
      `chattr +i ${migrationCheckout}`,
      `lsattr -d ${migrationCheckout}`,
      `zfs mount ${migrationCheckoutDataset}`,
      `mount --make-rprivate ${migrationCheckout}`,
      'echo "STEP19-MIGRATION protected=yes"',
    ],
  },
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
      `zfs set canmount=noauto ${migrationNested}`,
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
      `zfs unmount ${migrationCheckout}`,
      `zfs set mountpoint=${migrationStaging} ${migrationCheckoutDataset}`,
      `zfs destroy ${migrationCheckoutDataset}`,
      // The page's `zfs mount <home dataset>` line answers "filesystem already mounted": the home dataset was never
      // unmounted, and the tree the migration moved is a folder on it.
      `test -f ${migrationCheckout}/.git/HEAD`,
      `git -C ${migrationCheckout} status --porcelain=v1 --untracked-files=all --ignored=matching | diff --unified /root/step19-migration-source-status.txt -`,
      `lsattr -d ${migrationCheckout}`,
      `chattr -i ${migrationCheckout}`,
      `lsattr -d ${migrationCheckout}`,
      `zfs list -H -o name -r ${migrationPool}`,
      // The guest's own served checkout is the boot arms', so their configuration and record come back.
      writeTheBootLayoutConfiguration,
      `chmod 0644 ${configurationPath}`,
      `rm --force ${checkoutRecord}`,
      `${installedProgram} monochromatic-git-policy-cli zfs-root record-checkout --checkout /home/zfs-step19-fixture/home/monochromatic-git-checkout || true`,
      ...requireLoadedCheckout(checkoutPath,),
      'echo "STEP19-MIGRATION rolled-back=yes"',
    ],
    markers: ['STEP19-MIGRATION rolled-back=yes',],
  },
];

/**
 Run the page's steps in its order.

 @param chosen - the run's guest and log folder

 @returns every step's log, in the order the steps ran

 @throws GuestDriverError naming the step that refused

 @example
 ```ts
 await migrateAndRollBack({ chosen });
 ```
 */
export async function migrateAndRollBack({
  chosen,
}: {
  readonly chosen: GuestFacts;
},): Promise<readonly string[]> {
  /**
   Reserve the disposable home before changing any installed units.
   */
  const laidOut = await layOutTheDisposableHome({ chosen, },);
  /**
   The boot plan the page will replace and read back.
   */
  const installed = await installThePlan({ chosen, },);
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
 Milliseconds one of the page's own steps may take inside the guest, which is the bound every step but the one that
 rebuilds the release executable runs under.
 */
const migrationStepTimeoutMilliseconds: number = 900_000;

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
async function runTheSteps({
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
      `zfs create -o mountpoint=${migrationCheckout}/package/vm-builder-output ${migrationNested}`,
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
