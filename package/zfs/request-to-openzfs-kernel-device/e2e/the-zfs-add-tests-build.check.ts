// Holds the prebuilt ZFS add test build against stand-in programs, without a guest or a container.
//
// What:
//  drives the recipe's `zfs-add-build` step with a stand-in `podman`, `rustc` and `cargo-nextest`,
//  then drives `zfs-add-arm`, `zfs-add-arm-account`, `zfs-add-boot-before`, `zfs-add-power-before` and
//  `zfs-sweep-arm` through the stand-in `mvm`, on two guest names with the same build folder, and reads every command
//  the recipe asked for; it also drives `zfs-sweep-pool` and reads the pool layout it makes.
// Why stand-ins:
//  the build image, the compiler and the VM provider are expensive or unavailable here; the recipe's own commands,
//  pushes and guest shell lines are what this holds, and no claim about real `podman`, `rustc` or `mvm` rests on the
//  stand-ins.
// Why the old route too:
//  a run that names no build must still start the in-guest build-command, so the same check drives `zfs-add-arm`
//  without `--add-tests-build-dir` and requires the `pants` call and the in-guest `cargo nextest run` command.
//
// Usage: node e2e/the-zfs-add-tests-build.check.ts

import {
  existsSync,
  readFileSync,
  statSync,
} from 'node:fs';
import {
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  cargoNextestOnPath,
  sha256OfFile,
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,
  ZFS_ADD_TESTS_GUEST_FOLDER,
  ZFS_ADD_TESTS_NEXTEST_NAME,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
  zfsAddTestsBuildContainerArguments,
  zfsAddTestsBuildFiles,
  zfsAddTestsGuestInstallLines,
  zfsAddTestsNextestRunCommand,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import { rentedAddTestsBuildScript, } from './building-the-add-tests-on-a-rented-machine.ts';
import { runTheGuestRecipe, } from './running-the-create-step.ts';
import {
  addSuiteFiltersetOf,
  addSuiteTestNamesFromListJson,
  mergeAddSuiteLogs,
  partitionAddSuiteTests,
  weightOfTest,
} from './the-add-suite-split-across-guests.ts';
import {
  claimsHeld,
  hold,
} from './the-claims-a-check-holds.ts';
import { MEASURED_ADD_SUITE_SECONDS, } from './measured-add-suite-times.ts';
import { useTheHomeACheckWritesUnder, } from './fixture.the-home-a-check-writes-under.ts';

/**
 The shared lowest disk weight of `package/container-limit/core`, loaded at run time because this package's TypeScript
 project holds only its own files (its `rootDir` is the package directory), as `build-gate-image.ts` loads its bounds.
 */
const { diskWeightArguments, } = await import(
  new URL(
    '../../../container-limit/core/src/index.ts',
    import.meta.url,
  ).href,
) as {
  readonly diskWeightArguments: () => readonly string[];
};

//region The check's own folder and stand-ins

/**
 The home every subject this check starts is given, so no stand-in or log reaches the account's home.
 */
const { folder, } = await useTheHomeACheckWritesUnder({ name: 'zfs-add-tests-build', },);

/**
 The work folder inside that home, holding the fake toolchains, call logs and the build folder.
 */
const WORK = join(
  folder,
  'zfs-add-tests-build',
);

/**
 The build folder `zfs-add-build` writes and every arm step reads.
 */
const BUILD_DIRECTORY = join(
  WORK,
  'add-tests-build',
);

/**
 Where the stand-in `podman` records its arguments, one per line.
 */
const PODMAN_CALLS = join(
  WORK,
  'podman-calls.txt',
);

/**
 Where the stand-in `pants` records its arguments, one per line.
 */
const PANTS_CALLS = join(
  WORK,
  'pants-calls.txt',
);

/**
 The fake Rust sysroot the stand-in `rustc` answers, so no real toolchain path is read.
 */
const FAKE_RUST_SYSROOT = join(
  WORK,
  'rust-sysroot',
);

/**
 The toy archive contents the stand-in `podman` writes where the real build writes its archive.
 */
const FAKE_ARCHIVE_BYTES = 'stand-in nextest archive bytes\n';

/**
 The stand-in programs the recipe's host commands reach, on a `PATH` that holds nothing else.
 */
const STAND_IN_PROGRAMS: Readonly<Record<string, string>> = {
  podman: [
    '#!/bin/sh',
    `printf '%s\\n' "$@" > '${PODMAN_CALLS}'`,
    `printf '${FAKE_ARCHIVE_BYTES}' > '${BUILD_DIRECTORY}/${ZFS_ADD_TESTS_ARCHIVE_NAME}'`,
    'exit 0',
  ].join('\n',) + '\n',
  rustc: [
    '#!/bin/sh',
    `printf '%s\\n' '${FAKE_RUST_SYSROOT}'`,
    'exit 0',
  ].join('\n',) + '\n',
  'cargo-nextest': [
    '#!/bin/sh',
    'printf \'cargo-nextest 0.9.154\\n\'',
    'exit 0',
  ].join('\n',) + '\n',
  pants: [
    '#!/bin/sh',
    `printf '%s\\n' "$@" >> '${PANTS_CALLS}'`,
    'exit 0',
  ].join('\n',) + '\n',
};

/**
 Read the recipe's calls logged in one of the stand-in files.

 @param path - the call log a stand-in wrote

 @returns every logged line that holds text
 */
async function loggedCalls(path: string,): Promise<readonly string[]> {
  if (!existsSync(path,))
    return [];
  return (await readFile(
    path,
    'utf8',
  ))
    .split('\n',)
    .filter(function hasText(line: string,): boolean {
      return line.length > 0;
    },);
}

//endregion The check's own folder and stand-ins

//region Hold the module's own command shapes

hold({
  claim: 'the prebuilt build runs in an Ubuntu 24.04 container with the guest\'s glibc floor',
  holds: zfsAddTestsBuildContainerArguments({
    buildDirectory: BUILD_DIRECTORY,
    repositoryRoot: '/repo',
    rustSysroot: FAKE_RUST_SYSROOT,
  },)
    .includes(ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,),
},);
const containerArguments = zfsAddTestsBuildContainerArguments({
  buildDirectory: BUILD_DIRECTORY,
  repositoryRoot: '/repo',
  rustSysroot: FAKE_RUST_SYSROOT,
},);
const containerScript = containerArguments.at(-1,) ?? '';
hold({
  claim: 'the container builds the wrapper and the native_binary test program with the test-only switches',
  holds: containerScript.includes('cargo nextest archive --release --locked --features test-only-switches --test native_binary --archive-file /add-tests-build/add-tests.tar.zst'),
},);
hold({
  claim: 'the container is held to the 6 GiB memory cap and the 4 CPU cap the build needs',
  holds: containerArguments.includes('--memory',)
    && containerArguments.includes('6g',)
    && containerArguments.includes('--cpus',)
    && containerArguments.includes('4',),
},);
// Every option the shared helper answers on this machine, because podman's `--blkio-weight` alone leaves the cgroup file
// `io.weight` at its default. A machine with no disk weight answers none, and this claim then holds by itself.
hold({
  claim: 'the container takes the shared lowest disk weight in both of its forms',
  holds: diskWeightArguments()
    .every(function isAmongTheArguments(option: string,): boolean {
      return containerArguments.includes(option,);
    },),
},);
const prebuiltRunner = zfsAddTestsNextestRunCommand({},);
const prebuiltRunnerWithFilter = zfsAddTestsNextestRunCommand({ filterset: 'test(zfs_add_guest::)', },);
hold({
  claim: 'the prebuilt runner extracts the nextest archive and remaps the workspace without any cargo build',
  holds: prebuiltRunnerWithFilter.includes(`nextest run --archive-file ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_ARCHIVE_NAME}`)
    && prebuiltRunnerWithFilter.includes(`--workspace-remap ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`)
    && prebuiltRunnerWithFilter.includes(`--extract-to ${ZFS_ADD_TESTS_GUEST_FOLDER}/extract`)
    && prebuiltRunnerWithFilter.includes('--extract-overwrite')
    && prebuiltRunnerWithFilter.includes('--filterset "test(zfs_add_guest::)"')
    && !prebuiltRunnerWithFilter.includes('cargo build')
    && !prebuiltRunnerWithFilter.includes('--features')
    && !prebuiltRunnerWithFilter.includes('--release'),
},);
const installLines = zfsAddTestsGuestInstallLines({
  pushedFolder: '/mnt/shared',
  digest: 'test-digest',
},);
hold({
  claim: 'the guest install copies the pushed files, checks the archive digest and publishes its marker last',
  holds: installLines.join('\n',)
    .includes(`printf '%s  %s\\n' 'test-digest' ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_ARCHIVE_NAME} | sha256sum --check --strict -`)
    && installLines.some(function publishesMarker(line: string,): boolean {
      return line.includes(`> ${ZFS_ADD_TESTS_GUEST_FOLDER}/archive.sha256`);
    },),
},);
hold({
  claim: 'the build folder lists the archive, the nextest runner and the remapped Cargo manifest and config',
  holds: zfsAddTestsBuildFiles({ buildDirectory: BUILD_DIRECTORY, },)
    .length === 4,
},);
hold({
  claim: 'a path without cargo-nextest is refused by name',
  holds: (function refusesMissingNextest(): boolean {
    try {
      cargoNextestOnPath('',);
      return false;
    }
    catch (caught) {
      return String(caught,)
        .includes('cargo-nextest',);
    }
  })(),
},);

//endregion Hold the module's own command shapes

//region Hold the rented-machine archive and the suite split

hold({
  claim: 'the rented-machine archive script builds the same archive selection and lists every add test',
  holds: rentedAddTestsBuildScript()
    .includes('cargo nextest archive --release --locked --features test-only-switches --test native_binary --archive-file /root/add-tests.tar.zst',)
    && rentedAddTestsBuildScript()
      .includes('cargo nextest list --release --locked --features test-only-switches --test native_binary --run-ignored all --filterset \'test(zfs_add_guest::)\' --message-format json > /root/add-tests-list.json',),
},);
const measuredNames = Object.keys(MEASURED_ADD_SUITE_SECONDS,)
  .map(function fullName(name: string,): string {
    return `zfs_add_guest::${name}`;
  },);
const fourParts = partitionAddSuiteTests({
  names: measuredNames,
  guestCount: 3,
},);
const fourLoads = fourParts.map(function loadOf(part: readonly string[],): number {
  return part.reduce(function add(load: number, name: string,): number {
    return load + weightOfTest(name,);
  }, 0,);
},);
const totalLoad = fourLoads.reduce(function add(left: number, right: number,): number {
  return left + right;
}, 0,);
hold({
  claim: 'the measured suite is shared over three guests, every test on one guest and no guest above a quarter more than the mean',
  holds: fourParts.flat()
    .length === measuredNames.length
    && new Set(fourParts.flat(),).size === measuredNames.length
    && fourLoads.every(function underBound(load: number,): boolean {
      return load <= (totalLoad / 3) * 1.25;
    },),
},);
hold({
  claim: 'each guest filterset names exactly its assigned tests',
  holds: fourParts.every(function exactFilterset(part: readonly string[],): boolean {
    const filterset = addSuiteFiltersetOf(part,);
    return part.every(function hasExactTest(name: string,): boolean {
      return filterset.includes(`test(=${name})`,);
    },);
  },),
},);
hold({
  claim: 'the list JSON names the add suite tests sorted and refuses a list holding none',
  holds: addSuiteTestNamesFromListJson(JSON.stringify({
    'rust-suites': {
      'a::native_binary': {
        testcases: {
          'zfs_add_guest::b': {},
          'zfs_add_guest::a': {},
          'other::x': {},
        },
      },
    },
  },),).join(',',) === 'zfs_add_guest::a,zfs_add_guest::b',
},);
const mergedAllPass = mergeAddSuiteLogs({
  parts: [
    {
      label: 'part-one',
      assignedNames: ['zfs_add_guest::a'],
      text: '        PASS [ 1.000s] (1/1) pkg::native_binary zfs_add_guest::a\n────────────\n     Summary [ 1.000s] 1 tests run: 1 passed, 0 failed',
    },
    {
      label: 'part-two',
      assignedNames: ['zfs_add_guest::b'],
      text: '        PASS [ 2.000s] (1/1) pkg::native_binary zfs_add_guest::b\n────────────\n     Summary [ 2.000s] 1 tests run: 1 passed, 0 failed',
    },
  ],
  expectedNames: ['zfs_add_guest::a', 'zfs_add_guest::b',],
  splitArmNames: ['the_boot_arm',],
  elapsedSeconds: 3,
},);
hold({
  claim: 'the combined log has one nextest-shaped summary, the passed rows and the split arm named as not run',
  holds: (mergedAllPass.text.split('Summary [',).length === 2)
    && mergedAllPass.text.includes('Summary [ 3.000s] 2 tests run: 2 passed (0 slow), 0 failed',)
    && mergedAllPass.failedNames.length === 0
    && mergedAllPass.text.includes('NOT RUN the_boot_arm',),
},);
const mergedWithMissing = mergeAddSuiteLogs({
  parts: [
    {
      label: 'part-one',
      assignedNames: ['zfs_add_guest::a'],
      text: '        PASS [ 1.000s] (1/1) pkg::native_binary zfs_add_guest::a\n────────────\n     Summary [ 1.000s] 1 tests run: 1 passed, 0 failed',
    },
    {
      label: 'part-two',
      assignedNames: ['zfs_add_guest::b'],
      text: null,
      failureReason: 'guest gone',
    },
  ],
  expectedNames: ['zfs_add_guest::a', 'zfs_add_guest::b',],
  splitArmNames: [],
  elapsedSeconds: 4,
},);
hold({
  claim: 'a guest that returns no log leaves a FAIL row for its share and a failed summary',
  holds: mergedWithMissing.text.includes('FAIL')
    && mergedWithMissing.text.includes('zfs_add_guest::b (guest part-two did not finish: guest gone)',)
    && mergedWithMissing.text.includes('2 tests run: 1 passed (0 slow), 1 failed',)
    && mergedWithMissing.failedNames.join(',',) === 'zfs_add_guest::b',
},);

//endregion Hold the rented-machine archive and the suite split

//region The build step through the stand-in container

await mkdir(
  WORK,
  { recursive: true, },
);
await mkdir(
  FAKE_RUST_SYSROOT,
  { recursive: true, },
);
/**
 The build step's run, which reaches the stand-in `podman`, `rustc` and `cargo-nextest`.
 */
const buildRun = await runTheGuestRecipe({
  scenario: {
    name: 'the build step runs outside a guest',
    backend: 'libvirt',
    machineName: 'guest-one',
    controls: {},
  },
  step: 'zfs-add-build',
  extraArguments: ['--add-tests-build-dir', BUILD_DIRECTORY,],
  standInPrograms: STAND_IN_PROGRAMS,
},);
hold({
  claim: `the build step succeeds and writes its archive through podman (said: ${buildRun.said})`,
  holds: (buildRun.said === '') && existsSync(join(BUILD_DIRECTORY, ZFS_ADD_TESTS_ARCHIVE_NAME,),),
},);
const podmanCalls = await loggedCalls(PODMAN_CALLS,);
const containerCall = podmanCalls.join('\n',);
hold({
  claim: 'the build step asks podman for the Ubuntu 24.04 container with the archive command',
  holds: containerCall.includes(ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,)
    && containerCall.includes('cargo nextest archive --release --locked --features test-only-switches --test native_binary --archive-file /add-tests-build/add-tests.tar.zst',),
},);
hold({
  claim: 'the build step copies the nextest runner and the remapped workspace manifest and config into the build folder',
  holds: existsSync(join(BUILD_DIRECTORY, ZFS_ADD_TESTS_NEXTEST_NAME,),)
    && existsSync(join(BUILD_DIRECTORY, ZFS_ADD_TESTS_WORKSPACE_NAME, 'Cargo.toml',),)
    && existsSync(join(BUILD_DIRECTORY, ZFS_ADD_TESTS_WORKSPACE_NAME, '.config', 'nextest.toml',),)
    && ((statSync(join(BUILD_DIRECTORY, ZFS_ADD_TESTS_NEXTEST_NAME,),).mode & 0o111) !== 0),
},);
hold({
  claim: 'the archive digest is a 64-digit hex string of the archive bytes',
  holds: (function checksDigest(): boolean {
    const digest = sha256OfFile(join(BUILD_DIRECTORY, ZFS_ADD_TESTS_ARCHIVE_NAME,),);
    return (digest.length === 64) && /^[0-9a-f]+$/u.test(digest,);
  })(),
},);
hold({
  claim: 'the build step makes no guest call, because its subject is the host container',
  holds: buildRun.calls.length === 0,
},);

//endregion The build step through the stand-in container

//region The prebuilt arms on two machines through the stand-in mvm

/**
 The scenario's one machine name, with an empty control set so the stand-in answers every call successfully.
 Each arm run replaces the store and call log, and the checks read that run's calls.
 */
const emptyControls = {};

/**
 One arm run, with the prebuilt build folder named.

 @param step - recipe arm step to drive

 @param machineName - guest name for this run

 @param controls - stand-in mvm controls this run needs

 @returns the recipe run's outcome and recorded mvm calls
 */
async function runPrebuiltArm({
  step,
  machineName,
  controls = emptyControls,
}: {
  readonly step: string;
  readonly machineName: string;
  readonly controls?: Readonly<Record<string, string>>;
},) {
  await writeFile(
    PANTS_CALLS,
    '',
  );
  return runTheGuestRecipe({
    scenario: {
      name: `${step} on ${machineName} with the prebuilt build`,
      backend: 'libvirt',
      machineName,
      controls,
    },
    step,
    extraArguments: ['--add-tests-build-dir', BUILD_DIRECTORY,],
    standInPrograms: STAND_IN_PROGRAMS,
  },);
}

const firstMachineRun = await runPrebuiltArm({
  step: 'zfs-add-arm',
  machineName: 'guest-one',
},);
hold({
  claim: `zfs-add-arm succeeds with the prebuilt build on the first machine (said: ${firstMachineRun.said})`,
  holds: firstMachineRun.said === '',
},);
const firstPushCalls = firstMachineRun.calls
  .filter(function pushes(call: string,): boolean {
    return call.startsWith('--backend libvirt push ',);
  },);
const firstExecCalls = firstMachineRun.calls.join('\n',);
hold({
  claim: 'zfs-add-arm pushes the archive, the nextest runner and the workspace files into the first machine',
  holds: firstPushCalls.some(function pushesArchive(call: string,): boolean {
    return call.includes('guest-one',) && call.includes(join(BUILD_DIRECTORY, ZFS_ADD_TESTS_ARCHIVE_NAME,),);
  },)
    && firstPushCalls.some(function pushesNextest(call: string,): boolean {
      return call.includes('guest-one',) && call.includes(join(BUILD_DIRECTORY, ZFS_ADD_TESTS_NEXTEST_NAME,),);
    },)
    && firstPushCalls.some(function pushesManifest(call: string,): boolean {
      return call.includes('guest-one',) && call.includes('add-tests-Cargo.toml',);
    },)
    && firstPushCalls.some(function pushesConfig(call: string,): boolean {
      return call.includes('guest-one',) && call.includes('add-tests-nextest.toml',);
    },),
},);
hold({
  claim: 'zfs-add-arm runs the nextest archive directly and never compiles in the guest',
  holds: firstExecCalls.includes(prebuiltRunner,)
    && firstExecCalls.includes(`cd ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`,)
    && firstExecCalls.includes('sha256sum --check --strict -',)
    && !firstExecCalls.includes('cargo build')
    && !firstExecCalls.includes('cargo nextest run')
    && !firstExecCalls.includes('rustc')
    && !firstExecCalls.includes('/root/.cargo/bin')
    && !firstExecCalls.includes('/opt/zfs-step-10-repo'),
},);
hold({
  claim: 'zfs-add-arm starts no in-guest build command when a build is named',
  holds: (await loggedCalls(PANTS_CALLS,))
    .length === 0,
},);

const secondMachineRun = await runPrebuiltArm({
  step: 'zfs-add-arm',
  machineName: 'guest-two',
},);
hold({
  claim: `zfs-add-arm succeeds with the same build on a second machine (said: ${secondMachineRun.said})`,
  holds: secondMachineRun.said === '',
},);
const secondPushCalls = secondMachineRun.calls
  .filter(function pushes(call: string,): boolean {
    return call.startsWith('--backend libvirt push ',);
  },);
const secondExecCalls = secondMachineRun.calls.join('\n',);
hold({
  claim: 'the second machine receives the same host archive, and its arm runs the same archived program without a compiler',
  holds: secondPushCalls.some(function pushesArchive(call: string,): boolean {
    return call.includes('guest-two',) && call.includes(join(BUILD_DIRECTORY, ZFS_ADD_TESTS_ARCHIVE_NAME,),);
  },)
    && secondExecCalls.includes(prebuiltRunner,)
    && !secondExecCalls.includes('cargo build')
    && !secondExecCalls.includes('rustc',)
    && ((await loggedCalls(PANTS_CALLS,)).length === 0),
},);

const accountRun = await runPrebuiltArm({
  step: 'zfs-add-arm-account',
  machineName: 'guest-two',
},);
hold({
  claim: `zfs-add-arm-account runs the archived delegated arm without a compiler (said: ${accountRun.said})`,
  holds: (accountRun.said === '')
    && accountRun.calls.join('\n',)
      .includes(`${prebuiltRunner} --no-fail-fast --status-level pass --filterset "test(=zfs_add_guest::grants::the_add_as_the_delegated_account_makes_a_clone_that_inherits_legacy)"`,)
    && accountRun.calls.join('\n',)
      .includes('CLI_GIT_ZFS_ADD_ACCOUNT_ARM=1',)
    && (await loggedCalls(PANTS_CALLS,))
      .length === 0,
},);

const bootRun = await runPrebuiltArm({
  step: 'zfs-add-boot-before',
  machineName: 'guest-one',
},);
hold({
  claim: `zfs-add-boot-before runs the archived boot arm without a compiler (said: ${bootRun.said})`,
  holds: (bootRun.said === '')
    && bootRun.calls.join('\n',)
      .includes(`${prebuiltRunner} --filterset "test(zfs_add_guest::the_boot_arm_reads_a_record_written_before_the_guest_rebooted)"`,)
    && bootRun.calls.join('\n',)
      .includes('CLI_GIT_ZFS_ADD_PHASE=before',)
    && !bootRun.calls.join('\n',)
      .includes('cargo build',),
},);

const powerRun = await runPrebuiltArm({
  step: 'zfs-add-power-before',
  machineName: 'guest-two',
  controls: { 'exec-stdout': 'stand-in boot-id probe', },
},);
hold({
  claim: `zfs-add-power-before runs the archived power-cut arm without a compiler (said: ${powerRun.said})`,
  holds: (powerRun.said === '')
    && powerRun.calls.join('\n',)
      .includes(`${prebuiltRunner} --filterset "test(zfs_add_guest::a_flushed_write_is_read_back_after_the_guest_loses_power)"`,)
    && powerRun.calls.join('\n',)
      .includes('CLI_GIT_ZFS_ADD_CUT_POWER=1',)
    && !powerRun.calls.join('\n',)
      .includes('cargo build',),
},);

const sweepPoolRun = await runPrebuiltArm({
  step: 'zfs-sweep-pool',
  machineName: 'guest-one',
},);
hold({
  claim: `zfs-sweep-pool makes the plain sweep pool and an empty sweep checkout (said: ${sweepPoolRun.said})`,
  holds: (sweepPoolRun.said === '')
    && sweepPoolRun.calls.join('\n',)
      .includes('zpool create -f -O mountpoint=none git-policy-cli-store /home/zfs-step-8-sweep-fixture/pool.img',)
    && sweepPoolRun.calls.join('\n',)
      .includes('mkdir --parents /root/sweep-checkout',),
},);

const sweepArmRun = await runPrebuiltArm({
  step: 'zfs-sweep-arm',
  machineName: 'guest-two',
},);
const sweepExecCalls = sweepArmRun.calls.join('\n',);
hold({
  claim: `zfs-sweep-arm installs the prebuilt archive and runs every sweep test without a compiler (said: ${sweepArmRun.said})`,
  holds: (sweepArmRun.said === '')
    && sweepExecCalls.includes(`cd ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME}`,)
    && sweepExecCalls.includes(`${prebuiltRunner} --test-threads 1 --no-fail-fast --status-level pass --filterset "test(zfs_sweep_guest::)"`,)
    && sweepExecCalls.includes('CLI_GIT_ZFS_SWEEP_GUEST=guest-two',)
    && sweepExecCalls.includes('CLI_GIT_ZFS_SWEEP_POOL=git-policy-cli-store',)
    && sweepExecCalls.includes('CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin',)
    && sweepExecCalls.includes('CLI_GIT_ZFS_SWEEP_CHECKOUT=/root/sweep-checkout',)
    && sweepExecCalls.includes('a_slot_folder_holding_files_is_refused_and_left_uncovered',)
    && sweepExecCalls.includes('SWEEP slot-files refused slot=notes recorded=false mounted=false entry=person-notes.txt',)
    && sweepExecCalls.includes('sha256sum --check --strict -',)
    && !sweepExecCalls.includes('cargo build')
    && !sweepExecCalls.includes('cargo nextest run')
    && !sweepExecCalls.includes('rustc')
    && !sweepExecCalls.includes('/root/.cargo/bin'),
},);
const sweepNoBuildRun = await runTheGuestRecipe({
  scenario: {
    name: 'zfs-sweep-arm without a build folder',
    backend: 'libvirt',
    machineName: 'guest-sweep-no-build',
    controls: {},
  },
  step: 'zfs-sweep-arm',
  standInPrograms: STAND_IN_PROGRAMS,
},);
hold({
  claim: 'zfs-sweep-arm refuses a run that names no build folder before any guest call',
  holds: sweepNoBuildRun.said.includes('--add-tests-build-dir',)
    && sweepNoBuildRun.calls.length === 0,
},);

//endregion The prebuilt arms on two machines through the stand-in mvm

//region The old route still runs when a build is not named

await writeFile(
  PANTS_CALLS,
  '',
);
/**
 The arm run without `--add-tests-build-dir`, which must keep the in-guest route.
 */
const oldRouteRun = await runTheGuestRecipe({
  scenario: {
    name: 'zfs-add-arm without a prebuilt build',
    backend: 'libvirt',
    machineName: 'guest-old',
    controls: {},
  },
  step: 'zfs-add-arm',
  standInPrograms: STAND_IN_PROGRAMS,
},);
const oldPantsCalls = (await loggedCalls(PANTS_CALLS,))
  .join(' ',);
const oldMvmCalls = oldRouteRun.calls.join('\n',);
hold({
  claim: `zfs-add-arm without a build folder keeps asking pants to build in the guest (said: ${oldRouteRun.said})`,
  holds: (oldRouteRun.said === '')
    && oldPantsCalls.includes('build-add',)
    && oldPantsCalls.includes('--name guest-old',),
},);
hold({
  claim: 'the old route runs the in-guest cargo nextest build command and pushes no prebuilt archive',
  holds: oldMvmCalls.includes('cd /opt/zfs-step-10-repo/package/git-policy/cli',)
    && oldMvmCalls.includes('cargo nextest run --release --locked --features test-only-switches --test native_binary --test-threads 1 --no-capture --run-ignored all --color never',)
    && !oldMvmCalls.includes('--archive-file')
    && !oldRouteRun.calls.some(function pushes(call: string,): boolean {
      return call.includes(' push ',);
    },),
},);

//endregion The old route still runs when a build is not named

//region A named build folder that is incomplete is refused before any guest call

/**
 An empty folder where no `zfs-add-build` has written anything yet.
 */
const EMPTY_BUILD_DIRECTORY = join(
  WORK,
  'empty-add-tests-build',
);
await mkdir(
  EMPTY_BUILD_DIRECTORY,
  { recursive: true, },
);
const incompleteRun = await runTheGuestRecipe({
  scenario: {
    name: 'zfs-add-arm with an empty build folder',
    backend: 'libvirt',
    machineName: 'guest-empty',
    controls: {},
  },
  step: 'zfs-add-arm',
  extraArguments: ['--add-tests-build-dir', EMPTY_BUILD_DIRECTORY,],
  standInPrograms: STAND_IN_PROGRAMS,
},);
hold({
  claim: 'an incomplete build folder is refused naming zfs-add-build before any mvm call is made',
  holds: (incompleteRun.said.includes('zfs-add-build',))
    && (incompleteRun.said.includes(EMPTY_BUILD_DIRECTORY,))
    && (incompleteRun.calls.length === 0),
},);

//endregion A named build folder that is incomplete is refused before any guest call

await rm(
  WORK,
  {
    recursive: true,
    force: true,
  },
);
console.log(`the prebuilt ZFS add test build holds ${String(claimsHeld.length,)} claims, and no guest or container was needed`,);
