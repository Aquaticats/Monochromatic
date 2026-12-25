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
//          zfs-protocol-pool|zfs-protocol-arm|zfs-protocol-teardown|zfs-protocol-record|
//          zfs-batch-pool|zfs-batch-arm|zfs-batch-teardown|zfs-batch-record|
//          zfs-sweep-pool|zfs-sweep-arm|
//          zfs-add-build|zfs-add-pool|zfs-add-arm|zfs-add-arm-account|zfs-add-boot-before|zfs-add-boot-reboot|
//          zfs-add-boot-plant|zfs-add-boot-after|zfs-add-power-before|zfs-add-power-after|zfs-add-log-draft-before|
//          zfs-add-log-draft-after|zfs-add-teardown|zfs-add-record|zfs-add>
//          [--name <guest>] [--log-dir <dir>] [--crate <dir>] [--keep-guest]
//          [--add-tests-build-dir <dir>]
//          --backend <beam|gcloud|libvirt|auto|ovh> [--guest-image <name>] [--image <template>]
//          [--vcpus <count>] [--memory <gib>] [--needs-vm <need>]... [--delete-after <duration>]
//          [--kernel-release <release>]
// `--add-tests-build-dir` names the directory `zfs-add-build` writes the wrapper and its `native_binary` test program
// into, built once in an Ubuntu 24.04 container; every `zfs-add-*` and `zfs-sweep-*` arm step reads that directory and
// runs the nextest archive without a compiler in the guest. A run that names no build keeps building inside the guest
// for the add arms.
// The backend comes from one place (e2e/guest-backend.ts): `--backend`, then the
// `MVM_BACKEND` environment variable `mvm` itself reads; a run that names neither is refused
// there, before any step reaches a guest. A step whose
// subject is a reboot or a power cut refuses by name on a backend that cannot
// power-cycle its guest, before anything is created.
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

import { spawnSync, } from 'node:child_process';
import { chmodSync, closeSync, copyFileSync, mkdirSync, openSync, writeFileSync, } from 'node:fs';
import { join, resolve, } from 'node:path';
import { parseArgs, } from 'node:util';

import {
  createBoundsOf,
  type CreateBounds,
  createTheMachine,
  refuseANameThatIsNoName,
} from './create-the-machine-step.ts';
import {
  type GuestBackend,
  refuseAStepThatNeedsAPowerCycle,
  resolveGuestBackend,
} from './guest-backend.ts';
import {
  host,
  hostCapture,
  HOST_COMMAND_TIMEOUT_MS,
  machinesListedIn,
} from './host-commands.ts';
import { loadTheBuiltModuleStep, } from './load-the-built-module-step.ts';
import { loadTheTemplateModuleStep, } from './load-the-template-module-step.ts';
import {
  guestRustAccountEnvironmentLines,
  guestRustInstallScript,
  templateRustChecks,
} from './fixture.rust-tools-for-guest-builds.ts';
import {
  addNextest,
  addTestSteps,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  refuseAnotherRepositoryForTheWrapperTests,
  wrapperTestsBuild,
} from './build-the-wrapper-tests-in-the-guest.ts';
import {
  cargoNextestOnPath,
  requireCompleteZfsAddTestsBuild,
  sha256OfFile,
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,
  ZFS_ADD_TESTS_BUILD_TIMEOUT_MS,
  ZFS_ADD_TESTS_GUEST_FOLDER,
  ZFS_ADD_TESTS_NEXTEST_NAME,
  ZFS_ADD_TESTS_PUSH_TIMEOUT_MS,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
  zfsAddTestsBuildContainerArguments,
  zfsAddTestsBuildFiles,
  zfsAddTestsGuestInstallLines,
  zfsAddTestsGuestInstalledDigestScript,
  zfsAddTestsNextestRunCommand,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  addPool,
  batchPool,
  removeGuestPool,
  sweepPool,
} from './fixture.remove-the-guests-own-pool.ts';
import { batchTestSteps, } from './fixture.run-the-zfs-snapshot-batch-tests.ts';
import {
  sweepTestSteps,
} from './fixture.run-the-zfs-sweep-guest-tests.ts';
import {
  ubuntuGuestBtfLines,
  ubuntuGuestBuildLines,
} from './prepare-the-ubuntu-guest-build.ts';
import {
  UBUNTU_GUEST_PACKAGES,
  ubuntuGuestInstallLines,
} from './prepare-the-ubuntu-guest-install.ts';
import { ubuntuGuestZfsDeviceLines, } from './expose-the-zfs-device-to-the-delegated-account.ts';

//region Constants

/** The guest user mvm's Ubuntu image creates; the delegated arms run as it. */
const ACCOUNT = 'ubuntu';
/** Where OpenZFS 2.4.4 is installed inside the guest. */
const OPENZFS_PREFIX = '/opt/openzfs-2.4.4';
/** Where the release tarball is unpacked inside the guest. */
const OPENZFS_SOURCE = '/root/zfs-2.4.4';
/** The release the design pins, which the module and userspace must report. */
const OPENZFS_RELEASE = '2.4.4-1';
/** The fixture's own directory inside the guest, above its pools' images. */
const FIXTURE_ROOT = '/home/zfs-step-2-fixture';
/**
 Where the crate is unpacked and built inside the guest.
 `/root` is unreadable to the delegated account,
 so the tree lives under `/opt`,
 which every account may traverse.
 */
const CRATE_DIR = '/opt/zfs-step-2-crate';
/** The pool the delegated-account arms use, which the root suite prepares. */
const ACCOUNT_POOL = 'zfsstep2-account';
/**
 The step 3 arm's own fixture root:
 the file-backed pool, its three datasets and the empty snapshot the wrapper's ZFS controls clone.
 It is separate from the step 2 root so neither suite can read the other's leftovers.
 */
const STEP3_FIXTURE_ROOT = '/home/zfs-step-3-fixture';
/** The step 3 pool, whose counters the wrapper's measurement reads. */
const STEP3_POOL = 'zfsstep3';
/** The snapshot of the empty checkout dataset the wrapper's controls clone. */
const STEP3_CLONE_SNAPSHOT = `${STEP3_POOL}/checkout@step-3-clone`;
/**
 Where the wrapper's packages are unpacked inside the guest.
 The paths below keep their repository-relative place,
 because the packages depend on each other by `../../` paths.
 */
const STEP3_WRAPPER_ROOT = '/opt/zfs-step-3-repo';
/** The wrapper crate itself. */
const STEP3_WRAPPER_DIR = `${STEP3_WRAPPER_ROOT}/package/git-policy/cli`;
/** The wrapper executable the arm starts as `git`. */
const STEP3_WRAPPER = `${STEP3_WRAPPER_DIR}/target/release/monochromatic-git-policy-cli`;
/**
 The wrapper crate's own packages and the ones its manifests name by path,
 which are the whole tree the guest needs:
 a crate whose manifest names `../../` must find those directories at the same relative place.
 */
const STEP3_WRAPPER_PACKAGES: readonly string[] = [
  'package/git-policy/cli',
  'package/catalog-specifier/core-rust',
  'package/dependent-version-bump-check/core-rust',
  'package/disposable-test-folders/core-rust',
  'package/fix-packages-after-copying-a-folder/core-rust',
  'package/forbidden-strings/cli',
  'package/forbidden-strings/core',
  'package/jsonc-edit/core-rust',
  'package/linter/monochromatic-lint',
  'package/parallel-work-within-a-budget/core-rust',
  'package/starting-and-watching-programs/core-rust',
  'package/zfs/request-to-openzfs-kernel-device',
];
/** The `PATH` the guest's OpenZFS 2.4.4 userspace needs. */
const OPENZFS_PATH = `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/**
 The kernel release a prepared template (`--image`) must boot when the run names none.
 The module BTF the kernel exposes at {@link MODULE_BTF} exists only for the kernel whose headers the module is built
 against, and such a template brings its module along, so another release is refused here.
 `--kernel-release` names another one, which is what step 23's custom CachyOS template passes.
 */
const EXPECTED_KERNEL_RELEASE = '6.8.0-147-generic';
/** The running kernel's own BTF, which module BTF is built against. */
const KERNEL_BTF = '/sys/kernel/btf/vmlinux';
/** Where the running kernel exposes each loaded module's BTF. */
const MODULE_BTF = '/sys/kernel/btf/zfs';
/**
 sha256 of `zfs-2.4.4.tar.gz`,
 from the project's signed `zfs-2.4.4.sha256.asc` asset
 (`https://github.com/openzfs/zfs/releases/download/zfs-2.4.4/zfs-2.4.4.sha256.asc`).
 */
const OPENZFS_TARBALL_SHA256 = '2a3c70d55a37cc71618a95a60e81ad66530201eb118d37741dc92efcf848c8b1';
/**
 This step runs a prebuilt test without looking for a compiler or installing one.
 */
const PREPARE_FOR_PREBUILT_TESTS = 'prepare-zfs';
/** Seconds one guest download may take before `curl` gives up. */
const DOWNLOAD_TIMEOUT_SECONDS = 300;
/** How often `curl` retries a download that failed mid-transfer. */
const DOWNLOAD_RETRIES = 2;
/** Milliseconds the package install may take on a cold mirror. */
const PREPARE_PACKAGES_TIMEOUT_MS = 1_900_000;
/** Milliseconds the OpenZFS userspace and module build may take. */
const PREPARE_BUILD_TIMEOUT_MS = 2_500_000;
/** Milliseconds the Rust toolchain and `cargo-nextest` install may take. */
const PREPARE_TOOLCHAIN_TIMEOUT_MS = 1_600_000;
/**
 Milliseconds the crate's release build inside the guest may take.
 Measured 2026-12-17 in a two-vCPU guest with the one compiling job and swap file this recipe gives it: the cold
 release test build was still compiling after 24 minutes, and the same build on the tree it left finished in 13m 16s.
 45 minutes leaves room for that cold build on the smallest guest.
 */
const CRATE_BUILD_TIMEOUT_MS = 2_700_000;
/** Milliseconds one live suite may take. */
const SUITE_TIMEOUT_MS = 1_200_000;
/** Milliseconds the version and teardown records may take. */
const RECORD_TIMEOUT_MS = 180_000;
/**
 Seconds the guest's own `timeout` fires before mvm's kill,
 so an overrun is written to
 the guest's log instead of losing the transport.
 */
const GUEST_TIMEOUT_MARGIN_SECONDS = 60;

//endregion Constants

//region Arguments

interface Options {
  readonly step: string;
  readonly name: string;
  readonly logDir: string;
  readonly crate: string;
  readonly wrapperCrate: string;
  readonly keepGuest: boolean;
  /**
   The folder `zfs-add-build` writes the prebuilt wrapper and add test program into, or `undefined` for the older
   route that builds inside the guest.
   */
  readonly addTestsBuildDir: string | undefined;
  /**
   The `mvm` custom template the guest is made from,
   or `undefined` for the Ubuntu 24.04 image the recipe prepares itself.
   */
  readonly image: string | undefined;
  /**
   The image word a cloud backend's own catalogue is asked for,
   or `undefined` for the backend's default.
   A cloud image is a catalogue name, not a template, so `prepare` still installs and builds.
   */
  readonly guestImage: string | undefined;
  /**
   The fewest virtual CPUs `mvm create` is asked for, or `undefined` when this run names none.
   */
  readonly vcpus: string | undefined;
  /**
   The least memory `mvm create` is asked for, in gibibytes, or `undefined` when this run names none.
   */
  readonly memoryGiB: string | undefined;
  /**
   What the caller needs that only a virtual machine gives, as `mvm create --needs-vm` takes it, one entry for each.
   */
  readonly vmNeeds: readonly string[];
  /**
   How long after its start the provider deletes the machine whatever happens here, as `mvm create --delete-after`
   takes it, or `undefined` when this run names none. Only Google Cloud's create takes the option.
   */
  readonly deleteAfter: string | undefined;
  /**
   The kernel release the prepared guest must boot,
   or `undefined` to take the release the guest answers with.
   */
  readonly kernelRelease: string | undefined;
  /** The backend every guest command and every `mvm` of this run is made for. */
  readonly backend: GuestBackend;
}

/**
 The step, the guest name, the log directory, the crate source directory and whether `all` keeps the guest.

 An option this recipe does not know ends the run before any step. It was dropped without a word until 2026-12-23, and the
 rented gate's `--delete-after` never reached `mvm`: its machine had no end although the gate had asked for one.

 @throws TypeError when an option is not one of these, or one that takes a value has none
 */
function parseFixtureOptions(): Options {
  const [step = '', ...rest] = process.argv.slice(2);
  const { values, } = parseArgs({
    args: rest,
    options: {
      'add-tests-build-dir': { type: 'string', },
      backend: { type: 'string', },
      crate: { type: 'string', },
      'delete-after': { type: 'string', },
      'guest-image': { type: 'string', },
      image: { type: 'string', },
      'keep-guest': { type: 'boolean', },
      'kernel-release': { type: 'string', },
      'log-dir': { type: 'string', },
      memory: { type: 'string', },
      name: { type: 'string', },
      'needs-vm': { type: 'string', multiple: true, },
      vcpus: { type: 'string', },
      'wrapper-repository': { type: 'string', },
    },
    strict: true,
  },);
  const packageDir = join(import.meta.dirname, '..');
  const addTestsBuildDir = values['add-tests-build-dir'];
  /**
   The backend word this run gave, or absent when it gave none.
   */
  const backendWord = values.backend;
  return {
    step,
    name: values.name ?? 'zfs-step-2-fixture',
    logDir: values['log-dir'] ?? join(packageDir, 'target', 'e2e-logs'),
    crate: values.crate ?? packageDir,
    wrapperCrate: values['wrapper-repository'] ?? join(import.meta.dirname, '../../../..'),
    keepGuest: values['keep-guest'] ?? false,
    addTestsBuildDir: (addTestsBuildDir === undefined) ? undefined : resolve(addTestsBuildDir,),
    image: values.image,
    guestImage: values['guest-image'],
    vcpus: values.vcpus,
    memoryGiB: values.memory,
    vmNeeds: values['needs-vm'] ?? [],
    deleteAfter: values['delete-after'],
    kernelRelease: values['kernel-release'],
    // The one place this run takes its machine from: the run's own word, then `MVM_BACKEND`; a run that names
    // neither refuses here, before any step reaches a guest.
    backend: resolveGuestBackend({
      ...((backendWord === undefined) ? {} : { raw: backendWord, }),
      env: process.env,
    },),
  };
}

//endregion Arguments

//region Commands

/** Quote one block of shell for the guest's `sh -ec`, quotes included. */
function shellQuote(script: string): string {
  return `'${script.replaceAll("'", `'\\''`)}'`;
}

/** One guest script, its log and the time it may take. */
interface GuestScript {
  readonly options: Options;
  readonly script: string;
  readonly log: string;
  readonly timeout: number;
}

/**
 The shell prefix that runs one guest command as root, trailing space included, or empty text.
 A libvirt guest's command already runs as root through the guest agent, so its prefix is nothing.
 */
function rootPrefixOf(options: Options): string {
  return (options.backend.rootWords.length === 0) ? '' : `${options.backend.rootWords.join(' ')} `;
}

/** The command line one guest script is run by, its name checked first and its bound inside. */
function guestCommandOf({ options, script, timeout }: {
  readonly options: Options;
  readonly script: string;
  readonly timeout: number;
}): string {
  return `test "$(hostname)" = ${options.backend.hostnameOf(options.name)} && ${rootPrefixOf(options)}timeout ${Math.floor(timeout / 1000) - GUEST_TIMEOUT_MARGIN_SECONDS} sh -ec ${shellQuote(script)}`;
}

/** Run one guest script through the guest agent, its output in its own log. */
function guest({ options, script, log, timeout }: GuestScript): void {
  const output = openSync(join(options.logDir, log), 'w', 0o600);
  const command = guestCommandOf({ options, script, timeout, });
  try {
    const result = spawnSync(
      'mvm',
      [...options.backend.mvmArgumentWords, 'exec', options.name, '--', command],
      { stdio: ['ignore', output, output], timeout, },
    );
    if (result.error || result.status !== 0)
      throw result.error ?? new Error(`mvm exec exited ${result.status}; see ${log}`);
  } finally {
    closeSync(output);
  }
}

/** Run one guest script and return what it printed, its output kept in its own log. */
function guestCapture({ options, script, log, timeout }: GuestScript): string {
  const result = spawnSync(
    'mvm',
    [
      ...options.backend.mvmArgumentWords,
      'exec',
      options.name,
      '--',
      `test "$(hostname)" = ${options.backend.hostnameOf(options.name)} && ${script}`,
    ],
    { encoding: 'utf8', timeout, },
  );
  writeFileSync(join(options.logDir, log), `${result.stdout}${result.stderr}`, { mode: 0o600, });
  if (result.error || result.status !== 0)
    throw result.error ?? new Error(`mvm exec exited ${result.status}; see ${log}`);
  return result.stdout;
}

/**
 The environment every live suite reads, as shell assignments.

 Each `*_GUEST` variable carries the guest's own hostname, which is what the crate's arms compare `gethostname()` with
 before they change a dataset; on libvirt that is the name the run gave, and on a cloud backend it is the instance's name.
 */
function fixtureEnvironment(options: Options): string {
  return `MONOCHROMATIC_ZFS_FIXTURE_GUEST=${options.backend.hostnameOf(options.name)} ` +
    `MONOCHROMATIC_ZFS_FIXTURE_SBIN=${OPENZFS_PREFIX}/sbin ` +
    `MONOCHROMATIC_ZFS_FIXTURE_ROOT=${FIXTURE_ROOT} ` +
    `MONOCHROMATIC_ZFS_FIXTURE_ACCOUNT=${ACCOUNT} ` +
    `MONOCHROMATIC_ZFS_FIXTURE_ACCOUNT_POOL=${ACCOUNT_POOL} ` +
    `MONOCHROMATIC_ZFS_FIXTURE_SOURCE=${OPENZFS_SOURCE} ` +
    `MONOCHROMATIC_ZFS_FIXTURE_GATE_EXPECT=compatible`;
}

//endregion Commands

//region Steps

/** The guest names `mvm list` reports, so `create` never adopts one. */
function guestNames(options: Options): readonly string[] {
  const listing: string = hostCapture({
    options,
    command: 'mvm',
    args: [...options.backend.mvmArgumentWords, 'list'],
    log: 'mvm-list-before-create.log',
  });
  return machinesListedIn(listing)
    .map(function nameOf(machine: { readonly name: string }): string {
      return machine.name;
    });
}

/**
 Create the guest, refusing a name another run already holds, and leave no machine behind when it fails.

 The step itself is `create-the-machine-step.ts`, which also holds the bound a create runs under and the removal of a
 machine a failed create asked for.

 @param options - the run's options

 @param bounds - the bounds the create and its removal run under, or {@link createBoundsOf} for the ones every run of
 this recipe takes; a check names shorter ones so a removal on the shipped bounds is not held on this host

 @throws Error naming the name a listing already holds, or the create's own failure beside what became of its machine
 */
function create(options: Options, bounds: CreateBounds = createBoundsOf({ backend: options.backend, },),): void {
  /**
   The image word `mvm create` is given: the run's own catalogue name, then its own template, then the backend's
   default. A libvirt guest's `--image` names a custom template, which `prepare` then only asserts; a cloud
   backend's names a catalogue image, which `prepare` still installs and builds against, so the two are separate
   options.
   */
  const imageWord = options.guestImage ?? options.image ?? options.backend.defaultGuestImage;
  /**
   The size words `mvm create` is given after its image word: the floors a backend without named sizes takes, which a
   gate names so its machine is made at the size its work needs. The caller's needs beside the recipe's own come next,
   and the time after which the provider deletes the machine
   follows them when the caller named one.
   */
  const sizeWords: readonly string[] = [
    ...((options.vcpus === undefined) ? [] : [
      '--vcpus',
      options.vcpus,
    ]),
    ...((options.memoryGiB === undefined) ? [] : [
      '--memory',
      options.memoryGiB,
    ]),
    ...options.vmNeeds
      .filter(function isNotAskedForAlready(need: string): boolean {
        return !options.backend.createMachineKindWords.includes(need);
      })
      .flatMap(function wordsOf(need: string): readonly string[] {
        return ['--needs-vm', need];
      }),
    ...((options.deleteAfter === undefined) ? [] : [
      '--delete-after',
      options.deleteAfter,
    ]),
  ];
  createTheMachine({
    logDir: options.logDir,
    name: options.name,
    backend: options.backend,
    bounds,
    ...((imageWord === undefined) ? {} : { imageWord, }),
    ...((sizeWords.length === 0) ? {} : { sizeWords, }),
  },);
}

/**
 Assert what a custom template must already carry, instead of installing it.

 Step 23's CachyOS template is made by its own build recipe
 (`doc/planning/cli-git-zfs-step-23-host-kernel-qualification-run.md`)
 and carries OpenZFS 2.4.4 userspace and module,
 the unpacked OpenZFS release tree the request numbers come from,
 the Rust toolchain,
 `cargo-nextest`,
 `pahole`,
 `strace` and Git as packages.
 So the recipe neither installs Debian packages
 nor builds the module;
 it loads that module through the template's own package route,
 says which one the guest now runs,
 and checks each other fact the arms below rely on
 and prints what it found,
 so a template that lost one is refused here
 rather than measured.

 The load is the step in `load-the-template-module-step.ts`,
 which keeps `modprobe`'s own words
 and refuses in words when the module the template was built with
 is not the one running
 (issue 6644).

 @param options - the run's options, naming the expected kernel release

 @throws Error when the guest boots another release or lacks one of those parts
 */
function prepareFromTemplate(options: Options): void {
  const checks = [
    'set -eu',
    'echo "== the release this guest boots"',
    'uname --kernel-release',
    `test "$(uname --kernel-release)" = ${options.kernelRelease ?? EXPECTED_KERNEL_RELEASE}`,
    'echo "== the module and userspace the design pins"',
    ...loadTheTemplateModuleStep({ label: 'prepare', release: OPENZFS_RELEASE, }),
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version`,
    `test -f ${MODULE_BTF}`,
    'test -f /sys/kernel/btf/vmlinux',
    'echo "== the release tree the request numbers come from"',
    `test -d ${OPENZFS_SOURCE}`,
    `ls ${OPENZFS_SOURCE}/include/zfs_fletcher.h`,
    'echo "== the tools the arms start"',
    ...(options.step === PREPARE_FOR_PREBUILT_TESTS ? [] : templateRustChecks),
    'git --version',
    'pahole --version',
    'strace --version | head --lines=1',
    'echo "== the fixture root"',
    `mkdir --parents ${FIXTURE_ROOT}`,
    `chmod 0755 ${FIXTURE_ROOT}`,
  ].join('\n');
  guest({ options, script: checks, log: 'guest-prepare-template.log', timeout: RECORD_TIMEOUT_MS });
}

/**
 The kernel release this run prepares against and checks.

 It is the release the guest answers with, read from the guest and printed before anything is built against it, so every
 run records the kernel it measured. No backend keeps one release: a provider moves its catalogue's image without
 asking, and mvm bakes its own Ubuntu image again whenever a pinned tool moves
 (`doc/planning/mvm-default-images-carry-the-repositorys-dev-tools.md`).

 @param options - the run's options

 @returns the release every prepared-guest check and build uses

 @throws Error when the guest answers no release at all
 */
function kernelReleaseOf(options: Options): string {
  if (options.kernelRelease !== undefined)
    return options.kernelRelease;
  const answered = guestCapture({
    options,
    script: 'uname --kernel-release',
    log: 'guest-kernel-release.log',
    timeout: RECORD_TIMEOUT_MS,
  }).trim();
  if (answered.length === 0)
    throw new Error(`guest '${options.name}' answered no kernel release`);
  console.log(`the guest '${options.name}' boots kernel ${answered}, which this run prepares against`);
  return answered;
}

/**
 Prepare OpenZFS and the tools the requested suite needs.

 @param options - guest and kernel selection, including the step that uses a prebuilt binary

 @throws Error when preparing the guest or checking the installed components fails
 */
function prepare(options: Options): void {
  if (options.image !== undefined) {
    prepareFromTemplate(options);
  } else {
    prepareUbuntu(
      options,
      kernelReleaseOf(options),
    );
  }
  if (options.step === PREPARE_FOR_PREBUILT_TESTS)
    return;
  guest({
    options,
    script: guestRustInstallScript({
      retries: DOWNLOAD_RETRIES,
      downloadTimeoutSeconds: DOWNLOAD_TIMEOUT_SECONDS,
    },),
    log: 'guest-toolchain.log',
    timeout: PREPARE_TOOLCHAIN_TIMEOUT_MS,
  },);
}

/** Install the guest's packages, kernel headers and OpenZFS 2.4.4 in the Ubuntu guest. */
function prepareUbuntu(options: Options, kernelRelease: string): void {
  const install = ubuntuGuestInstallLines({
    packages: UBUNTU_GUEST_PACKAGES,
    openZfsTarballUrl: 'https://github.com/openzfs/zfs/releases/download/zfs-2.4.4/zfs-2.4.4.tar.gz',
    openZfsTarballSha256: OPENZFS_TARBALL_SHA256,
    openZfsTarballPath: '/root/zfs-2.4.4.tar.gz',
    expectedKernelRelease: kernelRelease,
    fixtureRoot: FIXTURE_ROOT,
    prepareLog: '/root/zfs-prepare.log',
    rootDirectory: '/root',
    modulesDirectory: '/lib/modules',
    sysDirectory: '/sys',
    downloadRetries: DOWNLOAD_RETRIES,
    downloadTimeoutSeconds: DOWNLOAD_TIMEOUT_SECONDS,
  },);
  guest({ options, script: install.join('\n',), log: 'guest-prepare.log', timeout: PREPARE_PACKAGES_TIMEOUT_MS });

  const build = [
    ...ubuntuGuestBuildLines({
      openZfsPrefix: OPENZFS_PREFIX,
      openZfsSource: OPENZFS_SOURCE,
      rootDirectory: '/root',
      sysDirectory: '/sys',
      procDirectory: '/proc',
      bootDirectory: '/boot',
      modulesDirectory: '/lib/modules',
      sourceDirectory: '/usr/src/linux-zfs-headers',
      kernelDownloadRetries: DOWNLOAD_RETRIES,
      kernelDownloadTimeoutSeconds: DOWNLOAD_TIMEOUT_SECONDS,
      buildLog: '/root/zfs-build.log',
    },),
    ...loadTheBuiltModuleStep({ label: 'prepare', }),
    ...ubuntuGuestZfsDeviceLines({},),
    ...ubuntuGuestBtfLines({
      rootDirectory: '/root',
      sysDirectory: '/sys',
      modulesDirectory: '/lib/modules',
      buildLog: '/root/zfs-build.log',
    },),
    `test -f ${MODULE_BTF}`,
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version >> /root/zfs-build.log 2>&1`,
    `test "$(cat /sys/module/zfs/version)" = ${OPENZFS_RELEASE}`,
    'tail --lines=20 /root/zfs-build.log',
  ].join('\n');
  guest({ options, script: build, log: 'guest-build.log', timeout: PREPARE_BUILD_TIMEOUT_MS });
}

/** Push the crate, build it inside the guest, and run the root and account suites. */
function run(options: Options): void {
  const tarball = join(options.logDir, 'subject.tar.gz');
  host({
    options,
    command: 'tar',
    args: ['--create', '--gzip', '--file', tarball, '--exclude=target', '--directory', options.crate, '.'],
    log: 'host-package.log',
  });
  host({
    options,
    command: 'mvm',
    args: [...options.backend.mvmArgumentWords, 'push', options.name, tarball, options.backend.pushDestinationOf('subject.tar.gz')],
    log: 'guest-push.log',
  });
  const build = [
    'set -eu',
    // A libvirt push lands in the guest's shared folder and keeps only the file name; a
    // cloud push honours the path. Both routes end with the tarball at /root.
    `if test -f ${options.backend.pushedFolder}/subject.tar.gz; then cp ${options.backend.pushedFolder}/subject.tar.gz /root/subject.tar.gz; fi`,
    `rm --recursive --force ${CRATE_DIR}`,
    `mkdir --parents ${CRATE_DIR}`,
    `tar --extract --gzip --file /root/subject.tar.gz --directory ${CRATE_DIR}`,
    `cd ${CRATE_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    'cargo build --release --tests --locked > /root/zfs-crate-build.log 2>&1',
    'tail --lines=3 /root/zfs-crate-build.log',
  ].join('\n');
  guest({ options, script: build, log: 'guest-crate-build.log', timeout: CRATE_BUILD_TIMEOUT_MS });

  // The root suite excludes the delegated arms, so no live test may skip here:
  // an arm that skipped would be a passing test whose assertions never ran, and
  // `SKIP <test>` at column 0 is what a returning live test prints. The match is
  // `^SKIP live_` because a returning live test names itself `live_...`; the
  // device-free `fixture_tests` prints the host-run notice while proving that
  // branch, and it is not a live arm.
  //
  // The absence check is an explicit `if`, because POSIX `set -e` ignores a
  // command whose status is inverted by `!`, so `! grep --quiet` would never
  // stop the script.
  // `--no-capture` runs the tests serially and prints their output, so the
  // suite's `MEASUREMENT` lines are in the log. `--filterset` (not `-E`) and the
  // long flags below keep every option spelled out.
  const rootSuite = [
    'set -eu',
    `cd ${CRATE_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    `export ${fixtureEnvironment(options)}`,
    'if cargo nextest run --release --locked --run-ignored all --no-fail-fast --status-level all ' +
      '--no-capture --filterset "not test(live_account_tests)" ' +
      '> /root/zfs-root-suite.log 2>&1; then status=0; else status=$?; fi',
    'tail --lines=30 /root/zfs-root-suite.log',
    'test "$status" = 0',
    `if grep --quiet '^SKIP live_' /root/zfs-root-suite.log; then echo 'a live arm returned without running'; exit 1; fi`,
    `if grep --quiet '^SKIP gate_arm' /root/zfs-root-suite.log; then echo 'the gate arm returned without running'; exit 1; fi`,
    `grep --quiet '^MEASUREMENT gate ' /root/zfs-root-suite.log`,
    `grep --quiet '^MEASUREMENT guest kernel=' /root/zfs-root-suite.log`,
    `grep --quiet '^layout zfs_cmd bytes=' /root/zfs-root-suite.log`,
    `grep --quiet '^MEASUREMENT promoted-batch ' /root/zfs-root-suite.log`,
    `grep --quiet '^MEASUREMENT snapshot-ioctl ' /root/zfs-root-suite.log`,
  ].join('\n');
  guest({ options, script: rootSuite, log: 'guest-root-suite.log', timeout: SUITE_TIMEOUT_MS });

  // The account episode is its own script so the delegated run keeps every
  // assertion without a second layer of shell quoting: the suite must pass, no
  // live arm may skip (the same explicit check, for the same `set -e` reason),
  // and a line only a delegated arm prints must be there.
  const accountScript = [
    'set -eu',
    `cd ${CRATE_DIR}`,
    'if cargo nextest run --release --locked --run-ignored all --no-fail-fast --status-level all ' +
      '--no-capture --filterset "test(live_account_tests)" ' +
      `> /home/${ACCOUNT}/zfs-account-suite.log 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=30 /home/${ACCOUNT}/zfs-account-suite.log`,
    'test "$status" = 0',
    `if grep --quiet '^SKIP live_' /home/${ACCOUNT}/zfs-account-suite.log; then echo 'a live arm returned without running'; exit 1; fi`,
    `grep --quiet '^MEASUREMENT account ' /home/${ACCOUNT}/zfs-account-suite.log`,
  ].join('\n');
  const accountSuite = [
    'set -eu',
    `chown --recursive ${ACCOUNT}:${ACCOUNT} ${CRATE_DIR}`,
    `if test ! -d /home/${ACCOUNT}/.cargo; then cp --archive /root/.cargo /home/${ACCOUNT}/.cargo; fi`,
    `if test -d /root/.rustup; then cp --archive /root/.rustup /home/${ACCOUNT}/.rustup; fi`,
    `chown --recursive ${ACCOUNT}:${ACCOUNT} /home/${ACCOUNT}/.cargo`,
    `if test -e /home/${ACCOUNT}/.rustup; then chown --recursive ${ACCOUNT}:${ACCOUNT} /home/${ACCOUNT}/.rustup; fi`,
    ...guestRustAccountEnvironmentLines({ accountHome: `/home/${ACCOUNT}`, },),
    `chown --recursive ${ACCOUNT}:${ACCOUNT} /home/${ACCOUNT}/.cargo`,
    `runuser --preserve-environment --user ${ACCOUNT} -- env HOME=/home/${ACCOUNT} ` +
      `CARGO_HOME=/home/${ACCOUNT}/.cargo RUSTUP_HOME=$account_rustup_home ` +
      `PATH=/home/${ACCOUNT}/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin ` +
      `${fixtureEnvironment(options)} ` +
      `sh -ec ${shellQuote(accountScript)}`,
  ].join('\n');
  guest({ options, script: accountSuite, log: 'guest-account-suite.log', timeout: SUITE_TIMEOUT_MS });
}

/** Record versions, the assertions' environment and the teardown evidence. */
function record(options: Options): void {
  const versions = [
    'set -eu',
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version`,
    'git --version',
    'pahole --version',
    'strace --version | head --lines=1',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/zfs-versions.log',
  ].join('\n');
  guest({ options, script: versions, log: 'guest-versions.log', timeout: RECORD_TIMEOUT_MS });
  const teardown = [
    'set -eu',
    '{ echo "pools after the suites:"',
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zpool list -H -o name || true`,
    'echo "datasets after the suites:"',
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs list -H -o name -r || true`,
    'echo "pool images left:"',
    `find ${FIXTURE_ROOT} -name 'pool.img' -print`,
    '} | tee /root/zfs-teardown.log',
  ].join('\n');
  guest({ options, script: teardown, log: 'guest-teardown.log', timeout: RECORD_TIMEOUT_MS });
  const share = [
    'set -eu',
    `test -d ${options.backend.pushedFolder}`,
    `cp /root/zfs-root-suite.log /home/${ACCOUNT}/zfs-account-suite.log /root/zfs-versions.log /root/zfs-teardown.log ${options.backend.pushedFolder}/`,
  ].join('\n');
  guest({ options, script: share, log: 'guest-share-logs.log', timeout: RECORD_TIMEOUT_MS });
  for (
    const [from, to] of [
      [`${options.backend.pushedFolder}/zfs-root-suite.log`, 'root-suite.log'],
      [`${options.backend.pushedFolder}/zfs-account-suite.log`, 'account-suite.log'],
      [`${options.backend.pushedFolder}/zfs-versions.log`, 'versions.log'],
      [`${options.backend.pushedFolder}/zfs-teardown.log`, 'teardown.log'],
    ] as const
  ) {
    host({
      options,
      command: 'mvm',
      args: [...options.backend.mvmArgumentWords, 'pull', options.name, from, join(options.logDir, to)],
      log: `host-pull-${to}`,
    });
  }
}

//region The step 3 arm: the wrapper's ZFS clone controls

/**
 The environment the wrapper's ZFS controls read inside the guest.
 The guest variable is what lets an arm change a dataset at all: on any other machine the helper refuses,
 because everything ZFS-changing runs in this throwaway guest and never on the host.
 */
function step3Environment(options: Options): string {
  return `CLI_GIT_TEST_ROOT=${STEP3_FIXTURE_ROOT}/checkout ` +
    `CLI_GIT_ZFS_FIXTURE_GUEST=${options.backend.hostnameOf(options.name)} ` +
    `CLI_GIT_ZFS_TOOL_DIRECTORY=${OPENZFS_PREFIX}/sbin ` +
    `CLI_GIT_ZFS_SECOND_DATASET=${STEP3_FIXTURE_ROOT}/second ` +
    `CLI_GIT_ZFS_DIFFERENT_KEY_DATASET=${STEP3_FIXTURE_ROOT}/diffkey ` +
    `CLI_GIT_ZFS_CLONE_SNAPSHOT=${STEP3_CLONE_SNAPSHOT} ` +
    `CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1`;
}

/**
 Check the module selected by `prepare` before a worktree test touches its pool.
 A template installs the module as a package and has no files from a guest build under `extra/`.
 On a guest that builds its own module, a plain `modprobe` could load the distribution's version.

 @param options - use the same image choice that determined how the guest was prepared

 @returns shell lines checking the expected module before the first pool command
 */
function worktreeAddModuleStep(options: Options, label: string = 'step 10',): readonly string[] {
  if (options.image !== undefined)
    return loadTheTemplateModuleStep({ label, release: OPENZFS_RELEASE, },);
  return loadTheBuiltModuleStep({ label, },);
}

/** The OpenZFS userspace's library and program paths, as shell assignments. */
const STEP3_OPENZFS = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=/root/.cargo/bin:${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;

/**
 Make the step 3 pool:
 a 1 GiB encrypted image,
 the checkout dataset the fixture root stands on,
 a second dataset under the same key,
 a dataset that is an encryption root of its own,
 and an empty snapshot of the checkout dataset for the controls that need a mounted clone.
 */
function step3Pool(options: Options): void {
  const script = [
    'set -eu',
    `export ${STEP3_OPENZFS}`,
    `mkdir --parents ${STEP3_FIXTURE_ROOT}`,
    `if zpool list -H -o name | grep --quiet "^${STEP3_POOL}$"; then zpool destroy -f ${STEP3_POOL}; fi`,
    `rm --recursive --force ${STEP3_FIXTURE_ROOT}/checkout ${STEP3_FIXTURE_ROOT}/second ${STEP3_FIXTURE_ROOT}/diffkey ${STEP3_FIXTURE_ROOT}/late`,
    `rm --force ${STEP3_FIXTURE_ROOT}/pool.img ${STEP3_FIXTURE_ROOT}/raw-key ${STEP3_FIXTURE_ROOT}/other-key`,
    `truncate --size 1G ${STEP3_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP3_FIXTURE_ROOT}/raw-key`,
    `head --bytes 32 /dev/urandom > ${STEP3_FIXTURE_ROOT}/other-key`,
    // The recordsize, the compression and the encryption are the measurements' fixture's, so the counters this run
    //  reads are of the pool the plan measured on.
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP3_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 ${STEP3_POOL} ${STEP3_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=${STEP3_FIXTURE_ROOT}/checkout ${STEP3_POOL}/checkout`,
    `zfs create -o mountpoint=${STEP3_FIXTURE_ROOT}/second ${STEP3_POOL}/second`,
    `zfs create -o mountpoint=${STEP3_FIXTURE_ROOT}/diffkey -o encryption=aes-256-gcm -o keyformat=raw -o keylocation=file://${STEP3_FIXTURE_ROOT}/other-key ${STEP3_POOL}/diffkey`,
    // The snapshot is taken while the checkout dataset holds nothing but its mountpoint, so a clone of it mounts empty
    //  and an add can fill it.
    `zfs snapshot ${STEP3_CLONE_SNAPSHOT}`,
    'echo "step 3: block cloning switch $(cat /sys/module/zfs/parameters/zfs_bclone_enabled)"',
    `zfs list -o name,mountpoint,encryptionroot,mounted -r ${STEP3_POOL}`,
    `zpool get -H -o property,value bcloneused,bclonesaved,bcloneratio ${STEP3_POOL}`,
  ].join('\n');
  guest({ options, script, log: 'step3-pool.log', timeout: RECORD_TIMEOUT_MS });
}

/** Push the wrapper crate, build its tests inside the guest, and run the ZFS controls and the measurement. */
function step3Arms(options: Options): void {
  const tarball = join(options.logDir, 'wrapper.tar.gz');
  host({
    options,
    command: 'tar',
    args: ['--create', '--gzip', '--file', tarball, '--exclude=target', '--exclude=node_modules', '--directory', options.wrapperCrate, ...STEP3_WRAPPER_PACKAGES],
    log: 'step3-host-package.log',
  });
  host({
    options,
    command: 'mvm',
    args: [...options.backend.mvmArgumentWords, 'push', options.name, tarball, options.backend.pushDestinationOf('wrapper.tar.gz')],
    log: 'step3-guest-push.log',
  });
  const build = [
    'set -eu',
    `if test -f ${options.backend.pushedFolder}/wrapper.tar.gz; then cp ${options.backend.pushedFolder}/wrapper.tar.gz /root/wrapper.tar.gz; fi`,
    // The tree is unpacked over the one the last run left, so the build directory it already holds is reused and a
    //  changed file is the only thing rebuilt; a file this revision dropped stays behind, and nothing reads it.
    `mkdir --parents ${STEP3_WRAPPER_ROOT}`,
    `tar --extract --gzip --file /root/wrapper.tar.gz --directory ${STEP3_WRAPPER_ROOT}`,
    `cd ${STEP3_WRAPPER_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    // The guest has a network, and the crate's own lockfile is what it builds, so the build is the one a person gets
    //  from this commit rather than a set of versions this recipe would pin.
    // One compiling job and a swap file keep the test build inside the guest: the crate's test build reaches about
    //  6.7 to 6.9 GiB in one rustc, and two jobs filled an 8 GiB guest to 7.45 GiB before a kill.
    'if ! swapon --show | grep --quiet /swapfile; then fallocate --length 6G /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi',
    'if cargo build --release --tests --locked --jobs 1 > /root/step3-wrapper-build.log 2>&1; then status=0; else status=$?; fi',
    'tail --lines=40 /root/step3-wrapper-build.log',
    'test "$status" = 0',
  ].join('\n');
  guest({ options, script: build, log: 'step3-wrapper-build.log', timeout: CRATE_BUILD_TIMEOUT_MS });

  // The arms run one at a time: the pool's block-clone counters count the whole pool, and the arm that proves the end of
  //  the clone rung turns the kernel's one block-cloning switch off for its own length.
  const suite = [
    'set -eu',
    `cd ${STEP3_WRAPPER_DIR}`,
    `export ${STEP3_OPENZFS}`,
    // The binary controls put their sockets in a folder under this account's home, which an `mvm exec` without a login
    //  shell does not set.
    'export HOME=/root',
    `export ${step3Environment(options)}`,
    'if cargo nextest run --release --test-threads 1 --no-fail-fast --status-level all --no-capture ' +
      '--test native_binary --filterset "test(worktree_clone_zfs)" ' +
      '> /root/step3-suite.log 2>&1; then status=0; else status=$?; fi',
    'if cargo nextest run --release --test-threads 1 --no-fail-fast --status-level all --no-capture ' +
      '--lib --filterset "test(zfs_a_real_mount_answers_with_its_kind)" ' +
      '>> /root/step3-suite.log 2>&1; then real_status=0; else real_status=$?; fi',
    'tail --lines=40 /root/step3-suite.log',
    'test "$status" = 0',
    'test "$real_status" = 0',
    'if grep --quiet "ZFS CONTROL NOT RUN" /root/step3-suite.log; then echo "a ZFS control did not run"; exit 1; fi',
    'grep --quiet "zfs_a_real_mount_answers_with_its_kind" /root/step3-suite.log',
    'grep --quiet "^MEASUREMENT zfs clone saved" /root/step3-suite.log',
  ].join('\n');
  guest({ options, script: suite, log: 'step3-suite.log', timeout: SUITE_TIMEOUT_MS });
}

/** One late-mount arm: what a confined consumer already started sees of a clone mounted afterwards. */
interface VisibilityArm {
  readonly propagation: string;
  readonly parentBind: boolean;
  readonly expected: 'VISIBLE' | 'HIDDEN';
}

/**
 The four arms the acceptance text names: shared and private propagation, with and without the read-only parent bind.
 The expected words are the measured ones of the step 3 run of 2026-11-20, not a guess: a read-only bind of the worktrees
 parent hides a mount made afterwards only under a private checkout, and a shared checkout propagates it into the
 consumer under the bind too. The design proposal's "Confined callers" says such a bind "can hide" a later mount, which
 holds for the private arm alone; the step 3 report records that reading.
 */
const VISIBILITY_ARMS: readonly VisibilityArm[] = [
  { propagation: 'shared', parentBind: false, expected: 'VISIBLE' },
  { propagation: 'private', parentBind: false, expected: 'HIDDEN' },
  { propagation: 'shared', parentBind: true, expected: 'VISIBLE' },
  { propagation: 'private', parentBind: true, expected: 'HIDDEN' },
];

/** The shell one confined consumer runs, quoted for the outer script. */
function lateMountConsumer(arm: VisibilityArm): string {
  const lines = [
    'set -u',
    `if test ${arm.parentBind ? 'yes' : 'no'} = yes; then mount --rbind ${STEP3_FIXTURE_ROOT} ${STEP3_FIXTURE_ROOT}; mount --options remount,ro,bind ${STEP3_FIXTURE_ROOT}; fi`,
    `: > /tmp/step3-gate-7-ready`,
    // The host writes the go file after it mounts the clone; the loop is bounded so a lost signal still ends the arm.
    `i=0`,
    `while test ! -e ${STEP3_FIXTURE_ROOT}/gate-7-go; do i=$((i + 1)); if test $i -gt 150; then break; fi; sleep 0.1; done`,
    `if test -e ${STEP3_FIXTURE_ROOT}/late/marker; then echo VISIBLE > /tmp/step3-gate-7-result; else echo HIDDEN > /tmp/step3-gate-7-result; fi`,
  ];
  return lines.join('\n');
}

/** One late-mount arm's shell: start the consumer, mount the clone after it, signal it, and read what it saw. */
function lateMountArm(arm: VisibilityArm): readonly string[] {
  const consumer =
    `runuser --preserve-environment --user ${ACCOUNT} -- env HOME=/home/${ACCOUNT} PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin ` +
    `unshare --user --map-root-user --mount --propagation ${arm.propagation} -- sh -ec ${shellQuote(lateMountConsumer(arm))}`;
  return [
    `rm --force /tmp/step3-gate-7-ready /tmp/step3-gate-7-result ${STEP3_FIXTURE_ROOT}/gate-7-go`,
    `if mountpoint --quiet ${STEP3_FIXTURE_ROOT}/late; then zfs unmount ${STEP3_POOL}/gate-7-late; fi`,
    `${consumer} &`,
    'consumer=$!',
    'i=0',
    'while test ! -e /tmp/step3-gate-7-ready; do i=$((i + 1)); if test $i -gt 150; then break; fi; sleep 0.1; done',
    `zfs mount ${STEP3_POOL}/gate-7-late`,
    `echo go > ${STEP3_FIXTURE_ROOT}/gate-7-go`,
    'wait $consumer',
    'seen=$(cat /tmp/step3-gate-7-result)',
    `echo "gate 7 late-mount propagation=${arm.propagation} parent-bind=${arm.parentBind ? 'yes' : 'no'}: $seen (expected ${arm.expected})"`,
    `test "$seen" = ${arm.expected}`,
    `zfs unmount ${STEP3_POOL}/gate-7-late`,
    `rm --force ${STEP3_FIXTURE_ROOT}/gate-7-go`,
  ];
}

/**
 What:
  H1 gate 7, as the plan's acceptance text quotes it, run inside the guest.
 Why:
  The confined consumer the wrapper will serve is a user namespace,
  and OpenZFS declares `FS_USERNS_MOUNT`,
  so the gate asks whether a confined
   namespace can attach a clone at all,
  what a permitted host mount shows as the control,
  what a consumer already running sees of a mount made later,
   and whether rung 2 still serves an add inside that consumer.
  `kernel.apparmor_restrict_unprivileged_userns` is 1 on this guest,
  which makes a confined consumer's mount attempt fail for the wrong reason,
  so the arms set it to 0 and say so in their log.
 */
function step3GateSeven(options: Options): void {
  const mountAttempt = (flags: string): string => {
    const option = flags.length === 0 ? '' : ` ${flags}`;
    return [
      `mkdir --parents /tmp/step3-gate-7-mount`,
      `if mount -t zfs${option} ${STEP3_POOL}/gate-7-clone /tmp/step3-gate-7-mount 2>/tmp/step3-gate-7-mount-error; then`,
      `  echo "CONFINED MOUNT ATTACHED${option}"; umount /tmp/step3-gate-7-mount`,
      `else`,
      `  echo "CONFINED MOUNT REFUSED${option}: $(tr --squeeze-repeats " " < /tmp/step3-gate-7-mount-error)"`,
      `fi`,
    ].join('\n');
  };
  const confined = (script: string): string =>
    `runuser --preserve-environment --user ${ACCOUNT} -- env HOME=/home/${ACCOUNT} LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin ` +
    `unshare --user --map-root-user --mount --propagation private -- sh -ec ${shellQuote(script)}`;
  const reflink = [
    'set -eu',
    `mkdir --parents ${STEP3_FIXTURE_ROOT}/checkout/account/repo`,
    `cd ${STEP3_FIXTURE_ROOT}/checkout/account/repo`,
    'git init --quiet --initial-branch=main',
    'mkdir --parents src',
    'printf "leaf\\n" > src/leaf.txt',
    // The clone rung declines a tree whose files average below its measured copy edge (about 8001 bytes a file on ZFS),
    //  so the fixture carries one bulk file above it.
    'head --bytes 32768 /dev/zero > src/bulk.bin',
    // The files are aged past the index's raciness window and the index refreshed, so the source is provably clean and the
    //  clone rung is offered it; a file written in the same second as its own index entry is no proof either way.
    `touch --date "2 minutes ago" src/leaf.txt src/bulk.bin`,
    'git add --all',
    'git -c user.name=Fixture -c user.email=fixture@example.invalid commit --quiet --message=files',
    'git update-index --refresh',
    `PATH=${STEP3_FIXTURE_ROOT}/checkout/account/bin:/usr/bin:/bin MONOCHROMATIC_VERBOSE=true git worktree add --quiet -b reflink-arm ../reflink-arm 2> /tmp/step3-gate-7-reflink.log`,
    'grep --quiet "clones served" /tmp/step3-gate-7-reflink.log',
    'echo "gate 7 confined consumer: rung 2 served the add inside the user namespace"',
  ].join('\n');
  const script = [
    'set -eu',
    `export ${STEP3_OPENZFS}`,
    'echo "gate 7: kernel.apparmor_restrict_unprivileged_userns before the arms $(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"',
    // A confined consumer's mount attempt fails for the wrong reason while this is 1, so the arms take it to 0; the file
    //  is the kernel's and this guest is thrown away.
    'echo 0 > /proc/sys/kernel/apparmor_restrict_unprivileged_userns',
    'echo "gate 7: kernel.apparmor_restrict_unprivileged_userns during the arms $(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"',
    // The clone the mount arms ask for, with a marker inside it, and the account's own place on the checkout dataset.
    `zfs destroy -r ${STEP3_POOL}/gate-7-clone 2>/dev/null || true`,
    `mkdir --parents ${STEP3_FIXTURE_ROOT}/gate-7-clone-slot`,
    `zfs clone -o mountpoint=${STEP3_FIXTURE_ROOT}/gate-7-clone-slot ${STEP3_CLONE_SNAPSHOT} ${STEP3_POOL}/gate-7-clone`,
    `echo marker > ${STEP3_FIXTURE_ROOT}/gate-7-clone-slot/marker`,
    `rm --recursive --force ${STEP3_FIXTURE_ROOT}/checkout/account`,
    `mkdir --parents ${STEP3_FIXTURE_ROOT}/checkout/account/bin`,
    `chown --recursive ${ACCOUNT}:${ACCOUNT} ${STEP3_FIXTURE_ROOT}/checkout/account`,
    `ln --symbolic ${STEP3_WRAPPER} ${STEP3_FIXTURE_ROOT}/checkout/account/bin/git`,
    `echo "gate 7: OpenZFS declares the flag the gate asks about: $(grep --count FS_USERNS_MOUNT ${OPENZFS_SOURCE}/module/os/linux/zfs/zpl_super.c) lines of zpl_super.c"`,
    // The permitted host mount is the control: without it a refusal proves nothing. The clone mounted itself as it was
    //  created, so it is unmounted first and mounted again as the arm's own mount.
    `zfs unmount ${STEP3_POOL}/gate-7-clone`,
    `zfs mount ${STEP3_POOL}/gate-7-clone`,
    `grep --fixed-strings --quiet "${STEP3_FIXTURE_ROOT}/gate-7-clone-slot" /proc/self/mountinfo`,
    'echo "gate 7 control: root mounted the clone at the slot"',
    `zfs unmount ${STEP3_POOL}/gate-7-clone`,
    // A confined namespace may not attach it with any flags, whatever OpenZFS declares.
    `confined_mounts=$(${confined([mountAttempt(''), mountAttempt('-o ro'), mountAttempt('-o rw'), mountAttempt('-o zfsutil'), mountAttempt('-o ro,zfsutil'), 'echo "gate 7: in-namespace user $(id -u)"'].join('\n'))})`,
    'echo "$confined_mounts"',
    'if echo "$confined_mounts" | grep --quiet "CONFINED MOUNT ATTACHED"; then echo "a confined namespace attached the clone"; exit 1; fi',
    'echo "gate 7: every confined mount attempt was refused"',
    // The late-mount arms: the clone is created unmounted with a marker, and mounted after the consumer starts.
    `zfs destroy -r ${STEP3_POOL}/gate-7-late 2>/dev/null || true`,
    `zfs clone -o mountpoint=${STEP3_FIXTURE_ROOT}/late ${STEP3_CLONE_SNAPSHOT} ${STEP3_POOL}/gate-7-late`,
    `echo marker > ${STEP3_FIXTURE_ROOT}/late/marker`,
    `zfs unmount ${STEP3_POOL}/gate-7-late`,
    ...VISIBILITY_ARMS.flatMap((arm: VisibilityArm) => { return lateMountArm(arm); }),
    // Rung 2 inside the confined consumer.
    // Rung 2 inside the confined consumer, with the pool's own count around it: the add must be served by clones and the
    //  pool must show the blocks it shared.
    `zpool sync ${STEP3_POOL}`,
    `cloned_before=$(zpool get -H -p -o value bcloneused ${STEP3_POOL})`,
    `confined_reflink=$(${confined(reflink)})`,
    'echo "$confined_reflink"',
    `zpool sync ${STEP3_POOL}`,
    `cloned_after=$(zpool get -H -p -o value bcloneused ${STEP3_POOL})`,
    'echo "gate 7: the confined add counted $((cloned_after - cloned_before)) cloned bytes"',
    'test $((cloned_after - cloned_before)) -gt 0',
    `zfs destroy -r ${STEP3_POOL}/gate-7-late`,
    `zfs destroy -r ${STEP3_POOL}/gate-7-clone`,
  ].join('\n');
  guest({ options, script, log: 'step3-gate-7.log', timeout: SUITE_TIMEOUT_MS });
}

/** Destroy the step 3 pool, then record what the pool and the fixture root hold afterwards. */
function step3Teardown(options: Options): void {
  const script = [
    'set -eu',
    `export ${STEP3_OPENZFS}`,
    `zpool destroy -f ${STEP3_POOL} 2>/dev/null || true`,
    '{ echo "pools after the step 3 arm:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 3 arm:"',
    'zfs list -H -o name -r || true',
    `echo "pool images left:"`,
    `find ${STEP3_FIXTURE_ROOT} -name "pool.img" -print`,
    '} | tee /root/step3-teardown.log',
  ].join('\n');
  guest({ options, script, log: 'step3-teardown.log', timeout: RECORD_TIMEOUT_MS });
}

/** Record the step 3 arm's versions and pull its logs. */
function step3Record(options: Options): void {
  const versions = [
    'set -eu',
    `export ${STEP3_OPENZFS}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    'git --version',
    'echo "block cloning switch: $(cat /sys/module/zfs/parameters/zfs_bclone_enabled)"',
    'echo "apparmor_restrict_unprivileged_userns: $(cat /proc/sys/kernel/apparmor_restrict_unprivileged_userns)"',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/step3-versions.log',
  ].join('\n');
  guest({ options, script: versions, log: 'step3-versions.log', timeout: RECORD_TIMEOUT_MS });
  // Only the logs the guest wrote to files are pulled: the pool, suite and gate 7 steps already stream their output into
  //  this run's log directory, and the suite's own file holds the whole run rather than the tail the step prints.
  const share = [
    'set -eu',
    `test -d ${options.backend.pushedFolder}`,
    `for name in step3-suite step3-teardown step3-versions step3-wrapper-build; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend.pushedFolder}/; fi; done`,
  ].join('\n');
  guest({ options, script: share, log: 'step3-guest-share-logs.log', timeout: RECORD_TIMEOUT_MS });
  for (
    const name of [
      'step3-suite',
      'step3-teardown',
      'step3-versions',
      'step3-wrapper-build',
    ] as const
  ) {
    host({
      options,
      command: 'mvm',
      args: [...options.backend.mvmArgumentWords, 'pull', options.name, `${options.backend.pushedFolder}/${name}.log`, join(options.logDir, `${name}.log`)],
      log: `step3-host-pull-${name}.log`,
    });
  }
}

/**
 Run the whole step 3 arm in the prepared guest and always leave the pool and the fixture root destroyed,
 with the teardown evidence and the logs pulled out even when an arm failed.
 */
function step3(options: Options): void {
  let failure: unknown = null;
  try {
    step3Pool(options);
    step3Arms(options);
    step3GateSeven(options);
  } catch (thrown) {
    failure = thrown;
  }
  // The pool is the arm's own and is destroyed whatever happened, so a failed run leaves the guest as it found it; a
  //  failed teardown is reported beside the arm's failure rather than in place of it.
  try {
    step3Teardown(options);
  } catch (thrown) {
    console.error(`zfs step 3 arm: destroying the pool also failed: ${thrown}`);
  }
  try {
    step3Record(options);
  } catch (thrown) {
    console.error(`zfs step 3 arm: recording also failed: ${thrown}`);
  }
  if (failure !== null)
    throw failure;
}

//endregion The step 3 arm: the wrapper's ZFS clone controls

/** Destroy the guest and keep the list of what is left. */
function destroy(options: Options): void {
  // A name that reads as an option would make this ask `mvm destroy --all`, which deletes every machine mvm owns on
  // that backend, so the step refuses one before it starts anything (see `create-the-machine-step.ts`).
  refuseANameThatIsNoName({ name: options.name, });
  host({ options, command: 'mvm', args: [...options.backend.mvmArgumentWords, 'destroy', options.name], log: 'mvm-destroy.log' });
  host({ options, command: 'mvm', args: [...options.backend.mvmArgumentWords, 'list'], log: 'mvm-list-after-destroy.log' });
}

//endregion Steps

//region The step 4 arm: the descriptor attach against a real clone

/**
 The step 4 arm's fixture root:
 the pool, the checkout dataset and the two clones the attach arms mount.
 Separate from the step 2 and step 3 roots, so one arm never reads another's leftovers.
 */
const STEP4_FIXTURE_ROOT = '/home/zfs-step-4-attach-fixture';
/** The step 4 pool, a 1 GiB encrypted image like the measurements' fixture. */
const STEP4_POOL = 'zfsstep4';
/** The snapshot both clones are made from, taken while the checkout dataset holds only its mountpoint. */
const STEP4_CLONE_SNAPSHOT = `${STEP4_POOL}/checkout@attach-arm`;
/** The dataset an arm mounts at the slot its walk held. */
const STEP4_CLONE = `${STEP4_POOL}/clone-one`;
/** The dataset that stays mounted at another slot while item 2's refusals run. */
const STEP4_BESIDE_CLONE = `${STEP4_POOL}/clone-beside`;
/**
 Where the wrapper's packages are unpacked inside the guest.
 The paths keep their repository-relative place,
 because the packages depend on each other by `../../` paths.
 The step 3 arm keeps its own copy of this list,
 so either arm's tree can move without the other's.
 */
const STEP4_WRAPPER_ROOT = '/opt/zfs-step-4-repo';
/** The wrapper crate itself, below that root. */
const STEP4_WRAPPER_DIR = `${STEP4_WRAPPER_ROOT}/package/git-policy/cli`;
/** The wrapper crate's own packages and the ones its manifests name by path. */
const STEP4_WRAPPER_PACKAGES: readonly string[] = [
  'package/git-policy/cli',
  'package/catalog-specifier/core-rust',
  'package/dependent-version-bump-check/core-rust',
  'package/disposable-test-folders/core-rust',
  'package/fix-packages-after-copying-a-folder/core-rust',
  'package/forbidden-strings/cli',
  'package/forbidden-strings/core',
  'package/jsonc-edit/core-rust',
  'package/linter/monochromatic-lint',
  'package/parallel-work-within-a-budget/core-rust',
  'package/starting-and-watching-programs/core-rust',
  // Step 5's handler, which the wrapper crate names by path from this merge on.
  'package/zfs/request-to-openzfs-kernel-device',
];
/** The OpenZFS userspace's library and program paths, as shell assignments. */
const STEP4_OPENZFS = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=/root/.cargo/bin:${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;

/**
 The environment the attach arms read inside the guest.
 The fixture root is the `checkout` dataset's mountpoint, so every arm's checkout and slot stands on the pool the way
 the measurements' fixture did.
 The guest variable is what lets an arm mount at all: on any other machine each arm prints its `SKIP` line and returns,
 and the suite step refuses to count such a line as a pass.
 */
function step4Environment(options: Options): string {
  return `MONOCHROMATIC_ZFS_ATTACH_ARM_GUEST=${options.backend.hostnameOf(options.name)} ` +
    `MONOCHROMATIC_ZFS_ATTACH_ARM_ROOT=${STEP4_FIXTURE_ROOT}/checkout ` +
    `MONOCHROMATIC_ZFS_ATTACH_ARM_ACCOUNT=${ACCOUNT} ` +
    `MONOCHROMATIC_ZFS_ATTACH_ARM_CLONE=${STEP4_CLONE} ` +
    `MONOCHROMATIC_ZFS_ATTACH_ARM_CLONE_BESIDE=${STEP4_BESIDE_CLONE}`;
}

/**
 Make the step 4 pool:
 a 1 GiB encrypted image,
 the checkout dataset the arms' checkouts stand on,
 an empty snapshot of it,
 and two unmounted clones the arms mount at a slot.
 `acltype=posixacl` is set because the identities the arms record include the access and default ACLs,
 and a dataset that stores no POSIX ACL refuses the change the item 2 arm plants.
 The clones are legacy mountpoints, so ZFS never mounts them by itself, and no `canmount=off` is set, because that
 property is userspace's own refusal and would leave the kernel's mount the arms exercise untested.
 */
function step4Pool(options: Options): void {
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    `mkdir --parents ${STEP4_FIXTURE_ROOT}`,
    `chmod 0755 ${STEP4_FIXTURE_ROOT}`,
    `if zpool list -H -o name | grep --quiet "^${STEP4_POOL}$"; then zpool destroy -f ${STEP4_POOL}; fi`,
    `rm --recursive --force ${STEP4_FIXTURE_ROOT}/checkout`,
    `rm --force ${STEP4_FIXTURE_ROOT}/pool.img ${STEP4_FIXTURE_ROOT}/raw-key`,
    `truncate --size 1G ${STEP4_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP4_FIXTURE_ROOT}/raw-key`,
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP4_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 -O acltype=posixacl ${STEP4_POOL} ${STEP4_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=${STEP4_FIXTURE_ROOT}/checkout ${STEP4_POOL}/checkout`,
    `zfs snapshot ${STEP4_CLONE_SNAPSHOT}`,
    `zfs clone -o mountpoint=legacy ${STEP4_CLONE_SNAPSHOT} ${STEP4_CLONE}`,
    `zfs clone -o mountpoint=legacy ${STEP4_CLONE_SNAPSHOT} ${STEP4_BESIDE_CLONE}`,
    // The account makes its own checkout below the dataset's root, so the walk's device compare sees one file
    //  system, and root's store and lock stand outside it.
    `chown ${ACCOUNT}:${ACCOUNT} ${STEP4_FIXTURE_ROOT}/checkout`,
    `zfs list -o name,mountpoint,mounted,canmount -r ${STEP4_POOL}`,
  ].join('\n');
  guest({ options, script, log: 'step4-pool.log', timeout: RECORD_TIMEOUT_MS });
}

/**
 Push the wrapper's packages, build the crate's tests inside the guest, and run step 4's attach arms.
 One test thread: two arms mount a dataset, and the mount table is theirs to read while they run.
 */
function step4Arms(options: Options): void {
  const repository = join(import.meta.dirname, '../../../..');
  const tarball = join(options.logDir, 'step4-wrapper.tar.gz');
  host({
    options,
    command: 'tar',
    args: ['--create', '--gzip', '--file', tarball, '--exclude=target', '--exclude=node_modules', '--directory', repository, ...STEP4_WRAPPER_PACKAGES],
    log: 'step4-host-package.log',
  });
  host({
    options,
    command: 'mvm',
    args: [...options.backend.mvmArgumentWords, 'push', options.name, tarball, options.backend.pushDestinationOf('step4-wrapper.tar.gz')],
    log: 'step4-guest-push.log',
  });
  const build = [
    'set -eu',
    `if test -f ${options.backend.pushedFolder}/step4-wrapper.tar.gz; then cp ${options.backend.pushedFolder}/step4-wrapper.tar.gz /root/step4-wrapper.tar.gz; fi`,
    `mkdir --parents ${STEP4_WRAPPER_ROOT}`,
    `tar --extract --gzip --file /root/step4-wrapper.tar.gz --directory ${STEP4_WRAPPER_ROOT}`,
    `cd ${STEP4_WRAPPER_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    // Two compiling jobs: the guest has four cores, and a linking test binary of this crate needs more than a
    //  gigabyte, so an out-of-memory kill here would look like a compile failure.
    'cargo build --release --tests --locked --jobs 2 > /root/step4-wrapper-build.log 2>&1',
    'tail --lines=3 /root/step4-wrapper-build.log',
  ].join('\n');
  guest({ options, script: build, log: 'step4-wrapper-build.log', timeout: CRATE_BUILD_TIMEOUT_MS });

  // Every arm's name carries the same prefix, and a returning arm prints `SKIP` at column 0, so the absence check is
  //  an explicit `if`: POSIX `set -e` ignores a command whose status is inverted by `!`.
  const suite = [
    'set -eu',
    `cd ${STEP4_WRAPPER_DIR}`,
    'export HOME=/root',
    `export ${STEP4_OPENZFS}`,
    `export ${step4Environment(options)}`,
    'if cargo nextest run --release --test-threads 1 --no-fail-fast --status-level all --no-capture ' +
      '--run-ignored all --lib --filterset "test(attach_arm_)" ' +
      '> /root/step4-suite.log 2>&1; then status=0; else status=$?; fi',
    'tail --lines=60 /root/step4-suite.log',
    'test "$status" = 0',
    'if grep --quiet "^SKIP worktree_clone_mount::attach_arm_tests::" /root/step4-suite.log; then echo "an attach arm returned without running"; exit 1; fi',
    'grep --quiet "^MEASUREMENT attach-arm lands " /root/step4-suite.log',
    'grep --quiet "^MEASUREMENT attach-arm setuid " /root/step4-suite.log',
    'grep --quiet "^MEASUREMENT attach-arm refusals=" /root/step4-suite.log',
    'grep --quiet "^MEASUREMENT attach-arm rename-trial=third " /root/step4-suite.log',
    'grep --quiet "^MEASUREMENT attach-arm decoy " /root/step4-suite.log',
  ].join('\n');
  guest({ options, script: suite, log: 'step4-suite.log', timeout: SUITE_TIMEOUT_MS });
}

/** What step 4's pool and the mounts its arms made left behind, then the pool is destroyed. */
function step4Teardown(options: Options): void {
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    // An arm that was killed cannot have run its own guard, so every mount below the fixture root is taken down by
    //  path here; a mount the arms already took down is not there, and that is not a failure.
    `grep --fixed-strings " ${STEP4_FIXTURE_ROOT}/" /proc/self/mountinfo | cut --delimiter=' ' --fields=5 | sed 's/\\\\040/ /g' | while read -r mount_point; do umount "$mount_point" 2>/dev/null || true; done`,
    `zpool destroy -f ${STEP4_POOL} 2>/dev/null || true`,
    `rm --recursive --force ${STEP4_FIXTURE_ROOT}`,
    '{ echo "pools after the step 4 arms:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 4 arms:"',
    'zfs list -H -o name -r || true',
    'echo "mounts left below the step 4 fixture root:"',
    `grep --fixed-strings " ${STEP4_FIXTURE_ROOT}/" /proc/self/mountinfo || true`,
    '} | tee /root/step4-teardown.log',
  ].join('\n');
  guest({ options, script, log: 'step4-teardown.log', timeout: RECORD_TIMEOUT_MS });
}

/** Record the step 4 arm's versions and pull its logs. */
function step4Record(options: Options): void {
  const versions = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    'git --version',
    'mount --version | head --lines=1',
    'setfacl --version',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/step4-versions.log',
  ].join('\n');
  guest({ options, script: versions, log: 'step4-versions.log', timeout: RECORD_TIMEOUT_MS });
  const share = [
    'set -eu',
    `test -d ${options.backend.pushedFolder}`,
    `for name in step4-suite step4-teardown step4-versions step4-wrapper-build; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend.pushedFolder}/; fi; done`,
  ].join('\n');
  guest({ options, script: share, log: 'step4-guest-share-logs.log', timeout: RECORD_TIMEOUT_MS });
  for (
    const name of [
      'step4-suite',
      'step4-teardown',
      'step4-versions',
      'step4-wrapper-build',
    ] as const
  ) {
    host({
      options,
      command: 'mvm',
      args: [...options.backend.mvmArgumentWords, 'pull', options.name, `${options.backend.pushedFolder}/${name}.log`, join(options.logDir, `${name}.log`)],
      log: `step4-host-pull-${name}.log`,
    });
  }
}

/**
 Run the whole step 4 arm in the prepared guest and always leave the pool and the fixture root destroyed,
 with the teardown evidence and the logs pulled out even when an arm failed.
 */
function step4(options: Options): void {
  let failure: unknown = null;
  try {
    step4Pool(options);
    step4Arms(options);
  } catch (thrown) {
    failure = thrown;
  }
  // The pool is the arm's own and is destroyed whatever happened, so a failed run leaves the guest as it found it; a
  //  failed teardown is reported beside the arm's failure rather than in place of it.
  try {
    step4Teardown(options);
  } catch (thrown) {
    console.error(`zfs step 4 arm: destroying the pool also failed: ${thrown}`);
  }
  try {
    step4Record(options);
  } catch (thrown) {
    console.error(`zfs step 4 arm: recording also failed: ${thrown}`);
  }
  if (failure !== null)
    throw failure;
}

//endregion The step 4 arm: the descriptor attach against a real clone

//region The step 6 gate arms: the layout comparison against the guest's module

/** The one live gate test the arms drive. */
const GATE_ARM_FILTER = 'compatibility_check::live_gate_tests';

/**
 Run one gate arm against the guest's loaded module and fail when it skips or prints no measurement.
 The arm names its expectation in `MONOCHROMATIC_ZFS_FIXTURE_GATE_EXPECT`; a run that never reached it is
 a failure, not a green suite.
 */
function gateArm(options: Options, expectation: string, label: string): void {
  const script = [
    'set -eu',
    `cd ${CRATE_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    `export MONOCHROMATIC_ZFS_FIXTURE_GUEST=${options.backend.hostnameOf(options.name)}`,
    `export MONOCHROMATIC_ZFS_FIXTURE_GATE_EXPECT=${expectation}`,
    `if cargo test --release --locked --lib ${GATE_ARM_FILTER} -- --ignored --nocapture > /root/${label}.log 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=20 /root/${label}.log`,
    'test "$status" = 0',
    `if grep --quiet '^SKIP gate_arm' /root/${label}.log; then echo 'the gate arm returned without running'; exit 1; fi`,
    `grep --quiet '^MEASUREMENT gate ' /root/${label}.log`,
  ].join('\n');
  guest({ options, script, log: `${label}.log`, timeout: SUITE_TIMEOUT_MS });
}

/**
 Run one gate arm that must refuse, so the arms are proved able to fail.
 The exit status must be non-zero, the measurement must name the field the arm expected, and the
 log must carry the arm's own panic naming the module that passed where it should have refused:
 a grep for the field alone is satisfied by the measurement line itself, so an arm that failed for
 another reason would pass it.
 */
function gateRed(options: Options, expectation: string, label: string, field: string): void {
  const script = [
    'set -eu',
    `cd ${CRATE_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    `export MONOCHROMATIC_ZFS_FIXTURE_GUEST=${options.backend.hostnameOf(options.name)}`,
    `export MONOCHROMATIC_ZFS_FIXTURE_GATE_EXPECT=${expectation}`,
    `if cargo test --release --locked --lib ${GATE_ARM_FILTER} -- --ignored --nocapture > /root/${label}.log 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=20 /root/${label}.log`,
    'test "$status" != 0',
    `grep --quiet '^MEASUREMENT gate ' /root/${label}.log`,
    `grep --quiet 'a module without ${field} passed the gate' /root/${label}.log`,
  ].join('\n');
  guest({ options, script, log: `${label}.log`, timeout: SUITE_TIMEOUT_MS });
}

/** Reboot the guest and wait until it answers again. */
function rebootGuest(options: Options, log = 'gate-reboot.log'): void {
  const command =
    `test "$(hostname)" = ${options.backend.hostnameOf(options.name)} && ${rootPrefixOf(options)}(systemctl reboot || true)`;
  const started = spawnSync('mvm', [...options.backend.mvmArgumentWords, 'exec', options.name, '--', command], {
    encoding: 'utf8',
    timeout: HOST_COMMAND_TIMEOUT_MS,
  });
  writeFileSync(join(options.logDir, log), `${started.stdout}${started.stderr}`, { mode: 0o600 });
  const deadline: number = Date.now() + 300_000;
  for (;;) {
    const probe = spawnSync(
      'mvm',
      [...options.backend.mvmArgumentWords, 'exec', options.name, '--', `test "$(hostname)" = ${options.backend.hostnameOf(options.name)} && hostname`],
      { encoding: 'utf8', timeout: 60_000 },
    );
    if (probe.status === 0)
      return;
    if (Date.now() > deadline)
      throw new Error(`guest '${options.name}' did not answer within 300 s of its reboot`);
    spawnSync('sleep', ['10'], { timeout: 30_000 });
  }
}

/**
 Patch the built module's release text from `2.4.4-1` to `2.4.4-2` and reload it.
 The layout and every request number stay the approved module's by construction, so this arm shows only
 that no step reads the release string; it is not a second release.
 */
function gateVersionArm(options: Options): void {
  const script = [
    'set -eu',
    'kernel="$(uname --kernel-release)"',
    'module="/lib/modules/$kernel/extra/zfs.ko"',
    'cp --archive "$module" /root/zfs.ko.approved',
    'python3 - "$module" <<\'PY\'',
    'import sys',
    'from pathlib import Path',
    'path = Path(sys.argv[1])',
    'data = path.read_bytes()',
    'old = b"2.4.4-1\\x00"',
    'if data.count(old) != 1:',
    '    raise SystemExit("the release text is not exactly once in the module")',
    'path.write_bytes(data.replace(old, b"2.4.4-2\\x00"))',
    'PY',
    'systemctl stop zfs-zed.service zfs-mount.service zfs-load-module.service 2>/dev/null || true',
    `export LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib`,
    `export PATH=${OPENZFS_PATH}`,
    // The run step leaves the delegated account's pool in place for its suite, and a loaded pool holds the module.
    'for pool in $(zpool list -H -o name 2>/dev/null); do zpool destroy -f "$pool"; done',
    ...loadTheBuiltModuleStep({ label: 'gate version arm', }),
    'test "$(cat /sys/module/zfs/version)" = 2.4.4-2',
  ].join('\n');
  guest({ options, script, log: 'gate-version-patch.log', timeout: SUITE_TIMEOUT_MS });
  gateArm(options, 'compatible', 'gate-version-arm');
}

/**
 Swap `zi_iotype` and `zi_duration`, the two same-size members of `zinject_record`, rebuild the module,
 reboot, reload it, and expect the member refusal that names both offsets.
 The swap moves no total size and no other offset, which is the design's owed item 16.
 */
function gateChangeArm(options: Options): void {
  gateRed(options, 'member:dds_flags', 'gate-red-approved-layout', 'dds_flags');
  const patch = [
    'set -eu',
    `cd ${OPENZFS_SOURCE}`,
    'cp --archive include/sys/zfs_ioctl.h /root/zfs_ioctl.h.approved',
    "python3 - <<'PY'",
    'import re',
    'from pathlib import Path',
    'path = Path("include/sys/zfs_ioctl.h")',
    'text = path.read_text()',
    'pattern = re.compile(r"(?P<a>[ \\t]*uint32_t[ \\t]+zi_iotype;[^\\n]*\\n)(?P<b>[ \\t]*int32_t[ \\t]+zi_duration;[^\\n]*\\n)")',
    'match = pattern.search(text)',
    'if match is None:',
    '    raise SystemExit("zi_iotype and zi_duration are not adjacent as expected")',
    'path.write_text(text[:match.start()] + match.group("b") + match.group("a") + text[match.end():])',
    'PY',
    'make --jobs=4 -C module > /root/zfs-module-swapped.log 2>&1',
    'make --jobs=4 -C module install >> /root/zfs-module-swapped.log 2>&1',
    'depmod --all',
  ].join('\n');
  guest({ options, script: patch, log: 'gate-change-patch.log', timeout: PREPARE_BUILD_TIMEOUT_MS });
  rebootGuest(options);
  const load = [
    'set -eu',
    ...loadTheBuiltModuleStep({ label: 'gate change arm', }),
    'test -f /sys/kernel/btf/zfs',
    'cat /sys/module/zfs/version',
  ].join('\n');
  guest({ options, script: load, log: 'gate-change-load.log', timeout: RECORD_TIMEOUT_MS });
  gateArm(options, 'member:zi_iotype', 'gate-change-arm');
}

//endregion The step 6 gate arms: the layout comparison against the guest's module

//region Entry point

/**
 Run a whole suite on a guest this invocation created.

 Creation owns recovery from a failed request. A refused name can belong to another run.
 Start the cleanup scope only after creation has returned.

 @param checked - requested suite, guest name and retention settings

 @throws Error for the first failing operation, including a failed deletion after a successful suite
 */
function runThenDestroy(checked: Options): void {
  create(checked);
  /**
   The wrapper arm pulls its own logs. Only the binding suites need the separate recording step.
   */
  const wrapper = checked.step === 'arm';
  try {
    prepare(checked);
    if (wrapper)
      step3(checked);
    else {
      run(checked);
      record(checked);
    }
  }
  catch (error) {
    if (!wrapper) {
      try {
        record(checked);
      }
      catch (recordFailure) {
        console.error(`zfs step 2 fixture: recording '${checked.name}' also failed: ${String(recordFailure,)}`,);
      }
    }
    try {
      releaseAfterRun(checked);
    }
    catch (destruction) {
      console.error(`zfs fixture: destroying '${checked.name}' also failed: ${String(destruction,)}`,);
    }
    throw error;
  }
  releaseAfterRun(checked);
}

/**
 Release the guest after the suite, unless this run explicitly asked to keep it.

 @param checked - guest this run created and its retention setting

 @throws Error when deleting the guest fails
 */
function releaseAfterRun(checked: Options): void {
  if (checked.keepGuest)
    console.log(`zfs fixture: --keep-guest kept '${checked.name}' to inspect and destroy`,);
  else
    destroy(checked);
}

/**
 The step 10 arm's fixture root, above the checkout dataset's mountpoint.
 */
const STEP10_FIXTURE_ROOT = addPool.root;
/** The step 10 pool, a 1 GiB image with the design's two sibling datasets. */
const STEP10_POOL = addPool.pool;
/** The dataset the add route needs at the checkout's path. */
const STEP10_CHECKOUT = `${STEP10_POOL}/ROOT/home/monochromatic-git-checkout`;
/** The sibling container the route makes its clones in. */
const STEP10_CONTAINER = `${STEP10_POOL}/ROOT/home/monochromatic-git-worktree-clone-datasets`;
/** The checkout's path, which the design's leaf name gives the dataset. */
const STEP10_CHECKOUT_PATH = `${STEP10_FIXTURE_ROOT}/monochromatic-git-checkout`;
/** Where the wrapper's packages are unpacked inside the guest. */
const STEP10_WRAPPER_ROOT = '/opt/zfs-step-10-repo';
/** The wrapper crate itself, below that root. */
const STEP10_WRAPPER_DIR = `${STEP10_WRAPPER_ROOT}/package/git-policy/cli`;
/** The OpenZFS userspace's library and program paths, as shell assignments, with the guest's own Rust tools. */
const STEP10_OPENZFS = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=/root/.cargo/bin:${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/**
 The OpenZFS userspace's library and program paths for a prebuilt run, with no compiler or cargo directory on PATH.
 */
const STEP10_OPENZFS_PREBUILT = `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PREFIX}/sbin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/**
 The wrapper crate's folder relative to the repository root, whose add tests `zfs-add-build` archives.
 */
const ADD_TESTS_CRATE_FOLDER = 'package/git-policy/cli';

/**
 The OpenZFS userspace environment one add step uses: the prebuilt route keeps the guest's compiler path off PATH.

 @param options - guest and the optional prebuilt build folder

 @returns the shell assignment prefix for the OpenZFS programs
 */
function step10OpenZfsOf(options: Options,): string {
  return (options.addTestsBuildDir === undefined) ? STEP10_OPENZFS : STEP10_OPENZFS_PREBUILT;
}

/**
 Where the add arms enter, which environment they read, and which nextest command runs them.
 */
type Step10TestRun = {
  readonly directory: string;
  readonly environment: string;
  readonly runner: string;
};

/**
 The directory, environment and nextest command one add arm runs with: the prebuilt archive when the run named a build,
 and the older in-guest build otherwise.

 @param options - guest, backend and the optional prebuilt build folder

 @returns the shell words the arm steps share
 */
function step10TestRunOf(options: Options,): Step10TestRun {
  if (options.addTestsBuildDir !== undefined) {
    return {
      directory: `${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`,
      environment: STEP10_OPENZFS_PREBUILT,
      runner: zfsAddTestsNextestRunCommand(),
    };
  }
  return {
    directory: STEP10_WRAPPER_DIR,
    environment: STEP10_OPENZFS,
    runner: addNextest,
  };
}

/**
 Build the wrapper and its add test program once outside the guest, in an Ubuntu 24.04 container, and write the
 nextest archive, the nextest runner and the remapped workspace files into `--add-tests-build-dir`.

 @param options - host, container image and build folder chosen by the driver

 @throws Error when no build folder was named, no host toolchain or nextest was found, or the container wrote no archive
 */
function buildZfsAddTestsOutsideTheGuest(options: Options,): void {
  if (options.addTestsBuildDir === undefined)
    throw new Error(`step 'zfs-add-build' needs --add-tests-build-dir <directory> to write the wrapper and its add tests into`);
  /**
   The host folder the archive, nextest runner and remapped workspace files are written into.
   */
  const buildDirectory = options.addTestsBuildDir;
  /**
   The repository root mounted read-only into the container at `/source`.
   */
  const repositoryRoot = resolve(options.wrapperCrate,);
  /**
   The wrapper crate folder the container builds in.
   */
  const crateDirectory = join(
    repositoryRoot,
    ADD_TESTS_CRATE_FOLDER,
  );
  /**
   The workspace remap folder nextest reads its manifest and config from on the guest.
   */
  const workspaceDirectory = join(
    buildDirectory,
    ZFS_ADD_TESTS_WORKSPACE_NAME,
  );
  mkdirSync(
    join(
      workspaceDirectory,
      '.config',
    ),
    { recursive: true, },
  );
  copyFileSync(
    cargoNextestOnPath(process.env.PATH,),
    join(
      buildDirectory,
      ZFS_ADD_TESTS_NEXTEST_NAME,
    ),
  );
  chmodSync(
    join(
      buildDirectory,
      ZFS_ADD_TESTS_NEXTEST_NAME,
    ),
    0o755,
  );
  copyFileSync(
    join(
      crateDirectory,
      'Cargo.toml',
    ),
    join(
      workspaceDirectory,
      'Cargo.toml',
    ),
  );
  copyFileSync(
    join(
      crateDirectory,
      '.config',
      'nextest.toml',
    ),
    join(
      workspaceDirectory,
      '.config',
      'nextest.toml',
    ),
  );
  /**
   The host Rust toolchain mounted into the container, so the build compiles with this machine's compiler.
   */
  const rustSysroot = hostCapture({
    options,
    command: 'rustc',
    args: ['--print', 'sysroot',],
    log: 'zfs-add-build-sysroot.log',
    timeoutMs: RECORD_TIMEOUT_MS,
  },)
    .trim();
  if (rustSysroot.length === 0)
    throw new Error('rustc --print sysroot answered no toolchain path, so the add tests cannot be built in a container');
  host({
    options,
    command: 'podman',
    // The container's memory, CPU, process and disk-weight limits are in the argument list the sibling fixture builds.
    args: zfsAddTestsBuildContainerArguments({
      buildDirectory,
      repositoryRoot,
      rustSysroot,
    },),
    log: 'zfs-add-build.log',
    timeoutMs: ZFS_ADD_TESTS_BUILD_TIMEOUT_MS,
  },);
  requireCompleteZfsAddTestsBuild(buildDirectory,);
  console.log(`zfs add tests: built the wrapper and its native_binary test program in ${ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE} into ${buildDirectory}`,);
}

/**
 Push the prebuilt add tests build into this guest unless it already holds this exact archive, verify its digest there
 and leave it under `/opt/zfs-add-tests-build` for every arm step that follows.

 @param options - guest, backend and the prebuilt build folder

 @param logPrefix - the prefix of the three install logs this step writes

 @throws Error when the build folder is incomplete or the guest install fails
 */
function installZfsAddTestsBuild(options: Options, logPrefix: string = 'step10',): void {
  /**
   The host build folder named on the command line.
   */
  const buildDirectory = options.addTestsBuildDir;
  if (buildDirectory === undefined)
    throw new Error('the add tests install needs --add-tests-build-dir <directory>');
  requireCompleteZfsAddTestsBuild(buildDirectory,);
  /**
   This archive's digest, which the guest marker must match before a push is skipped.
   */
  const digest = sha256OfFile(join(
    buildDirectory,
    ZFS_ADD_TESTS_ARCHIVE_NAME,
  ),);
  /**
   What the guest already holds: the digest marker or nothing.
   */
  const installed = guestCapture({
    options,
    script: zfsAddTestsGuestInstalledDigestScript(),
    log: `${logPrefix}-add-tests-check.log`,
    timeout: RECORD_TIMEOUT_MS,
  },)
    .trim();
  if (installed === digest)
    return;
  for (const file of zfsAddTestsBuildFiles({ buildDirectory, },)) {
    host({
      options,
      command: 'mvm',
      args: [...options.backend.mvmArgumentWords, 'push', options.name, file.localPath, options.backend.pushDestinationOf(file.sharedName),],
      log: `${logPrefix}-add-tests-push-${file.sharedName.replaceAll('.', '-')}.log`,
      timeoutMs: ZFS_ADD_TESTS_PUSH_TIMEOUT_MS,
    },);
  }
  guest({
    options,
    script: zfsAddTestsGuestInstallLines({
      pushedFolder: options.backend.pushedFolder,
      digest,
    },)
      .join('\n',),
    log: `${logPrefix}-add-tests-install.log`,
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/** The environment the add arms read inside the guest. */
function step10Environment(options: Options): string {
  return `CLI_GIT_ZFS_ADD_GUEST=${options.backend.hostnameOf(options.name)} ` +
    `CLI_GIT_ZFS_ADD_ROOT=${STEP10_CHECKOUT_PATH} ` +
    `CLI_GIT_ZFS_ADD_POOL=${STEP10_POOL} ` +
    `CLI_GIT_ZFS_ADD_SBIN=${OPENZFS_PREFIX}/sbin`;
}

/**
 The variable naming which half of a split arm a run is.
 T27 (the record read after a reboot and after an export and import) and T28 (a flushed write read back after the guest
 loses power) each span the reboot or the cut, so each is two halves in two driver steps with the cut between them.
 */
const STEP10_PHASE_VARIABLE = 'CLI_GIT_ZFS_ADD_PHASE';
/** The half that writes the record the next half reads. */
const STEP10_BEFORE = 'before';
/** The half that reads that record back on the other side of the boot or the cut. */
const STEP10_AFTER = 'after';
/** T27's test name, which its three runs (before, after, and the red control) each run alone. */
const STEP10_BOOT_TEST = 'the_boot_arm_reads_a_record_written_before_the_guest_rebooted';
/** T28's test name, which its two runs each run alone. */
const STEP10_POWER_TEST = 'a_flushed_write_is_read_back_after_the_guest_loses_power';
/** The log-only draft power arm's test name. */
const STEP10_LOG_DRAFT_TEST = 'a_flushed_draft_in_an_unmounted_clone_survives_the_power_cut';
/** The slot the red control replaces the folder of, whose record was written before the reboot. */
const STEP10_BOOT_PLANT_SLOT = 'boot-plant';
/** The folder the split arms keep their evidence in: the guest's own root disk, which a reboot and a cut both keep. */
const STEP10_KEPT = '/root/zfs-add-kept';
/** The variable that makes T28's before half cut the guest's power the instant its own work is done. */
const STEP10_CUT_VARIABLE = 'CLI_GIT_ZFS_ADD_CUT_POWER';
/** The plant's own words, which the red run must carry, so a run that failed for another reason never passes it. */
const STEP10_PLANT_REFUSAL = 'no longer names the slot folder';

/**
 Make the step 10 pool and the design's layout:
 a 1 GiB encrypted image,
 the checkout dataset whose leaf name the route reads,
 and its sibling container, kept unmounted with a legacy mountpoint.
 The checkout's mount is made shared, as the real setup's propagation step leaves it,
 so a mount below it reaches the other mount namespaces and an unmount at the slot reaches
 their copies; the arm mounts the clone below it.
 */
function step10Pool(options: Options): void {
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    ...removeGuestPool(addPool,),
    ...worktreeAddModuleStep(options,),
    `mkdir --parents ${STEP10_FIXTURE_ROOT}`,
    `chmod 0755 ${STEP10_FIXTURE_ROOT}`,
    `truncate --size 1G ${STEP10_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP10_FIXTURE_ROOT}/raw-key`,
    // The fixture's own two files are flushed: T28's cut loses what a file left unflushed, and the pool's key and image
    // must outlive the cut for the arm to be about the record rather than about the fixture.
    `sync ${STEP10_FIXTURE_ROOT}/pool.img ${STEP10_FIXTURE_ROOT}/raw-key`,
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP10_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 ${STEP10_POOL} ${STEP10_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=none ${STEP10_POOL}/ROOT`,
    `zfs create -o mountpoint=none ${STEP10_POOL}/ROOT/home`,
    `zfs create -o mountpoint=${STEP10_CHECKOUT_PATH} ${STEP10_CHECKOUT}`,
    // The container carries the design's four properties: the add's preflight refuses one whose
    // `setuid` or `devices` is on, and the kernel's reply leaves a property at its default out
    // entirely, so a container that never sets them reads as a refusal rather than as the design's
    // (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`).
    `zfs create -o mountpoint=legacy -o canmount=off -o setuid=off -o devices=off ${STEP10_CONTAINER}`,
    // The design's scoped delegation, granted to the account the arms run as.
    // The route's preflight refuses an add whose delegation is not this shape, so
    // the fixture that never granted it could not reach a single one of its steps:
    // the arms met the companion first and this read second.
    `zfs allow -l -u 0 snapshot ${STEP10_CHECKOUT}`,
    `zfs allow -d -u 0 clone ${STEP10_CHECKOUT}`,
    `zfs allow -d -u 0 mount ${STEP10_CHECKOUT}`,
    `zfs allow -d -u 0 destroy ${STEP10_CHECKOUT}`,
    `zfs allow -l -u 0 create ${STEP10_CONTAINER}`,
    `zfs allow -l -u 0 mount ${STEP10_CONTAINER}`,
    `zfs allow -d -u 0 mount ${STEP10_CONTAINER}`,
    `zfs allow -d -u 0 userprop ${STEP10_CONTAINER}`,
    `zfs allow -d -u 0 destroy ${STEP10_CONTAINER}`,
    `mount --make-shared ${STEP10_CHECKOUT_PATH}`,
    // The handler's readiness report the route's preflight requires, as the
    // boot unit would publish it; the test itself rewrites it with this boot's
    // identifier and time once it runs, and this line only makes the directory.
    `mkdir --parents /run/git-worktree-clone-mount-readiness`,
    'zfs list -o name,mountpoint,mounted,canmount -r ' + STEP10_POOL,
  ].join('\n');
  guest({ options, script, log: 'step10-pool.log', timeout: RECORD_TIMEOUT_MS });
}

/**
 Run a group of adds on the guest's encrypted fixture.

 @param options - guest and log directory chosen by the driver

 @param role - whether to hand ownership to the delegated account
 */
function runAddTests({
  options,
  role,
}: {
  readonly options: Options;
  readonly role: 'checkout' | 'account';
},): void {
  /**
   Only these steps share the prepared checkout and its mounts.
   */
  /**
   Where this run's add tests enter, which environment they read and which runner starts them.
   */
  const run = step10TestRunOf(options,);
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    'export HOME=/root',
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    ...addTestSteps(role, run.runner,),
  ].join('\n',);
  guest({
    options,
    script,
    log: role === 'account' ? 'step10-account.log' : 'step10-suite.log',
    timeout: SUITE_TIMEOUT_MS,
  },);
}

/**
 Build the wrapper and run the tests that keep the checkout in root's hands.

 @param options - guest and logs shared by build and run

 @throws Error when the build or suite cannot finish
 */
function step10Arms(options: Options): void {
  if (options.addTestsBuildDir !== undefined)
    installZfsAddTestsBuild(options,);
  guest({
    options,
    script: worktreeAddModuleStep(options,).join('\n',),
    log: 'step10-module.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
  if (options.addTestsBuildDir === undefined) {
    host(wrapperTestsBuild({
      chosen: options,
      suite: 'add',
    },),);
  }
  runAddTests({
    options,
    role: 'checkout',
  },);
}

/**
 Run the delegated add separately because this test changes checkout ownership.

 @param options - guest with the wrapper build and prepared fixture
 */
function step10Account(options: Options): void {
  if (options.addTestsBuildDir !== undefined)
    installZfsAddTestsBuild(options,);
  runAddTests({
    options,
    role: 'account',
  },);
}

/**
 Run one half of a split arm in the guest the arms step built the wrapper in:
 one test by name, the half in its environment, and the arm's own measurement lines required in the log.
 Why one test by name: the other half of the same arm runs on the other side of a reboot or a cut, so the suite's
 single invocation cannot hold either arm.
 */
function step10SplitArm(options: Options, phase: string, test: string, log: string): void {
  if (options.addTestsBuildDir !== undefined)
    installZfsAddTestsBuild(options,);
  /**
   Where this arm enters, which environment it reads and which runner starts its one test.
   */
  const run = step10TestRunOf(options,);
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    `export ${STEP10_PHASE_VARIABLE}=${phase}`,
    // The end of the log is shown for a failing half too; `set -e` alone would end the script before it.
    `${run.runner} --filterset "test(zfs_add_guest::${test})" > /root/${log}.log 2>&1 || { status=$?; tail --lines=60 /root/${log}.log; exit "$status"; }`,
    `tail --lines=40 /root/${log}.log`,
    `grep --quiet "^test zfs_add_guest::${test}" /root/${log}.log`,
    `grep --quiet "^MEASUREMENT " /root/${log}.log`,
  ].join('\n');
  guest({ options, script, log: `${log}.log`, timeout: SUITE_TIMEOUT_MS });
}

/**
 Run one half of a split arm that must refuse:
 the exit status must be non-zero and the log must carry the arm's own words for what it compared,
 because a run that failed for another reason would otherwise pass this control.
 */
function step10SplitArmRed(options: Options, test: string, log: string, refusal: string): void {
  if (options.addTestsBuildDir !== undefined)
    installZfsAddTestsBuild(options,);
  /**
   Where this refusing arm enters, which environment it reads and which runner starts its one test.
   */
  const run = step10TestRunOf(options,);
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    `export ${STEP10_PHASE_VARIABLE}=${STEP10_AFTER}`,
    `export CLI_GIT_ZFS_ADD_PLANT=1`,
    `if ${run.runner} --filterset "test(zfs_add_guest::${test})" > /root/${log}.log 2>&1; then status=0; else status=$?; fi`,
    `tail --lines=40 /root/${log}.log`,
    'test "$status" != 0',
    `grep --quiet ${shellQuote(refusal)} /root/${log}.log`,
  ].join('\n');
  guest({ options, script, log: `${log}.log`, timeout: SUITE_TIMEOUT_MS });
}

/**
 T27's first half:
 two whole adds whose record identities are checked against the live folder and dataset,
 and the records kept on the guest's own disk.
 */
function step10BootBefore(options: Options): void {
  step10SplitArm(options, STEP10_BEFORE, STEP10_BOOT_TEST, 'step10-boot-before');
}

/** The orderly reboot between T27's halves, which leaves the pool unimported and the guest's page cache empty. */
function step10BootReboot(options: Options): void {
  rebootGuest(options, 'step10-reboot.log');
}

/**
 T27's red control:
 the slot's folder is replaced with an empty one of the same name,
 so the record's `slotIdentity=` names an object that no longer exists at that path,
 and the next half must refuse naming both identities.
 The replacement is a move and a make in the checkout dataset, so the new folder answers another inode and another birth
 time while the record still holds the old one.
 */
function step10BootPlant(options: Options): void {
  const slot = `${STEP10_CHECKOUT_PATH}/.claude/worktrees/${STEP10_BOOT_PLANT_SLOT}`;
  const moved = `${slot}-planted-away`;
  const script = [
    'set -eu',
    // The reboot ended every mount, so the folder below the slot answers; it still holds the pointer file Git wrote
    // there, which the record names in `pointer=`, and the replacement is a fresh empty folder that answers another
    // inode and another birth time.
    `mv ${slot} ${moved}`,
    `mkdir --mode=0755 ${slot}`,
    `test -d ${slot}`,
    `test ! -e ${slot}/.git`,
  ].join('\n');
  guest({ options, script, log: 'step10-boot-plant.log', timeout: RECORD_TIMEOUT_MS });
  step10SplitArmRed(options, STEP10_BOOT_TEST, 'step10-boot-plant-red', STEP10_PLANT_REFUSAL);
}

/** T27's second half: the record read after the reboot, then after an export and import of its dataset. */
function step10BootAfter(options: Options): void {
  step10SplitArm(options, STEP10_AFTER, STEP10_BOOT_TEST, 'step10-boot-after');
}

/**
 Run one guest script whose guest is expected to stop answering before the script ends, keeping its output in its own
 log.
 Why not `guest` above: that one throws on a status, and a command whose guest reboots under it fails on the transport
 rather than on anything the guest said, so the step that cuts power reads the log itself, and the arm itself checks the
 boot identifier changed.
 */
function guestThroughTheCut({ options, script, log, timeout }: GuestScript): void {
  const output = openSync(join(options.logDir, log), 'w', 0o600);
  const command = guestCommandOf({ options, script, timeout, });
  try {
    spawnSync('mvm', [...options.backend.mvmArgumentWords, 'exec', options.name, '--', command], { stdio: ['ignore', output, output], timeout, });
  } finally {
    closeSync(output);
  }
}

/** Wait, bounded, until the guest answers again after its power cut and keep the probe's answer in its own log. */
function step10WaitForTheGuest(options: Options, log: string): void {
  const deadline: number = Date.now() + 180_000;
  for (;;) {
    const probe = spawnSync(
      'mvm',
      [...options.backend.mvmArgumentWords, 'exec', options.name, '--', `test "$(hostname)" = ${options.backend.hostnameOf(options.name)} && cat /proc/sys/kernel/random/boot_id`],
      { encoding: 'utf8', timeout: 60_000, },
    );
    writeFileSync(join(options.logDir, log), `probe status ${probe.status} boot-id ${probe.stdout.trim()}\n${probe.stderr}`, { mode: 0o600, });
    if (probe.status === 0 && probe.stdout.trim().length > 0)
      return;
    if (Date.now() > deadline)
      throw new Error(`guest '${options.name}' did not answer within 180 s of its power cut; see ${log}`);
    spawnSync('sleep', ['10'], { timeout: 30_000, });
  }
}

/**
 T28's first half: one whole add, whose record is the last write the route flushed, and then the guest's own power cut
 with no orderly shutdown behind it.

 Why the cut is the arm's own act: a command that cut the power after this run ended would wait for a round trip, and a
 ZFS transaction group commits within seconds of its first change (F12), so the cut must land the instant the work is
 done. The before half writes `b` to `/proc/sysrq-trigger` for that reason, and this step judges the log rather than an
 exit status the reboot destroyed.
 */
function step10PowerBefore(options: Options): void {
  if (options.addTestsBuildDir !== undefined)
    installZfsAddTestsBuild(options,);
  const log = 'step10-power-before.log';
  const kept = `${STEP10_KEPT}/power.binding`;
  const bootOfTheCut = `${STEP10_KEPT}/power.boot-id`;
  // The two copies this half leaves are what proves it reached the cut, so any earlier pair is removed first.
  guest({
    options,
    script: `set -eu\nrm --force ${kept} ${bootOfTheCut}`,
    log: 'step10-power-cleared.log',
    timeout: RECORD_TIMEOUT_MS,
  });
  /**
   Where this half enters, which environment it reads and which runner starts its one test.
   */
  const run = step10TestRunOf(options,);
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    `export ${STEP10_PHASE_VARIABLE}=${STEP10_BEFORE}`,
    `export ${STEP10_CUT_VARIABLE}=1`,
    // The guest reboots under this command, so nothing after it runs and its own output is not judged here: what the
    // half kept on the guest's root disk is judged instead.
    `${run.runner} --filterset "test(zfs_add_guest::${STEP10_POWER_TEST})" || true`,
  ].join('\n');
  guestThroughTheCut({ options, script, log, timeout: SUITE_TIMEOUT_MS });
  step10WaitForTheGuest(options, 'step10-power-wait.log');
  const judged = [
    'set -eu',
    // The record was kept, and the guest that answers now is another boot than the one that kept it: both are what the
    // arm's own cut leaves, and either missing means this step proved nothing.
    `test -s ${kept}`,
    `test "$(cat ${bootOfTheCut})" != "$(cat /proc/sys/kernel/random/boot_id)"`,
    `echo "power cut: kept ${kept} under boot $(cat ${bootOfTheCut}), answering under $(cat /proc/sys/kernel/random/boot_id)"`,
  ].join('\n');
  guest({ options, script: judged, log: 'step10-power-cut.log', timeout: RECORD_TIMEOUT_MS });
}

/** T28's second half: the record the route flushed read back after the guest lost power. */
function step10PowerAfter(options: Options): void {
  step10SplitArm(options, STEP10_AFTER, STEP10_POWER_TEST, 'step10-power-after');
}

/** The log-only draft arm's first half: a flushed draft in an interrupted clone, then the power cut. */
function step10LogDraftBefore(options: Options): void {
  if (options.addTestsBuildDir !== undefined)
    installZfsAddTestsBuild(options,);
  const log = 'step10-log-draft-before.log';
  const kept = `${STEP10_KEPT}/log-draft.bytes`;
  const bootOfTheCut = `${STEP10_KEPT}/log-draft.boot-id`;
  guest({
    options,
    script: `set -eu\nrm --force ${kept} ${bootOfTheCut}`,
    log: 'step10-log-draft-cleared.log',
    timeout: RECORD_TIMEOUT_MS,
  });
  /**
   Where this half enters, which environment it reads and which runner starts its one test.
   */
  const run = step10TestRunOf(options,);
  const script = [
    'set -eu',
    `cd ${run.directory}`,
    `export ${run.environment}`,
    `export ${step10Environment(options)}`,
    `export ${STEP10_PHASE_VARIABLE}=${STEP10_BEFORE}`,
    `export ${STEP10_CUT_VARIABLE}=1`,
    `${run.runner} --filterset "test(zfs_add_guest::${STEP10_LOG_DRAFT_TEST})" || true`,
  ].join('\n');
  guestThroughTheCut({ options, script, log, timeout: SUITE_TIMEOUT_MS });
  step10WaitForTheGuest(options, 'step10-log-draft-wait.log');
  const judged = [
    'set -eu',
    `test -s ${kept}`,
    `test "$(cat ${bootOfTheCut})" != "$(cat /proc/sys/kernel/random/boot_id)"`,
    `echo "log draft power cut: kept ${kept} under boot $(cat ${bootOfTheCut}), answering under $(cat /proc/sys/kernel/random/boot_id)"`,
  ].join('\n');
  guest({ options, script: judged, log: 'step10-log-draft-cut.log', timeout: RECORD_TIMEOUT_MS });
}

/** The log-only draft arm's second half: the next command mounts, replays the log and keeps the draft. */
function step10LogDraftAfter(options: Options): void {
  step10SplitArm(options, STEP10_AFTER, STEP10_LOG_DRAFT_TEST, 'step10-log-draft-after');
}

/** Take down every mount the arms left, destroy the pool, and record what remains. */
function step10Teardown(options: Options): void {
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    ...removeGuestPool(addPool,),
    '{ echo "pools after the step 10 arms:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 10 arms:"',
    'zfs list -H -o name -r || true',
    'echo "mounts left below the step 10 checkout:"',
    `grep --fixed-strings " ${STEP10_CHECKOUT_PATH}" /proc/self/mountinfo || true`,
    '} | tee /root/step10-teardown.log',
  ].join('\n');
  guest({ options, script, log: 'step10-teardown.log', timeout: RECORD_TIMEOUT_MS });
}

/** Record the add arm's versions and pull its logs. */
function step10Record(options: Options): void {
  /**
   The environment the versions script reads: the prebuilt route prints the pushed nextest rather than the guest's
   Cargo toolchain, which a `prepare-zfs` guest does not have.
   */
  const versionEnvironment = step10OpenZfsOf(options,);
  /**
   The compiler and runner version lines: the in-guest build prints the Rust toolchain and Cargo nextest, and the
   prebuilt route prints the nextest binary installed with its archive.
   */
  const toolLines = (options.addTestsBuildDir === undefined)
    ? ['/root/.cargo/bin/rustc --version', '/root/.cargo/bin/cargo nextest --version',]
    : [`${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_NEXTEST_NAME} --version`,];
  /**
   The logs the guest wrote under `/root` that this run copies into its pushed folder and pulls.
   */
  const logNames: readonly string[] = (options.addTestsBuildDir === undefined)
    ? ['step10-suite', 'step10-teardown', 'step10-versions', 'step10-wrapper-build',]
    : ['step10-suite', 'step10-teardown', 'step10-versions',];
  const versions = [
    'set -eu',
    `export ${versionEnvironment}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    'git --version',
    ...toolLines,
    '} | tee /root/step10-versions.log',
  ].join('\n');
  guest({ options, script: versions, log: 'step10-versions.log', timeout: RECORD_TIMEOUT_MS });
  const share = [
    'set -eu',
    `test -d ${options.backend.pushedFolder}`,
    `for name in ${logNames.join(' ',)}; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend.pushedFolder}/; fi; done`,
  ].join('\n');
  guest({ options, script: share, log: 'step10-guest-share-logs.log', timeout: RECORD_TIMEOUT_MS });
  for (const name of logNames) {
    host({
      options,
      command: 'mvm',
      args: [...options.backend.mvmArgumentWords, 'pull', options.name, `${options.backend.pushedFolder}/${name}.log`, join(options.logDir, `${name}.log`)],
      log: `step10-host-pull-${name}.log`,
    });
  }
}

/**
 Run step 10's pool, its suite, the two arms a reboot and a power cut split, and the teardown, in the guest the driver
 prepared, and pull the logs even when an arm failed.

 The order is one guest's: the suite's own arms, then T27's two records written, the guest rebooted, T27's record read
 after the reboot and after an export and import of its dataset, then the red control's replaced folder required to fail,
 then T28's record written and the guest's power cut the instant it is, and that record read back.
 */
function step10(options: Options): void {
  let failure: unknown = null;
  try {
    step10Pool(options);
    step10Arms(options,);
    step10BootBefore(options);
    step10BootReboot(options);
    // The read comes before the plant: the plant replaces a folder of the checkout, which a half after the reboot
    // imports and mounts, and the green half must read the record before the red one is allowed to fail.
    step10BootAfter(options);
    step10BootPlant(options);
    step10PowerBefore(options);
    step10PowerAfter(options);
  } catch (thrown) {
    failure = thrown;
  }
  try {
    step10Teardown(options);
  } catch (teardown) {
    if (failure === null)
      throw teardown;
    console.error(`step 10: the teardown also failed: ${teardown}`);
  }
  try {
    step10Record(options);
  } catch (recordFailure) {
    console.error(`step 10: recording also failed: ${recordFailure}`);
  }
  if (failure !== null)
    throw failure;
}

const steps: Record<string, (checked: Options) => void> = {
  create,
  prepare,
  [PREPARE_FOR_PREBUILT_TESTS]: prepare,
  run,
  record,
  destroy,
  wrapper: step3,
  pool: step3Pool,
  arm: runThenDestroy,
  all: runThenDestroy,
};

//region The step 7 arms: the intent, the receipt and the nudge

/** The step 7 fixture root. */
const STEP7_FIXTURE_ROOT = '/home/zfs-step-7-protocol-fixture';
/** The step 7 pool, a 1 GiB encrypted image like the measurements' fixture. */
const STEP7_POOL = 'zfsstep7';
/** The clone parent the nudge's direct grant is withheld from. */
const STEP7_PARENT = `${STEP7_POOL}/clones`;
/** The clone whose own properties the arms read and change. */
const STEP7_CLONE = `${STEP7_PARENT}/one`;
/** The snapshot the clone is made from. */
const STEP7_CLONE_SNAPSHOT = `${STEP7_POOL}/checkout@protocol-arm`;
/**
 The zedlet the measurement reads, which records its own arrival and nothing else.
 This guest builds OpenZFS with `--prefix`, so zed's compiled configuration directory is the prefix's `etc/zfs`,
 not `/etc/zfs`.
 */
const STEP7_ZEDLET = `${OPENZFS_PREFIX}/etc/zfs/zed.d/history_event-step7_probe`;
/** The log the zedlet appends to. */
const STEP7_ZEDLET_LOG = '/root/step7-zedlet.log';
/** The wrapper's packages, unpacked inside the guest for the arms. */
const STEP7_WRAPPER_ROOT = '/opt/zfs-step-7-repo';
/** The wrapper crate itself, below that root. */
const STEP7_WRAPPER_DIR = `${STEP7_WRAPPER_ROOT}/package/git-policy/cli`;

/**
 Make the step 7 pool and start a real ZED with one test zedlet.
 The zedlet writes only its own arrival, so a measurement from one property change to that line is the delivery the
 design's item 5 counts, and the product's receipt is written and read by the arm through the product's own code.
 */
function step7Pool(options: Options): void {
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    `mkdir --parents ${STEP7_FIXTURE_ROOT}`,
    `chmod 0755 ${STEP7_FIXTURE_ROOT}`,
    `if zpool list -H -o name | grep --quiet "^${STEP7_POOL}$"; then zpool destroy -f ${STEP7_POOL}; fi`,
    `rm --recursive --force ${STEP7_FIXTURE_ROOT}/checkout`,
    `rm --force ${STEP7_FIXTURE_ROOT}/pool.img ${STEP7_FIXTURE_ROOT}/raw-key`,
    `truncate --size 1G ${STEP7_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP7_FIXTURE_ROOT}/raw-key`,
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP7_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 -O acltype=posixacl ${STEP7_POOL} ${STEP7_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=${STEP7_FIXTURE_ROOT}/checkout ${STEP7_POOL}/checkout`,
    `zfs create -o mountpoint=legacy -o canmount=off ${STEP7_PARENT}`,
    `zfs snapshot ${STEP7_CLONE_SNAPSHOT}`,
    `zfs clone -o mountpoint=legacy ${STEP7_CLONE_SNAPSHOT} ${STEP7_CLONE}`,
    `printf '%s\n' '#!/bin/sh' 'printf "zedlet %s %s %s %s %s\\n" "$(date +%s%N)" "$ZEVENT_CLASS" "$ZEVENT_HISTORY_DSNAME" "$ZEVENT_POOL" "$ZEVENT_HISTORY_INTERNAL_STR" >> ${STEP7_ZEDLET_LOG}' > ${STEP7_ZEDLET}`,
    `chmod 0755 ${STEP7_ZEDLET}`,
    'systemctl stop zfs-zed.service 2>/dev/null || true',
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PREFIX}/sbin:/usr/sbin:/usr/bin:/sbin:/bin systemctl start zfs-zed.service`,
    'systemctl is-active zfs-zed.service',
    `rm --force ${STEP7_ZEDLET_LOG}`,
    `zfs list -o name,guid,mountpoint,mounted,canmount -r ${STEP7_POOL}`,
  ].join('\n');
  guest({ options, script, log: 'step7-pool.log', timeout: RECORD_TIMEOUT_MS });
}

/** The environment the step 7 arms read inside the guest. */
function step7Environment(options: Options): string {
  return `MONOCHROMATIC_ZFS_STEP7_GUEST=${options.backend.hostnameOf(options.name)} ` +
    `MONOCHROMATIC_ZFS_FIXTURE_SBIN=${OPENZFS_PREFIX}/sbin ` +
    `MONOCHROMATIC_ZFS_STEP7_POOL=${STEP7_POOL} ` +
    `MONOCHROMATIC_ZFS_STEP7_PARENT=${STEP7_PARENT} ` +
    `MONOCHROMATIC_ZFS_STEP7_CLONE=${STEP7_CLONE} ` +
    `MONOCHROMATIC_ZFS_STEP7_ACCOUNT=${ACCOUNT} ` +
    `MONOCHROMATIC_ZFS_STEP7_ZEDLET_LOG=${STEP7_ZEDLET_LOG}`;
}

/** Push the wrapper's packages, build the crate's tests inside the guest, and run the step 7 arms. */
function step7Arms(options: Options): void {
  const repository = join(import.meta.dirname, '../../../..');
  const tarball = join(options.logDir, 'step7-wrapper.tar.gz');
  host({
    options,
    command: 'tar',
    args: ['--create', '--gzip', '--file', tarball, '--exclude=target', '--exclude=node_modules', '--directory', repository, ...STEP4_WRAPPER_PACKAGES],
    log: 'step7-host-package.log',
  });
  host({
    options,
    command: 'mvm',
    args: [...options.backend.mvmArgumentWords, 'push', options.name, tarball, options.backend.pushDestinationOf('step7-wrapper.tar.gz')],
    log: 'step7-guest-push.log',
  });
  const build = [
    'set -eu',
    `if test -f ${options.backend.pushedFolder}/step7-wrapper.tar.gz; then cp ${options.backend.pushedFolder}/step7-wrapper.tar.gz /root/step7-wrapper.tar.gz; fi`,
    `mkdir --parents ${STEP7_WRAPPER_ROOT}`,
    `tar --extract --gzip --file /root/step7-wrapper.tar.gz --directory ${STEP7_WRAPPER_ROOT}`,
    `cd ${STEP7_WRAPPER_DIR}`,
    'export PATH=/root/.cargo/bin:$PATH',
    'cargo build --release --tests --locked --jobs 2 > /root/step7-wrapper-build.log 2>&1',
    'tail --lines=3 /root/step7-wrapper-build.log',
  ].join('\n');
  guest({ options, script: build, log: 'step7-wrapper-build.log', timeout: CRATE_BUILD_TIMEOUT_MS });

  const suite = [
    'set -eu',
    `cd ${STEP7_WRAPPER_DIR}`,
    'export HOME=/root',
    `export ${STEP4_OPENZFS}`,
    `export ${step7Environment(options)}`,
    'if cargo nextest run --release --test-threads 1 --no-fail-fast --status-level all --no-capture ' +
      '--run-ignored all --lib --filterset "test(mount_protocol_arm_)" ' +
      '> /root/step7-suite.log 2>&1; then status=0; else status=$?; fi',
    'tail --lines=80 /root/step7-suite.log',
    'test "$status" = 0',
    'if grep --quiet "^SKIP worktree_clone_mount_protocol::" /root/step7-suite.log; then echo "a step 7 arm returned without running"; exit 1; fi',
    'grep --quiet "^MEASUREMENT mount-protocol event-to-zedlet-us=" /root/step7-suite.log',
    'grep --quiet "^MEASUREMENT mount-protocol event-to-receipt-us=" /root/step7-suite.log',
    'grep --quiet "^MEASUREMENT mount-protocol event-to-answer-us=" /root/step7-suite.log',
  ].join('\n');
  guest({ options, script: suite, log: 'step7-suite.log', timeout: SUITE_TIMEOUT_MS });
}

/** What the step 7 pool left behind, then the pool is destroyed and its logs pulled. */
function step7Teardown(options: Options): void {
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    'systemctl stop zfs-zed.service 2>/dev/null || true',
    `rm --force ${STEP7_ZEDLET}`,
    `zpool destroy -f ${STEP7_POOL} 2>/dev/null || true`,
    `rm --recursive --force ${STEP7_FIXTURE_ROOT}`,
    'systemctl is-active zfs-zed.service || true',
    '{ echo "pools after the step 7 arms:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 7 arms:"',
    'zfs list -H -o name -r || true',
    '} | tee /root/step7-teardown.log',
  ].join('\n');
  guest({ options, script, log: 'step7-teardown.log', timeout: RECORD_TIMEOUT_MS });
}

/** Record the step 7 run's versions and pull its logs. */
function step7Record(options: Options): void {
  const versions = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    'zed --version 2>/dev/null || true',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/step7-versions.log',
  ].join('\n');
  guest({ options, script: versions, log: 'step7-versions.log', timeout: RECORD_TIMEOUT_MS });
  const share = [
    'set -eu',
    `test -d ${options.backend.pushedFolder}`,
    `for name in step7-suite step7-teardown step7-versions step7-wrapper-build step7-zedlet; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend.pushedFolder}/; fi; done`,
  ].join('\n');
  guest({ options, script: share, log: 'step7-guest-share-logs.log', timeout: RECORD_TIMEOUT_MS });
  for (
    const name of [
      'step7-suite',
      'step7-teardown',
      'step7-versions',
      'step7-wrapper-build',
      'step7-zedlet',
    ] as const
  ) {
    host({
      options,
      command: 'mvm',
      args: [...options.backend.mvmArgumentWords, 'pull', options.name, `${options.backend.pushedFolder}/${name}.log`, join(options.logDir, `${name}.log`)],
      log: `step7-host-pull-${name}.log`,
    });
  }
}

//region The step 16 arm: the snapshot batch over a real clone

/**
 The step 16 arm's fixture root.
 Its datasets are legacy mountpoints, so nothing in this arm is mounted and the arm needs no mount table.
 */
const STEP16_FIXTURE_ROOT = batchPool.root;
/** The step 16 pool, a 1 GiB encrypted image like the measurements' fixture. */
const STEP16_POOL = batchPool.pool;
/** The checkout dataset whose base snapshot every arm's clone is made from. */
const STEP16_CHECKOUT = `${STEP16_POOL}/checkout`;
/** The unmounted parent every arm's clone is made under. */
const STEP16_CLONE_PARENT = `${STEP16_POOL}/clones`;
/** The snapshot the arms clone; the arms take their own snapshots of the clone. */
const STEP16_BASE_SNAPSHOT = `${STEP16_CHECKOUT}@batch-base`;
/** Where the wrapper's packages are unpacked inside the guest. */
const STEP16_WRAPPER_ROOT = '/opt/zfs-step-16-batch-repo';
/** The wrapper crate itself, below that root. */
const STEP16_WRAPPER_DIR = `${STEP16_WRAPPER_ROOT}/package/git-policy/cli`;
/**
 Make the step 16 pool:
 a 1 GiB encrypted image,
 an unmounted checkout dataset with the base snapshot the arms clone,
 and the unmounted clone parent.
 No mountpoint is ever mounted, so the arm leaves no mount behind and needs no unmount in its teardown.
 */
function step16Pool(options: Options): void {
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    ...removeGuestPool(batchPool,),
    `mkdir --parents ${STEP16_FIXTURE_ROOT}`,
    `chmod 0755 ${STEP16_FIXTURE_ROOT}`,
    `truncate --size 1G ${STEP16_FIXTURE_ROOT}/pool.img`,
    `head --bytes 32 /dev/urandom > ${STEP16_FIXTURE_ROOT}/raw-key`,
    `zpool create -o cachefile=none -O mountpoint=none -O encryption=aes-256-gcm -O keyformat=raw -O keylocation=file://${STEP16_FIXTURE_ROOT}/raw-key -O recordsize=32K -O compression=zstd-3 ${STEP16_POOL} ${STEP16_FIXTURE_ROOT}/pool.img`,
    `zfs create -o mountpoint=legacy -o canmount=off ${STEP16_CHECKOUT}`,
    `zfs create -o mountpoint=legacy -o canmount=off ${STEP16_CLONE_PARENT}`,
    `zfs snapshot ${STEP16_BASE_SNAPSHOT}`,
    `zfs list -o name,mountpoint,mounted,canmount -r ${STEP16_POOL}`,
  ].join('\n');
  guest({ options, script, log: 'step16-pool.log', timeout: RECORD_TIMEOUT_MS });
}

/** The environment the step 16 arms read inside the guest. */
function step16Environment(options: Options): string {
  return `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_GUEST=${options.backend.hostnameOf(options.name)} ` +
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_POOL=${STEP16_POOL} ` +
    `MONOCHROMATIC_ZFS_SNAPSHOT_BATCH_SBIN=${OPENZFS_PREFIX}/sbin`;
}

/** Push the wrapper's packages, build the crate's tests inside the guest, and run the step 16 arms. */
function step16Arms(options: Options): void {
  host(wrapperTestsBuild({
    chosen: options,
    suite: 'batch',
  },),);
  /**
   The shell checks the captured nextest rows even if a guest guard returned successfully.
   */
  const suite = [
    'set -eu',
    `cd ${STEP16_WRAPPER_DIR}`,
    'export HOME=/root',
    `export ${STEP4_OPENZFS}`,
    `export ${step16Environment(options)}`,
    ...batchTestSteps(),
  ].join('\n',);
  guest({ options, script: suite, log: 'step16-suite.log', timeout: SUITE_TIMEOUT_MS });
}

/** What the step 16 pool left behind, then the pool is destroyed. */
function step16Teardown(options: Options): void {
  const script = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    ...removeGuestPool(batchPool,),
    '{ echo "pools after the step 16 arms:"',
    'zpool list -H -o name || true',
    'echo "datasets after the step 16 arms:"',
    'zfs list -H -o name -r || true',
    'echo "mounts left below the step 16 fixture root:"',
    `grep --fixed-strings " ${STEP16_FIXTURE_ROOT}/" /proc/self/mountinfo || true`,
    '} | tee /root/step16-teardown.log',
  ].join('\n');
  guest({ options, script, log: 'step16-teardown.log', timeout: RECORD_TIMEOUT_MS });
}

/** Record the step 16 run's versions and pull its logs. */
function step16Record(options: Options): void {
  const versions = [
    'set -eu',
    `export ${STEP4_OPENZFS}`,
    '{ uname --kernel-release',
    'cat /sys/module/zfs/version',
    'zfs version',
    '/root/.cargo/bin/rustc --version',
    '/root/.cargo/bin/cargo nextest --version',
    '} | tee /root/step16-versions.log',
  ].join('\n');
  guest({ options, script: versions, log: 'step16-versions.log', timeout: RECORD_TIMEOUT_MS });
  const share = [
    'set -eu',
    `test -d ${options.backend.pushedFolder}`,
    `for name in step16-suite step16-teardown step16-versions step16-wrapper-build; do if test -f /root/$name.log; then cp /root/$name.log ${options.backend.pushedFolder}/; fi; done`,
  ].join('\n');
  guest({ options, script: share, log: 'step16-guest-share-logs.log', timeout: RECORD_TIMEOUT_MS });
  for (
    const name of [
      'step16-wrapper-build',
      'step16-teardown',
      'step16-versions',
      'step16-suite',
    ] as const
  ) {
    host({
      options,
      command: 'mvm',
      args: [...options.backend.mvmArgumentWords, 'pull', options.name, `${options.backend.pushedFolder}/${name}.log`, join(options.logDir, `${name}.log`)],
      log: `step16-host-pull-${name}.log`,
    });
  }
}

/**
 Run the whole step 16 arm in the prepared guest and always leave the pool and the fixture root destroyed,
 with the teardown evidence and the logs pulled out even when an arm failed.
 */
function step16(options: Options): void {
  let failure: unknown = null;
  try {
    step16Pool(options);
    step16Arms(options,);
  } catch (thrown) {
    failure = thrown;
  }
  try {
    step16Teardown(options);
  } catch (thrown) {
    console.error(
      `Could not remove the snapshot test pool ${STEP16_POOL} on ${options.name}. Inspect the pool and files before retrying.`,
      thrown,
    );
    failure ??= thrown;
  }
  try {
    step16Record(options);
  } catch (thrown) {
    console.error(
      `Could not collect all the snapshot test logs from ${options.name}. Check ${options.logDir} for the logs already saved.`,
      thrown,
    );
    failure ??= thrown;
  }
  if (failure !== null)
    throw failure;
}

//endregion The step 16 arm: the snapshot batch over a real clone

//region The root sweep's guest tests on a prepared pool

/** The sweep tests' checkout path, which the recipe makes as an empty folder each pool step. */
const SWEEP_CHECKOUT_PATH = '/root/sweep-checkout';

/** The environment the sweep tests read inside the guest. */
function sweepGuestEnvironment(options: Options): string {
  return `CLI_GIT_ZFS_SWEEP_GUEST=${options.backend.hostnameOf(options.name)} ` +
    `CLI_GIT_ZFS_SWEEP_POOL=${sweepPool.pool} ` +
    `CLI_GIT_ZFS_SWEEP_SBIN=${OPENZFS_PREFIX}/sbin ` +
    `CLI_GIT_ZFS_SWEEP_CHECKOUT=${SWEEP_CHECKOUT_PATH}`;
}

/**
 Make the plain pool the root sweep's guest tests build their encrypted and plain layouts on.
 The tests make and destroy their own datasets below it; this step only removes any earlier fixture and makes the pool.
 */
function sweepGuestPool(options: Options): void {
  const script = [
    'set -eu',
    `export ${STEP10_OPENZFS_PREBUILT}`,
    ...worktreeAddModuleStep(options, 'step 8 sweep',),
    ...removeGuestPool(sweepPool,),
    `mkdir --parents ${sweepPool.root}`,
    `chmod 0755 ${sweepPool.root}`,
    `truncate --size 1G ${sweepPool.root}/pool.img`,
    `zpool create -f -O mountpoint=none ${sweepPool.pool} ${sweepPool.root}/pool.img`,
    `rm --recursive --force ${SWEEP_CHECKOUT_PATH} /root/sweep-encrypted-checkout /root/sweep-stale-checkout /root/sweep-slot-files-checkout /root/sweep-test-fixtures`,
    `mkdir --parents ${SWEEP_CHECKOUT_PATH}`,
    'rm --force /var/lib/git-policy-cli-second-pool.img',
    'rm --recursive --force /var/lib/second-checkout /etc/monochromatic-git-policy-cli /var/lib/monochromatic-git-policy-cli /run/git-worktree-clone-mount-probe /run/git-worktree-clone-mount-results',
    `zfs list -o name,mountpoint,mounted,canmount -r ${sweepPool.pool}`,
  ].join('\n');
  guest({ options, script, log: 'step8-sweep-pool.log', timeout: RECORD_TIMEOUT_MS });
}

/**
 Install the prebuilt wrapper and test archive and run every `zfs_sweep_guest` test on the prepared pool.
 The step refuses a run that names no build folder, because `prepare-zfs` leaves no Rust toolchain in the guest.
 */
function sweepGuestArm(options: Options): void {
  if (options.addTestsBuildDir === undefined)
    throw new Error(`step 'zfs-sweep-arm' needs --add-tests-build-dir <directory> holding the build 'zfs-add-build' wrote`);
  installZfsAddTestsBuild(options, 'step8-sweep',);
  const runner = zfsAddTestsNextestRunCommand();
  const script = [
    'set -eu',
    `cd ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`,
    'export HOME=/root',
    `export ${STEP10_OPENZFS_PREBUILT}`,
    `export ${sweepGuestEnvironment(options)}`,
    'export CLI_GIT_TEST_ROOT=/root/sweep-test-fixtures',
    ...sweepTestSteps(runner,),
  ].join('\n');
  guest({ options, script, log: 'step8-sweep-suite.log', timeout: SUITE_TIMEOUT_MS });
}

//endregion The root sweep's guest tests on a prepared pool

/**
 The arguments selecting this guest and its work.
 */
const chosen = parseFixtureOptions();
mkdirSync(chosen.logDir, { recursive: true, mode: 0o700, });
/**
 The steps this branch adds, which the recipe's own `steps` table does not hold.
 Kept in one place of its own so a branch that adds other steps merges beside it rather than through it.
 */
const step4Steps: Record<string, (checked: Options) => void> = {
  'zfs-attach-arm': step4,
  'zfs-attach-pool': step4Pool,
};
/**
 The step 7 arms, in one place of their own so a branch that adds other steps merges beside it.
 `zfs-protocol-pool` makes the pool and starts ZED; `zfs-protocol-arm` pushes the wrapper and runs the arms against
 that guest; `zfs-protocol-record` and `zfs-protocol-teardown` keep the logs and remove what the run made.
 */
const step7Steps: Record<string, (checked: Options) => void> = {
  'zfs-protocol-pool': step7Pool,
  'zfs-protocol-arm': step7Arms,
  'zfs-protocol-record': step7Record,
  'zfs-add-pool': step10Pool,
  'zfs-add-arm-account': step10Account,
  'zfs-add-boot-before': step10BootBefore,
  'zfs-add-boot-reboot': step10BootReboot,
  'zfs-add-boot-plant': step10BootPlant,
  'zfs-add-boot-after': step10BootAfter,
  'zfs-add-power-before': step10PowerBefore,
  'zfs-add-power-after': step10PowerAfter,
  'zfs-add-log-draft-before': step10LogDraftBefore,
  'zfs-add-log-draft-after': step10LogDraftAfter,
  'zfs-add-teardown': step10Teardown,
  'zfs-add-record': step10Record,
  'zfs-protocol-teardown': step7Teardown,
};
/**
 The step 6 gate arms, in one place of their own so a branch that adds other steps merges beside it.
 `zfs-gate-arm` runs the control on a guest the recipe prepared; the `run` step runs the same control
 once by itself, so a whole `all` run never reports a skipped gate arm.
 */
const gateSteps: Record<string, (checked: Options) => void> = {
  'zfs-gate-arm': (checked: Options): void => gateArm(checked, 'compatible', 'gate-control-arm'),
  'zfs-gate-version-arm': gateVersionArm,
  'zfs-gate-change-arm': gateChangeArm,
};
/**
 The step 16 arms, in one place of their own so a branch that adds other steps merges beside it.
 `zfs-batch-pool` makes the pool, `zfs-batch-arm` pushes the wrapper and runs the arms against that guest,
 and the record and teardown steps keep the logs and remove what the run made.
 */
const step16Steps: Record<string, (checked: Options) => void> = {
  'zfs-batch-pool': step16Pool,
  'zfs-batch-teardown': step16Teardown,
  'zfs-batch-record': step16Record,
};
/**
 The root sweep's guest test steps, in one place of their own so a branch that adds other steps merges beside it.
 `zfs-sweep-pool` makes the plain pool the tests build their layouts on, and `zfs-sweep-arm` installs the prebuilt
 archive and runs every `zfs_sweep_guest` test against it.
 */
const sweepSteps: Record<string, (checked: Options) => void> = {
  'zfs-sweep-pool': sweepGuestPool,
  'zfs-sweep-arm': sweepGuestArm,
};
/**
 Select every step through the same list.
 A Map also keeps inherited names such as constructor out of the command line.
 */
const commands: ReadonlyMap<string, (checked: Options) => void> = new Map(Object.entries({
  ...steps,
  ...step4Steps,
  ...gateSteps,
  ...step7Steps,
  ...step16Steps,
  ...sweepSteps,
  'zfs-add-build': buildZfsAddTestsOutsideTheGuest,
  'zfs-add': step10,
  'zfs-add-arm': step10Arms,
  'zfs-batch-arm': step16,
},),);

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
step(chosen,);
console.log(`zfs step 2 fixture: step '${chosen.step}' finished; logs in ${chosen.logDir}`);

//endregion Entry point
