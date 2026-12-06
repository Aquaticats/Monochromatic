/**
 The runbook's own verification of the covered entry, taken where the flag can be read: `doc/runbook/zfs-checkout-migration-and-boot-setup.md`, "Protect the covered entry", whose words ask a person to verify the flag "while the checkout is unmounted" (line 322).

 The migration's own steps have run by the time this one does, so the route's root-owned configuration names the migrated checkout, the units stand, and the checkout dataset is mounted at the path. This step unmounts it, starts the installed program's `doctor` from inside the checkout's own folder, and reads the `boot-protection` line: with the checkout unmounted the entry at the path is the underlay's own folder, so the line is the verdict that reads the flag, and it must be a pass naming `immutable true`. The dataset is then mounted again and the mount marked private, so the page's rollback meets the tree as the step found it.

 One planted fault shows the reading able to move, named by `STEP19_MIGRATION_UNMOUNTED_FAULT` in the driver's own environment: the flag is cleared with `chattr -i` before the reading and set back with `chattr +i` in the same step, whichever way the reading went, and the line must answer `finding: immutable:`. `chattr` runs in this guest and nowhere else.

 @example
 ```ts
 const step = theUnmountedEntryStep();
 ```
 */

import { installedProgram, } from './fixture.ts';
import {
  theWrapperFolder,
  theWrapperPath,
} from './migration-doctor-report.ts';
import {
  migrationCheckout,
  migrationCheckoutDataset,
} from './migration-layout-names.ts';

//region The words this step prints

/**
 The words every line this step prints for its own claims starts with.
 */
const readingMarker: string = 'STEP19-MIGRATION';

/**
 The file `doctor`'s whole report is kept in inside the guest, whose route section is printed as standard error.
 */
const theReading: string = '/root/step19-unmounted-doctor.txt';

/**
 The variable the driver's own environment names a fault of this reading by, absent when the run plants none.
 */
const theFaultWord: string = 'STEP19_MIGRATION_UNMOUNTED_FAULT';

/**
 The one fault this reading can plant: the covered entry's flag cleared before the reading, and set back after it.
 */
const theFlagIsCleared: string = 'the-flag-is-cleared';

//endregion The words this step prints

//region The claims

/**
 What:
  The assertions a run that plants no fault makes: the line is a pass naming the immutable attribute and the entry is the
  underlay's own, so the reading is the one the runbook's sentence asks for.
 Why:
  a pass that named no flag would leave the page's promise to a person unmet, and an entry on another device than its
  parent is a mount at the path rather than the covered entry.

 @returns the commands, one guest command each

 @example
 ```ts
 const claims = thePassClaims();
 ```
 */
function thePassClaims(): readonly string[] {
  return [
    'case "$entry_line" in',
    `  'zfs: boot-protection: pass: '*) : ;;`,
    `  *) red "STEP19-MIGRATION unmounted-entry=RED-the-line-is-no-pass words=$entry_line" ;;`,
    'esac',
    'case "$entry_line" in',
    `  *'immutable true'*) : ;;`,
    `  *) red "STEP19-MIGRATION unmounted-entry=RED-the-pass-does-not-name-the-flag words=$entry_line" ;;`,
    'esac',
    'case "$entry_line" in',
    `  *'same-device-as-parent true'*) : ;;`,
    `  *) red "STEP19-MIGRATION unmounted-entry=RED-the-entry-is-no-underlay-entry words=$entry_line" ;;`,
    'esac',
    // The verdict's sentence names the numbers it read and no path, so the path the read is about stands on the marker
    // line this claim prints: a reader meets both the verdict and the checkout it is about.
    `echo '${readingMarker} unmounted-entry=pass-immutable-true checkout=${migrationCheckout}'`,
  ];
}

/**
 What:
  The assertion a run that clears the flag makes: the line is the finding the verdict words for a clear immutable
  attribute.
 Why:
  the reading must be shown able to move, and a line that still passed with the flag cleared would pass on nothing.

 @returns the commands, one guest command each

 @example
 ```ts
 const claims = theFlagClaims();
 ```
 */
function theFlagClaims(): readonly string[] {
  return [
    'case "$entry_line" in',
    `  'zfs: boot-protection: finding: immutable: '*) echo '${readingMarker} unmounted-entry=finding-immutable' ;;`,
    `  *) red "STEP19-MIGRATION unmounted-entry=RED-the-cleared-flag-is-no-finding words=$entry_line" ;;`,
    'esac',
  ];
}

//endregion The claims

//region The step

/**
 What:
  The step the migration's table takes: the checkout unmounted, the covered entry's verdict read on the underlay, the
  machine put back, and the dataset mounted again.
 Why:
  this is the first point of the page at which the route's configuration and units stand, and the flag can only be read
  while the checkout is unmounted.

 @returns the step the migration's table takes

 @throws Error naming the one fault this reading can plant when the driver's environment names another

 @example
 ```ts
 const step = theUnmountedEntryStep();
 ```
 */
export function theUnmountedEntryStep(): {
  readonly name: string;
  readonly section: string;
  readonly commands: readonly string[];
  readonly markers: readonly string[];
  readonly log: string;
} {
  /**
   The word the driver's own environment names, absent when the run plants none.
   */
  const named: string = process.env[theFaultWord] ?? '';
  /**
   Whether the word is one this reading knows: no word at all, or the one fault it can plant.
   */
  const known: boolean = (named === '') || (named === theFlagIsCleared);
  if (!known) {
    throw new Error(`'${named}' names no fault the unmounted reading can plant; it plants ${theFlagIsCleared}`,);
  }
  /**
   Whether this run clears the flag before the reading, which puts the machine back in the same step.
   */
  const cleared: boolean = named === theFlagIsCleared;
  /**
   What plants the fault, which is `:` for a run that plants none.
   */
  const planted: readonly string[] = cleared
    ? [
      `echo '${readingMarker} unmounted-fault=${theFlagIsCleared}'`,
      `chattr -i ${migrationCheckout}`,
      `lsattr -d ${migrationCheckout}`,
    ]
    : [':'];
  /**
   What puts the flag back, which is `:` for a run that planted nothing.
   */
  const flagBack: readonly string[] = cleared
    ? [
      `chattr +i ${migrationCheckout}`,
      `lsattr -d ${migrationCheckout}`,
    ]
    : [':'];
  return {
    name: 'verify-the-covered-entry-while-unmounted',
    section: 'Protect the covered entry',
    commands: [
      `install --directory --mode=0755 ${theWrapperFolder}`,
      `ln --symbolic --force ${installedProgram} ${theWrapperPath}`,
      `zfs unmount ${migrationCheckout}`,
      // `findmnt` exits one when the path holds no mount, which is the answer this step requires.
      `findmnt --target ${migrationCheckout} || true`,
      `lsattr -d ${migrationCheckout}`,
      ...planted,
      `cd ${migrationCheckout}`,
      `test -f ${migrationCheckout}/.git/HEAD`,
      `if PATH=${theWrapperFolder}:$PATH git monochromatic-git-policy-cli doctor > /dev/null 2> ${theReading}; then unmounted_status=0; else unmounted_status=$?; fi`,
      `cat ${theReading}`,
      'the_unmounted_reading_put_back() {',
      ...flagBack,
      '  cd /root',
      `  zfs mount ${migrationCheckoutDataset}`,
      `  mount --make-rprivate ${migrationCheckout}`,
      '}',
      'red() {',
      String.raw`  printf '%s\n' "$1"`,
      '  the_unmounted_reading_put_back',
      '  exit 1',
      '}',
      `if test "$unmounted_status" != 0; then red "${readingMarker} unmounted-status=RED-doctor-exited-$unmounted_status"; fi`,
      // What:     the one line of the report that answers the covered entry, taken by its own name.
      // Why:      The line is what a person reads, and a report that printed none fails this run rather than passing.
      String.raw`entry_line=$(grep --max-count=1 '^zfs: boot-protection: ' ${theReading} || true)`,
      String.raw`if test -z "$entry_line"; then`,
      `  red '${readingMarker} unmounted-entry=RED-the-check-printed-no-line'`,
      'fi',
      String.raw`printf '%s\n' "$entry_line"`,
      ...(cleared ? theFlagClaims() : thePassClaims()),
      'the_unmounted_reading_put_back',
      `echo '${readingMarker} unmounted-entry=left-as-found'`,
    ],
    markers: cleared
      ? [
        `${readingMarker} unmounted-entry=finding-immutable`,
        `${readingMarker} unmounted-entry=left-as-found`,
      ]
      : [
        `${readingMarker} unmounted-entry=pass-immutable-true checkout=${migrationCheckout}`,
        `${readingMarker} unmounted-entry=left-as-found`,
      ],
    log: `guest-step19-migration-unmounted-entry-${cleared ? theFlagIsCleared : 'no-fault'}.log`,
  };
}

//endregion The step
