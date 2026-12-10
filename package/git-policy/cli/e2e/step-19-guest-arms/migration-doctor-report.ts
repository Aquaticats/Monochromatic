/**
 The reading plan step 19's migration had left unshown: `doctor`'s own report on the checkout the page's own acts migrated,
 read from inside that checkout between the step that records it and the page's rollback.

 The state read here is the one a person stands in after the page's last step: the route's root-owned configuration names
 the migrated checkout, the record names it, and the checkout dataset is mounted at its own path. What no run had shown is
 what the report prints there, because a finding or a missing section would be met only after a person's first add had gone
 wrong (`doc/runbook/zfs-checkout-migration-and-boot-setup.md`, "What this page has not shown"; `SPEC.md`, "The ZFS
 route's checks").

 The step runs the installed program's own words from inside the migrated checkout, because the report's filesystem
 section describes the checkout Git reports for the working directory (`SPEC.md`, line 931), and it judges five claims
 `SPEC.md` decides:

 - the section stands under its marker, and not the one line a gather that could answer no check prints;
 - it carries one line per check, in the design's order, each spelled `zfs: <check>: pass`, `finding` or `unknown`;
 - the boot setup's line names the provider, the two bounds and the installed files' identity, or it is a finding or an
   unknown the run reports in the line's own words;
 - the checkout's covered entry's line is not the "was not read" unknown, and on this guest, whose checkout dataset is
   mounted at the migrated path, its decided answer is `finding: mount:` (`SPEC.md`, "A mount standing at the checkout
   path only reports");
 - the checkout's own dataset line names the dataset the page's migration made.

 Every claim is printed as one `STEP19-MIGRATION-DOCTOR` line and the driver requires each of them, so a section that
 printed less is a failed run rather than a green one whose lines nobody counted (`AGENTS.md` rule `TRV`). A finding or an
 unknown is not a failure of this arm: it is the route's answer about a real checkout, and the run reports it with its own
 words and its check's name.

 Three planted faults take the reading red, each named by `STEP19_MIGRATION_DOCTOR_FAULT` in the driver's own environment
 and each put back before the step ends, so the reading is shown able to fail and no run of the page depends on one:

 - `the-configuration-names-the-boot-checkout` points the route's configuration at the boot layout's checkout, whose
   dataset is a real one on this guest, so the report answers about another tree;
 - `the-record-is-taken-away` removes the checkout record before `doctor` runs;
 - `one-check-line-is-dropped` patches the crate's own section builder to print one check's line fewer, builds the release
   executable again and installs it, then builds and installs the unpatched source once the red line is printed.

 @example
 ```ts
 await migrateAndRollBack({ chosen });
 ```
 */

import {
  checkoutDataset,
  checkoutPath,
  cratePackage,
  installedProgram,
  releaseBinary,
} from './fixture.ts';
import {
  checkoutRecord,
  configurationPath,
} from './layout.ts';
import {
  migrationCheckout,
  migrationCheckoutDataset,
} from './migration-layout-names.ts';

//region The words this step prints

/**
 The words every line this step prints for its own claims starts with.
 */
const readingMarker: string = 'STEP19-MIGRATION-DOCTOR';

/**
 The words the section's first line carries after the route's marker, and no other line of the report
 (`the_route_section.rs`, line 109).
 */
const theSectionsFirstWords: string = 'doctor: zfs route: the checks below were answered';

/**
 The words the one line stands for, where the gather could not name the route's own layout and no check was answered
 (`the_route_section.rs`, line 176).
 */
const theRefusalsWords: string = 'no check could be answered';

/**
 The five things the boot setup's pass names: the provider the gate wants itself after, its start bound, its stop bound, the
 other files plan step 19 installs, standing unchanged, and the datasets under the checkout (`SPEC.md`, lines 1026 to 1032;
 `boot_setup_checks.rs`, `pass_detail`).

 The pass names the gate's own path first and then the four other files the plan writes, so the gate plus the count of
 other files is the five the plan installs.
 */
const theBootSetupPassWords: readonly string[] = [
  'Wants=',
  'TimeoutStartSec=',
  'TimeoutStopSec=',
  'stand unchanged',
  'dataset(s) under the checkout',
];

/**
 The shell pattern a pass of the boot setup's check matches, built from the five words above so one `case` arm says
 whether the line names all five in their own order.
 */
const theBootSetupPassPattern: string = `*'${theBootSetupPassWords.join("'*'")}'*`;

/**
 Every check this design prints a line for on a checkout the page's migration made, in the order `SPEC.md` lists them: the
 device, the gate's ABI, the pool, the checkout's dataset and its snapshot directory, the clone container's two, the keys,
 the clone properties, the checkout's mount and propagation, the nested datasets' reachability, the parent identity, the
 store and its staging forms, the delegation, the handler's installation, modes, configuration, folders and ZED wiring, its
 readiness and receipts, the staging folder and bind, and the five checks plan steps 17, 19 and 20 add.

 One line per check in one order is what a person compares two runs of one machine with, and a list derived from the design
 rather than typed as a count is what a dropped or reordered line fails against (`route_checks.rs`, the body of
 `route_checks`; `later_checks_report_lines.rs`, `later_checks_reports`). No slot's identity line stands here: the store the
 migration's own layout writes lists no slot, because no managed add was made on it, and a run that shows one has a store
 this reading is not about.
 */
const theChecksTheMigratedCheckoutAnswers: readonly string[] = [
  'device',
  'abi',
  'pool',
  'checkout-dataset',
  'checkout-snapdir',
  'container-dataset',
  'container-snapdir',
  'key',
  'clone-properties',
  'checkout-mount',
  'checkout-propagation',
  'nested-reachability',
  'parent-identity',
  'store-entries',
  'staging-forms',
  'unknown-dot-entry',
  'delegation',
  'handler-installation',
  'root-modes',
  'handler-configuration',
  'handler-folders',
  'zed-wiring',
  'readiness',
  'unresolved-requests',
  'staging-folder',
  'staging-bind-propagation',
  'cancel-command',
  'boot-protection',
  'service-unit',
  'checkout-record',
  'backup-coverage',
  'sanoid',
];

/**
 The count of lines the section must carry, taken from the list above rather than typed, so a check whose line the section
 dropped fails the run on the number of checks first.
 */
const theCheckLineCount: string = String(
  theChecksTheMigratedCheckoutAnswers.length,
);

/**
 The check names the section must carry, joined the way `paste` joins the ones it printed, so one string comparison answers
 whether the lines are the design's checks in the design's order.
 */
const theCheckNamesInOrder: string = theChecksTheMigratedCheckoutAnswers.join(' ',);

/**
 The lines a green reading prints, one per claim, which the driver's marker list requires. A log that lacks one is a run
 that returned without performing what the step is named for, which a green exit status alone cannot tell
 (`bin/mvm-guest-arm-log.ts`).
 */
const theReadingMarkers: readonly string[] = [
  `${readingMarker} section=stands-under-the-marker`,
  `${readingMarker} one-line-per-check=${theCheckLineCount}`,
  `${readingMarker} boot-setup-line=names-provider-bounds-files-and-datasets`,
  `${readingMarker} boot-protection-line=finding-mount`,
  `${readingMarker} boot-protection-checkout=${migrationCheckout}`,
  `${readingMarker} checkout-dataset=${migrationCheckoutDataset}`,
  `${readingMarker} exit-status=0`,
];

//endregion The words this step prints

//region Where the answer and the faults sit

/**
 What:
  The folder whose `git` is the installed program, which is the shape a person's machine has: the release puts this
  program where a `git` start reaches it and forwards every other word to the real Git.
 Why:
  this release answers the report only for a start whose own name is not the zedlet's
  (`the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/root_mode_names.rs`, `root_mode_start`): the file the migration's own recording step
  starts under `/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets` refuses a
  word that is not `monochromatic-git-policy-cli zfs-root <mode>` with status 2 and the modes' usage, and a `git` that
  is not this program hands `monochromatic-git-policy-cli doctor` to the real Git, which answers
  `'doctor' is not a git command`. The wrapper's own controls start it as `git` with those two words
  (`the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_grants_guest_tests.rs`, `doctor_as_the_account`), so the reading does the same.

  It is exported because the reading taken while the checkout is unmounted starts the same program the same way, and one
  spelling of the folder keeps the two readings on one install.
 */
export const theWrapperFolder: string = '/usr/local/libexec/the-migrations-report';

/**
 The `git` inside that folder, which is a link to the installed program.
 */
export const theWrapperPath: string = `${theWrapperFolder}/git`;

/**
 The file `doctor`'s standard output is kept in, inside the guest, which is where a hook's own pathname would be listed.
 */
const doctorStandardOutput: string = '/root/step19-doctor-standard-output.txt';

/**
 The file `doctor`'s standard error is kept in, inside the guest, which is where the route's section is printed and which
 the assertions read.
 */
const doctorStandardError: string = '/root/step19-doctor-standard-error.txt';

/**
 The file the route's configuration is kept in before a fault rewrites it, so the step puts back the page's own text and
 not a second spelling of it.
 */
const theConfigurationAsThePageWroteIt: string = '/root/step19-configuration-as-the-page-wrote-it.jsonc';

/**
 The crate's own builder of the section, which the one fault that drops a line patches.
 */
const theSectionSource: string = `${cratePackage}/src/extra_working_folders_for_one_project/printing_the_zfs_route_section_from_one_gather_of_facts/the_route_section.rs`;

/**
 Where the fault that drops a line keeps the source as the build step left it, so the file it patches starts from the
 build's own bytes and goes back to them, whichever run wrote it last.
 Why:
  a run whose guard refused left the file patched and the next run patched the patch, which is how one evening of this
  round left two inserted lines in the guest's tree: the copy is written once and every run starts from it.
 */
const theSectionAsTheBuildLeftIt: string = '/root/step19-the-route-section-as-the-build-left-it.rs';

/**
 The log the release executable's rebuild writes inside the guest, so a build that refused says why in its own file.
 */
const theFaultBuildLog: string = '/root/step19-fault-release-build.log';

/**
 The file the checkout record is kept in before the fault that takes it away removes it.
 */
const theCheckoutRecordBeforeTheFault: string = '/root/step19-checkout-record-before-the-fault.json';

/**
 The release build and install the two faults that patch the crate's source run, before and after the patch: the program
 `doctor` is started from is the one the build step installed, so a section built from a patched source is read by
 starting the program installed from that build.
 */
const theReleaseRebuild: readonly string[] = [
  `cd ${cratePackage}`,
  'export PATH=/root/.cargo/bin:$PATH',
  `CARGO_BUILD_JOBS=1 cargo build --release --locked --bins > ${theFaultBuildLog} 2>&1`,
  `tail --lines=3 ${theFaultBuildLog}`,
  `install --mode=0755 --owner=root --group=root ${releaseBinary} ${installedProgram}`,
];

/**
 One fault this reading can plant for one run, with what puts it in place and what puts it back.
 */
type PlantedFault = {
  /**
   The word this fault is named by in the driver's own environment.
   */
  readonly name: string;
  /**
   The commands that put it in place, run after the checkout is named and before `doctor` starts.
   */
  readonly plant: readonly string[];
  /**
   The commands that put the machine back, run before the step ends whichever way the reading went.
   */
  readonly putBack: readonly string[];
};

/**
 The three faults the reading is taken red with, each making a different claim of it false, so a green run is a reading
 that could have said otherwise.
 */
const theFaults: readonly PlantedFault[] = [
  {
    name: 'the-configuration-names-the-boot-checkout',
    plant: [
      `cp ${configurationPath} ${theConfigurationAsThePageWroteIt}`,
      `sed --in-place 's|"checkout": "${migrationCheckout}"|"checkout": "${checkoutPath}"|' ${configurationPath}`,
      `sed --in-place 's|"checkoutDataset": "${migrationCheckoutDataset}"|"checkoutDataset": "${checkoutDataset}"|' ${configurationPath}`,
      `cat ${configurationPath}`,
    ],
    putBack: [
      `cp ${theConfigurationAsThePageWroteIt} ${configurationPath}`,
      `cat ${configurationPath}`,
    ],
  },
  {
    name: 'the-record-is-taken-away',
    plant: [
      `cp ${checkoutRecord} ${theCheckoutRecordBeforeTheFault}`,
      `rm --force ${checkoutRecord}`,
      `test ! -e ${checkoutRecord}`,
    ],
    putBack: [
      `cp ${theCheckoutRecordBeforeTheFault} ${checkoutRecord}`,
      `cat ${checkoutRecord}`,
    ],
  },
  {
    name: 'one-check-line-is-dropped',
    plant: [
      `test -f ${theSectionAsTheBuildLeftIt} || cp ${theSectionSource} ${theSectionAsTheBuildLeftIt}`,
      `cp ${theSectionAsTheBuildLeftIt} ${theSectionSource}`,
      // The section keeps every line but the ZFS wiring's, and the count is what the reading judges first, so a dropped
      // line fails the run on the number of checks rather than on a name further down.
      String.raw`sed --in-place 's/^    let mut lines: Vec<CheckReport> = route_checks(&facts.route);$/&\n    lines.retain(|report| return report.check.name() != "zed-wiring");/' ${theSectionSource}`,
      `test "$(grep --count 'lines.retain(|report| return report.check.name()' ${theSectionSource} || true)" = 1`,
      ...theReleaseRebuild,
      `cd ${migrationCheckout}`,
    ],
    putBack: [
      `cp ${theSectionAsTheBuildLeftIt} ${theSectionSource}`,
      ...theReleaseRebuild,
      `cd ${migrationCheckout}`,
    ],
  },
];

//endregion Where the answer and the faults sit

//region The claims

/**
 What:
  The assertions the section's own presence answers: its marker line stands once, and the line a gather that could answer
  no check prints stands never.
 Why:
  a report about a checkout the page made is the section, and the one line that says no check could be answered is the
  report of a machine whose layout nobody could name.

 @returns the commands, one guest command each

 @example
 ```ts
 const claims = theSectionClaims();
 ```
 */
function theSectionClaims(): readonly string[] {
  return [
    String.raw`if test "$(grep --count --fixed-strings '${theSectionsFirstWords}' "$report" || true)" != 1; then`,
    `  red '${readingMarker} section=RED-the-sections-first-line-does-not-stand-once'`,
    'fi',
    String.raw`if test "$(grep --count --fixed-strings '${theRefusalsWords}' "$report" || true)" != 0; then`,
    `  red '${readingMarker} section=RED-the-report-says-no-check-could-be-answered'`,
    'fi',
    `echo '${readingMarker} section=stands-under-the-marker'`,
  ];
}

/**
 What:
  The assertions the section's line count, line shape and check order answer, and one line per check that is not a pass,
  so a finding or an unknown reaches a reader with its check's name and its own words.
 Why:
  one line per check in the design's order is the claim `SPEC.md` makes, and the count is what a section that printed less
  fails first.

 @returns the commands, one guest command each

 @example
 ```ts
 const claims = theCheckLineClaims();
 ```
 */
function theCheckLineClaims(): readonly string[] {
  return [
    String.raw`check_lines=$(grep --count '^zfs: ' "$report" || true)`,
    String.raw`names=$(sed --quiet --regexp-extended 's/^zfs: ([a-z0-9-]+): (pass|finding|unknown): .*$/\1/p' "$report")`,
    String.raw`shaped=$(printf '%s' "$names" | grep --count '' || true)`,
    String.raw`printed=$(printf '%s\n' "$names" | paste --serial --delimiters=' ')`,
    String.raw`if test "$check_lines" != "${theCheckLineCount}"; then`,
    String.raw`  red "${readingMarker} one-line-per-check=RED check-lines=$check_lines expected=${theCheckLineCount}"`,
    'fi',
    String.raw`if test "$shaped" != "$check_lines"; then`,
    String.raw`  red "${readingMarker} one-line-per-check=RED check-lines=$check_lines shaped-lines=$shaped"`,
    'fi',
    String.raw`if test "$printed" != "${theCheckNamesInOrder}"; then`,
    String.raw`  red "${readingMarker} one-line-per-check=RED order-or-name printed=$printed"`,
    'fi',
    String.raw`echo "${readingMarker} one-line-per-check=$check_lines"`,
    String.raw`sed --quiet --regexp-extended 's/^zfs: ([a-z0-9-]+): (finding|unknown): (.*)$/${readingMarker} not-a-pass check=\1 state=\2 words=\3/p' "$report"`,
  ];
}

/**
 What:
  The assertion the boot setup's line answers: a pass naming the provider, the two bounds, the files the plan installs and
  the datasets under the checkout.
 Why:
  the owner's V7 answer asks for the whole boot setup, the page's own "Write the units" step wrote it on this checkout
  before this reading runs, and the line now reads the plan and the machine (`the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/the_boot_setup_read.rs`).
  A finding or an unknown here is therefore the machine disagreeing with the plan it was written from, which is a failure
  of this arm rather than the route's answer, so both are red.

 @returns the commands, one guest command each

 @example
 ```ts
 const claims = theBootSetupClaims();
 ```
 */
function theBootSetupClaims(): readonly string[] {
  return [
    String.raw`boot_line=$(grep --max-count=1 '^zfs: service-unit: ' "$report" || true)`,
    String.raw`boot_state=$(printf '%s\n' "$boot_line" | sed --quiet --regexp-extended 's/^zfs: service-unit: (pass|finding|unknown): .*$/\1/p')`,
    'case "$boot_state" in',
    '  pass)',
    '    case "$boot_line" in',
    `      ${theBootSetupPassPattern}) echo '${readingMarker} boot-setup-line=names-provider-bounds-files-and-datasets' ;;`,
    `      *) red '${readingMarker} boot-setup-line=RED-its-pass-names-no-provider-bounds-file-or-dataset' ;;`,
    '    esac ;;',
    `  finding) red "${readingMarker} boot-setup-line=RED-a-finding-where-the-plan-stands words=$boot_line" ;;`,
    `  unknown) red "${readingMarker} boot-setup-line=RED-an-unknown-where-the-plan-stands words=$boot_line" ;;`,
    `  *) red '${readingMarker} boot-setup-line=RED-the-check-printed-no-line' ;;`,
    'esac',
  ];
}

/**
 What:
  The assertion the checkout's covered entry's line answers: it is not the unknown the line answered before the read was
  wired, and on this guest it is the finding a mount at the path makes.
 Why:
  the line read nothing before this round, so a guest that printed the same unknown again would pass a claim nobody read;
  the migrated checkout dataset is mounted at the path while this step runs, and `SPEC.md` decides that a mount standing
  there only reports, so `finding: mount:` is this machine's own answer and any other one is a failure of this arm.
  The line does not name a path: the verdict's sentence names the numbers it read, so the path the read is about stands
  beside it as this claim's own marker, taken from the route's configuration.

 @returns the commands, one guest command each

 @example
 ```ts
 const claims = theBootProtectionClaims();
 ```
 */
function theBootProtectionClaims(): readonly string[] {
  return [
    String.raw`protection_line=$(grep --max-count=1 '^zfs: boot-protection: ' "$report" || true)`,
    String.raw`if test -z "$protection_line"; then`,
    `  red '${readingMarker} boot-protection-line=RED-the-check-printed-no-line'`,
    'fi',
    'case "$protection_line" in',
    `  *'was not read'*) red "${readingMarker} boot-protection-line=RED-still-the-unread-unknown words=$protection_line" ;;`,
    `  *'zfs: boot-protection: finding: mount: '*) echo '${readingMarker} boot-protection-line=finding-mount' ;;`,
    `  *) red "${readingMarker} boot-protection-line=RED-an-answer-a-mounted-checkout-does-not-make words=$protection_line" ;;`,
    'esac',
    String.raw`printf '%s\n' "$protection_line"`,
    `echo '${readingMarker} boot-protection-checkout=${migrationCheckout}'`,
  ];
}

/**
 What:
  The assertion the checkout's own dataset line answers: it names the dataset the page's migration made.
 Why:
  a report naming another checkout answers about another tree, which is the one thing a person reading it after the page
  must not be given (`zfs_checks_dataset_properties.rs`, `check_dataset`).

 @returns the commands, one guest command each

 @example
 ```ts
 const claims = theCheckoutDatasetClaims();
 ```
 */
function theCheckoutDatasetClaims(): readonly string[] {
  return [
    String.raw`dataset_line=$(grep --max-count=1 '^zfs: checkout-dataset: ' "$report" || true)`,
    'case "$dataset_line" in',
    `  *'${migrationCheckoutDataset}'*) echo '${readingMarker} checkout-dataset=${migrationCheckoutDataset}' ;;`,
    `  *) red '${readingMarker} checkout-dataset=RED-no-line-names-${migrationCheckoutDataset}' ;;`,
    'esac',
  ];
}

/**
 What:
  The assertion the exit status answers: `doctor` ends zero whatever the section's lines say.
 Why:
  `SPEC.md` says the section never changes the exit status, so a run whose section holds a finding is still a successful
  report and a nonzero status is a failure of something else.

 @returns the commands, one guest command each

 @example
 ```ts
 const claims = theExitStatusClaims();
 ```
 */
function theExitStatusClaims(): readonly string[] {
  return [
    String.raw`if test "$doctor_status" != 0; then`,
    String.raw`  red "${readingMarker} exit-status=RED-doctor-exited-$doctor_status"`,
    'fi',
    String.raw`echo "${readingMarker} exit-status=$doctor_status"`,
  ];
}

/**
 What:
  The commands the reading step runs: `doctor` on the migrated checkout, then one assertion per claim `SPEC.md` decides,
  each printing a line the driver requires, and a planted fault put back whichever way the reading went.
 Why:
  the reading is a person's own next act after the page's last step, run from inside the migrated checkout so the report
  describes the checkout Git reports for the working directory.

 @param fault - the fault this run plants, absent for a run that plants none

 @returns the commands, one guest command each

 @example
 ```ts
 const commands = theReadingCommands({});
 ```
 */
function theReadingCommands({ fault }: { readonly fault?: PlantedFault },): readonly string[] {
  /**
   What puts the machine back, which is `:` for a run that planted nothing.
   */
  const putBack: readonly string[] = fault === undefined ? [':'] : fault.putBack;
  /**
   What plants the fault, empty for a run that plants none.
   */
  const planted: readonly string[] = fault === undefined ? [] : thePlantingOf({ fault });
  return [
    `install --directory --mode=0755 ${theWrapperFolder}`,
    `ln --symbolic --force ${installedProgram} ${theWrapperPath}`,
    `cd ${migrationCheckout}`,
    ...planted,
    `cd ${migrationCheckout}`,
    `if PATH=${theWrapperFolder}:$PATH git monochromatic-git-policy-cli doctor > ${doctorStandardOutput} 2> ${doctorStandardError}; then doctor_status=0; else doctor_status=$?; fi`,
    `cat ${doctorStandardOutput}`,
    `cat ${doctorStandardError}`,
    'the_fault_put_back() {',
    ...putBack,
    '}',
    'red() {',
    String.raw`  printf '%s\n' "$1"`,
    '  the_fault_put_back',
    '  exit 1',
    '}',
    `report=${doctorStandardError}`,
    ...theSectionClaims(),
    ...theCheckLineClaims(),
    ...theBootSetupClaims(),
    ...theBootProtectionClaims(),
    ...theCheckoutDatasetClaims(),
    ...theExitStatusClaims(),
    'the_fault_put_back',
  ];
}

/**
 What:
  The lines that plant one fault: the line naming it, and the commands that put it in place.
 Why:
  a reader of the log meets which control wrote it before the commands that changed the machine.

 @param fault - the fault this run plants

 @returns the commands, one guest command each

 @example
 ```ts
 const lines = thePlantingOf({ fault });
 ```
 */
function thePlantingOf({ fault }: { readonly fault: PlantedFault },): readonly string[] {
  return [
    `echo '${readingMarker} fault=${fault.name}'`,
    ...fault.plant,
  ];
}

/**
 What:
  The fault one word names.
 Why:
  a word this reading does not know is refused rather than run as a green reading, so a typo cannot hide a control that
  planted nothing.

 @param name - the fault's own name, as the driver's environment gave it

 @returns the fault that name belongs to

 @throws Error naming every fault this reading can plant when the name matches none

 @example
 ```ts
 theFaultNamed({ name: 'the-record-is-taken-away' });
 ```
 */
function theFaultNamed({ name }: { readonly name: string },): PlantedFault {
  /**
   The fault the name matches, absent when it matches none.
   */
  const found = theFaults.find(function namesIt(fault: PlantedFault,): boolean {
    return fault.name === name;
  },);
  if (found !== undefined) {
    return found;
  }
  /**
   Every name this reading can plant, so a refusal says what a run may name.
   */
  const known: string[] = [];
  for (const fault of theFaults) {
    known.push(fault.name,);
  }
  throw new Error(`'${name}' names no fault this reading can plant; it plants ${known.join(', ',)}`,);
}

//endregion The claims

//region The step

/**
 One step of the migration's own run, as the step table in `migration.ts` takes it.
 */
type TheDoctorReportStep = {
  /**
   The step's name in the log's file name.
   */
  readonly name: string;
  /**
   The page's section this reading belongs to.
   */
  readonly section: string;
  /**
   The commands, run with `set -eu -x` under the migration's own shell header.
   */
  readonly commands: readonly string[];
  /**
   The lines this step's log must carry, one per claim it makes.
   */
  readonly markers: readonly string[];
  /**
   The log this step writes, named after the fault so no run writes over another run's answer.
   */
  readonly log: string;
  /**
   The bound this step's guest command gets, which covers the two release builds a planted fault runs.
   */
  readonly timeoutMilliseconds: number;
};

/**
 What:
  The step this run runs, with the bound and the log the planted fault needs.
 Why:
  the same step shape serves a release run and a control, so a control cannot pass by running something the page would not
  run.

 @param fault - the fault this run plants, absent for a run that plants none

 @returns the step the migration's table takes

 @example
 ```ts
 const step = theDoctorReportStepOf({});
 ```
 */
function theDoctorReportStepOf({ fault }: { readonly fault?: PlantedFault },): TheDoctorReportStep {
  /**
   The fault as the reading's argument: the fault itself, or an argument that names none.
   */
  const reading: { readonly fault?: PlantedFault } = fault === undefined ? {} : { fault };
  /**
   The log this run writes, which names the fault so the controls' answers never share one file.
   */
  const log: string = `guest-step19-migration-doctor-report-${fault === undefined ? 'no-fault' : fault.name}.log`;
  return {
    name: 'read-the-report-the-route-prints',
    section: 'Read the report the route prints on this checkout',
    commands: theReadingCommands(reading),
    markers: theReadingMarkers,
    log,
    timeoutMilliseconds: 1_800_000,
  };
}

/**
 The driver's own environment, read once so a name is a single member access (`AGENTS.md` rule `LFF`'s neighbour: one
 spelling of the program's inputs).
 */
const theEnvironment = process.env;

/**
 The fault the driver's own environment names, absent when the run named none.
 */
const theFaultWord = theEnvironment.STEP19_MIGRATION_DOCTOR_FAULT;

/**
 The reading's step for this run: the page's own, or the same reading with one fault planted and put back.
 */
export const theDoctorReportStep: TheDoctorReportStep = theFaultWord === undefined
  ? theDoctorReportStepOf({})
  : theDoctorReportStepOf({ fault: theFaultNamed({ name: theFaultWord }) });

//endregion The step
