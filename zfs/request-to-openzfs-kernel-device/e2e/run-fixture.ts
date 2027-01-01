// Recipe: the throwaway mvm guest the ZFS binding's live tests run in.
//
// What:  creates an Ubuntu 24.04 guest, installs the tools the plan names, gives
//        the kernel build directory the kernel's own BTF so the module is built
//        with BTF, builds OpenZFS 2.4.4 from the release tarball against the
//        guest's own kernel headers, builds this crate inside the guest, runs the
//        live suites as root and as the delegated account (each failing when a live
//        arm skipped), records versions and teardown evidence, and destroys the
//        guest on request.
// Why the digests: the tarball and the rustup installer are checked against the
//        sha256 this file pins, so the guest is rebuilt from the same bytes.
// Why:   a live request opens /dev/zfs, so it must never run on the host; this guest
//        is the only place the crate's live tests run, and its pools are 1 GiB
//        file-backed images it destroys with each test.
// Why the add tests can be built outside the guest: the host's glibc is newer than Ubuntu 24.04's, so a host-linked
//        binary would not start there; `zfs-add-build` builds the wrapper and its add test program in an Ubuntu 24.04
//        container and writes a nextest archive into `--add-tests-build-dir`, and every `zfs-add-*` arm step runs that
//        one archive on as many prepared guests as the run asks for. A run that names no build keeps the older route
//        that builds inside the guest, where no cross toolchain is needed.
//
// Usage: node e2e/run-fixture.ts <create|prepare|prepare-zfs|run|record|destroy|all|pool|wrapper|arm|
//          zfs-attach-pool|zfs-attach-arm|zfs-gate-arm|zfs-gate-version-arm|zfs-gate-change-arm|
//          zfs-batch-pool|zfs-batch-arm|zfs-batch-teardown|zfs-batch-record|
//          zfs-sweep-pool|zfs-sweep-arm|
//          zfs-add-build|zfs-add-suite|zfs-add-pool|zfs-add-arm|zfs-add-arm-account|zfs-add-boot-before|zfs-add-boot-reboot|
//          zfs-add-boot-plant|zfs-add-boot-after|zfs-add-power-before|zfs-add-power-after|zfs-add-log-draft-before|
//          zfs-add-log-draft-after|zfs-add-teardown|zfs-add-record|zfs-add>
//          [--name <guest>] [--log-dir <dir>] [--crate <dir>] [--keep-guest]
//          [--add-tests-build-dir <dir>]
//          --backend <beam|gcloud|libvirt|auto|ovh> [--guest-image <name>] [--image <template>]
//          [--vcpus <count>] [--memory <gib>] [--needs-vm <need>]... [--delete-after <duration>]
//          [--kernel-release <release>] [--rental <spot|on-demand>] [--quota-wait-seconds <seconds>]
// `--add-tests-build-dir` names the directory `zfs-add-build` writes the wrapper and its `native_binary` test program
// into, built once in an Ubuntu 24.04 container; every `zfs-add-*` and `zfs-sweep-*` arm step reads that directory and
// runs the nextest archive without a compiler in the guest. A run that names no build keeps building inside the guest
// for the add arms. `zfs-add-suite` builds that archive on a rented machine from the pushed commit, makes the same
// share plan the workflow uses, gives every share of the plan a guest of its own side by side, runs the delegated
// account, joined-module and library shares, writes each share's log at `suite-share-<index>/step10-suite.log`,
// gathers the combined log and destroys each guest as soon as its share ends. `--include-joined` turns on the joined
// modules; `--suite-only` and `--suite-repeat` narrow and repeat as the workflow does.
// The backend comes from one place (e2e/guest-backend.ts): `--backend`, then the
// `MVM_BACKEND` environment variable `mvm` itself reads; a run that names neither is refused
// there, before any step reaches a guest. A step whose
// subject is a reboot or a power cut refuses by name on a backend that cannot
// power-cycle its guest, before anything is created.
// `--rental` asks every machine this run rents for spot capacity or an on-demand machine, and `--quota-wait-seconds`
// bounds how long a create waits for its provider's quota before refusing.
// `--guest-image` names an image in a cloud backend's own catalogue, which `prepare`
// still installs and builds against; `--image` names an `mvm` template, which
// `prepare` only asserts. `--vcpus` and `--memory` are the two floors `mvm create`
// takes, forwarded for a backend that has no named catalogue size. `--needs-vm` names a need only a virtual machine
// meets, as `mvm create` takes it; the ones this recipe always asks for are asked for once. `--delete-after` is forwarded to `mvm create`, which
// has Google Cloud delete the machine after that time and refuses it on other providers. `--kernel-release` defaults to the release `libvirt`'s baked
// image boots, and to the release a cloud guest answers with, printed before the build.
// `create` refuses a name `mvm list` already reports, and `all` destroys only a
// guest its own `create` returned, so no run removes another run's guest.
// A create its bound kills, or one that fails after its provider was asked for a
// machine, destroys that machine by the name it asked for, on the backend the run
// resolved, and waits until a listing no longer shows it; when it cannot, the failure
// names the machine, its backend, its state and the command that removes it
// (`create-the-machine-step.ts`). The bound a create runs under is sized from the
// creates this repository recorded and is not the one every other host command gets.
// Every step writes one log per command under the log directory and prints it.

import { mkdir, } from 'node:fs/promises';

// The recipe's own modules are loaded here with dynamic imports because this file's name matches the test-import
// rule's fixture glob for names holding the word fixture joined by a hyphen while the file is a command-line entry
// rather than a test; its
// source modules are the recipe itself, not a package artifact a test should reach. The rule's documented
// out-of-scope form is the dynamic import (doc/planning/oxlint-test-import-eventual-artifact.md).
/**
 The options one run names, read from the command line.
 */
type Options = Awaited<ReturnType<typeof parseFixtureOptions>>;
/**
 The step word a prebuilt guest is prepared for.
 */
const { PREPARE_FOR_PREBUILT_TESTS, } = await import('./the-guest-and-openzfs-paths.ts');
/**
 The refusal of a step whose subject needs a power cycle on a backend that cannot give one.
 */
const { refuseAStepThatNeedsAPowerCycle, } = await import('./guest-backend.ts');
/**
 The parser that reads this run's options and refuses an unknown one.
 */
const { parseFixtureOptions, } = await import('./the-options-a-guest-run-names.ts');
/**
 The refusal of a wrapper build from another repository.
 */
const { refuseAnotherRepositoryForTheWrapperTests, } = await import('./build-the-wrapper-tests-in-the-guest.ts');
/**
 The recipe's own step bindings.
 */
const {
  addSuiteStep,
  buildZfsAddTestsStep,
  createStep,
  destroyStep,
  prepareStep,
  recordStep,
  runStep,
  step10AccountStep,
  step10ArmsStep,
  step10BootAfterStep,
  step10BootBeforeStep,
  step10BootPlantStep,
  step10BootRebootStep,
  step10LogDraftAfterStep,
  step10LogDraftBeforeStep,
  step10OriginSnapshotStep,
  step10PoolStep,
  step10PowerAfterStep,
  step10PowerBeforeStep,
  step10RecordStep,
  step10Step,
  step10TeardownStep,
  wholeSuiteStep,
} = await import('./the-guest-recipe-step-bindings.ts');
/**
 The bindings of the step 3, 4, 6, 7, 16 and sweep arms.
 */
const {
  gateChangeArmStep,
  gateControlArm,
  gateVersionArmStep,
  step16Arm,
  step16PoolStep,
  step16RecordStep,
  step16TeardownStep,
  step3Arm,
  step3PoolStep,
  step4Arm,
  step4PoolStep,
  sweepArmStep,
  sweepPoolStep,
} = await import('./the-recipe-arm-step-bindings.ts');

//region Entry point

/**
 The steps the recipe itself answers, each bound to the recipe's own guest runners.
 */
const steps: Record<string, (checked: Options) => unknown> = {
  create: createStep,
  prepare: prepareStep,
  [PREPARE_FOR_PREBUILT_TESTS]: prepareStep,
  run: runStep,
  record: recordStep,
  destroy: destroyStep,
  wrapper: step3Arm,
  pool: step3PoolStep,
  arm: wholeSuiteStep,
  all: wholeSuiteStep,
};

/**
 The step 4 arms, in one place of their own so a branch that adds other steps merges beside it.
 */
const step4Steps: Record<string, (checked: Options) => unknown> = {
  'zfs-attach-arm': step4Arm,
  'zfs-attach-pool': step4PoolStep,
};

/**
 The steps of the worktree add's pool, arms and power cuts, in one place of their own so a branch that adds other steps
 merges beside it.
 */
const step10Steps: Record<string, (checked: Options) => unknown> = {
  'zfs-add-pool': step10PoolStep,
  'zfs-add-arm-account': step10AccountStep,
  'zfs-add-boot-before': step10BootBeforeStep,
  'zfs-add-boot-reboot': step10BootRebootStep,
  'zfs-add-boot-plant': step10BootPlantStep,
  'zfs-add-boot-after': step10BootAfterStep,
  'zfs-add-power-before': step10PowerBeforeStep,
  'zfs-add-power-after': step10PowerAfterStep,
  'zfs-add-log-draft-before': step10LogDraftBeforeStep,
  'zfs-add-log-draft-after': step10LogDraftAfterStep,
  'zfs-add-teardown': step10TeardownStep,
  'zfs-add-record': step10RecordStep,
};

/**
 The step 6 gate arms, in one place of their own so a branch that adds other steps merges beside it.
 `zfs-gate-arm` runs the control on a guest the recipe prepared; the `run` step runs the same control
 once by itself, so a whole `all` run never reports a skipped gate arm.
 */
const gateSteps: Record<string, (checked: Options) => unknown> = {
  'zfs-gate-arm': gateControlArm,
  'zfs-gate-version-arm': gateVersionArmStep,
  'zfs-gate-change-arm': gateChangeArmStep,
};

/**
 The step 16 arms, in one place of their own so a branch that adds other steps merges beside it.
 `zfs-batch-pool` makes the pool, `zfs-batch-arm` pushes the wrapper and runs the arms against that guest,
 and the record and teardown steps keep the logs and remove what the run made.
 */
const step16Steps: Record<string, (checked: Options) => unknown> = {
  'zfs-batch-pool': step16PoolStep,
  'zfs-batch-teardown': step16TeardownStep,
  'zfs-batch-record': step16RecordStep,
};

/**
 The root sweep's guest test steps, in one place of their own so a branch that adds other steps merges beside it.
 `zfs-sweep-pool` makes the plain pool the tests build their layouts on, and `zfs-sweep-arm` installs the prebuilt
 archive and runs every `zfs_sweep_guest` test against it.
 */
const sweepSteps: Record<string, (checked: Options) => unknown> = {
  'zfs-sweep-pool': sweepPoolStep,
  'zfs-sweep-arm': sweepArmStep,
};

/**
 The GitHub archive builder, loaded with the other recipe modules so its step joins the same dispatch table below.
 */
const {
  buildAddTestsArchiveHere,
  buildLibraryTestsArchiveHere,
} = await import('./building-the-add-tests-archive-here.ts');
/**
 The this-machine plan, module and check steps, loaded here because they belong to the GitHub workflow and not to a guest run.
 */
/**
 The this-machine module step, loaded here because it belongs to the GitHub workflow and not to a guest run.
 */
const {
  runThisMachineAddSuiteModule,
} = await import('./preparing-this-machine-as-the-add-suite-guest.ts');
/**
 The this-machine plan step, loaded here because it belongs to the GitHub workflow and not to a guest run.
 */
const {
  runThisMachineAddSuitePlan,
} = await import('./the-add-suite-on-this-machine.ts');
/**
 The this-machine check step, loaded here because it belongs to the GitHub workflow and not to a guest run.
 */
const {
  runThisMachineAddSuiteCheck,
} = await import('./the-add-suite-on-this-machine-check.ts');
/**
 The step that writes the split suite plans the last check reads from the rented archive list.
 */
const {
  saveRentedSuiteSplitPlans,
} = await import('./saving-the-rented-add-suite-plans.ts');
/**
 The refusal and status of a suite that could not rent a machine.
 */
const {
  NoMachineToRentError,
  NO_MACHINE_TO_RENT_EXIT_STATUS,
} = await import('./the-suite-could-not-rent-a-machine.ts');
/**
 The restart check a GitHub runner drives the reboot guest test with.
 */
const {
  runRestartGuestTestOnThisRunner,
} = await import('./running-a-guest-test-that-restarts-on-this-runner.ts');
/**
 The stop-line check a GitHub runner drives the shutdown guest test with.
 */
const {
  runStopLineGuestTestOnThisRunner,
} = await import('./running-the-stop-line-guest-test-on-this-runner.ts');

/**
 The arguments selecting this guest and its work.
 */
const chosen = await parseFixtureOptions();
await mkdir(
  chosen.logDir,
  {
    recursive: true,
    mode: 0o700,
  },
);

/**
 Select every step through the same list.
 A Map also keeps inherited names such as constructor out of the command line.
 */
const commands: ReadonlyMap<string, (checked: Options) => Promise<void>> = new Map(Object.entries({
  ...steps,
  ...step4Steps,
  ...gateSteps,
  ...step10Steps,
  ...step16Steps,
  ...sweepSteps,
  'zfs-add-build': buildZfsAddTestsStep,
  'zfs-add-archive': buildAddTestsArchiveHere,
  'zfs-add-library-archive': buildLibraryTestsArchiveHere,
  'zfs-add-suite-plan': runThisMachineAddSuitePlan,
  'zfs-add-module': runThisMachineAddSuiteModule,
  'zfs-add-suite-check': runThisMachineAddSuiteCheck,
  'zfs-add-suite-rented-plans': saveRentedSuiteSplitPlans,
  'zfs-add-suite': addSuiteStep,
  'zfs-restart-guest-test': runRestartGuestTestOnThisRunner,
  'zfs-stop-line-guest-test': runStopLineGuestTestOnThisRunner,
  'zfs-add': step10Step,
  'zfs-add-arm': step10ArmsStep,
  'zfs-add-origin-snapshot-arm': step10OriginSnapshotStep,
  'zfs-batch-arm': step16Arm,
},),);
/**
 The add suite's reading of skipped tests lets another step run them only when this recipe has that step.
 */
const { allowedNotRunWithMissingStep, } = await import('./fixture.run-the-zfs-worktree-add-tests.ts');
/**
 The add suite's allowed skips that name a step this recipe does not dispatch.
 */
const missingSteps: readonly string[] = allowedNotRunWithMissingStep(
  new Set(commands.keys(),),
);
if (missingSteps.length > 0)
  throw new Error(missingSteps.join('; ',),);

refuseAStepThatNeedsAPowerCycle({
  backend: chosen.backend,
  step: chosen.step,
},);
refuseAnotherRepositoryForTheWrapperTests({
  step: chosen.step,
  wrapperRepository: chosen.wrapperCrate,
},);

/**
 A refused step can neither dispatch a build nor touch the guest.
 */
const step = commands.get(chosen.step,);
if (step === undefined) {
  /**
   Keep the usage message in sync with the dispatch table.
   */
  const names = [...commands.keys(),];
  throw new Error(`unknown step '${chosen.step}'; use ${names.join(', ',)}`,);
}
try {
  await step(chosen,);
  console.log(`zfs step 2 fixture: step '${chosen.step}' finished; logs in ${chosen.logDir}`);
}
catch (error: unknown) {
  if (error instanceof NoMachineToRentError) {
    console.error(`zfs step 2 fixture: ${error.message}`,);
    process.exitCode = NO_MACHINE_TO_RENT_EXIT_STATUS;
  }
  else {
    throw error;
  }
}

//endregion Entry point
