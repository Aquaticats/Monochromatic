// Running the ZFS add suite on this throwaway GitHub runner, one matrix share per job.

import {
  spawnSync,
} from 'node:child_process';
import {
  existsSync,
} from 'node:fs';
import {
  appendFile,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  ubuntuGuestZfsDeviceLines,
} from './expose-the-zfs-device-to-the-delegated-account.ts';
import {
  shellQuote,
} from './the-command-a-guest-is-sent.ts';
import {
  loadTheBuiltModuleStep,
} from './load-the-built-module-step.ts';
import {
  DOWNLOAD_RETRIES,
  DOWNLOAD_TIMEOUT_SECONDS,
  FIXTURE_ROOT,
  KERNEL_BTF,
  MODULE_BTF,
  OPENZFS_PATH,
  OPENZFS_PREFIX,
  OPENZFS_RELEASE,
  OPENZFS_SOURCE,
  OPENZFS_TARBALL_SHA256,
  PREPARE_BUILD_TIMEOUT_MS,
  PREPARE_PACKAGES_TIMEOUT_MS,
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  UBUNTU_GUEST_PACKAGES,
  ubuntuGuestInstallLines,
} from './prepare-the-ubuntu-guest-install.ts';
import {
  ubuntuGuestBtfLines,
  ubuntuGuestBuildLines,
} from './prepare-the-ubuntu-guest-build.ts';
import {
  asAccount,
  splitArms,
} from './fixture.run-the-zfs-worktree-add-tests.ts';
import {
  PULLED_LIST_JSON,
} from './moving-the-fetched-add-tests-files.ts';
import {
  guest,
  guestCapture,
} from './running-a-command-on-the-guest.ts';
import {
  runAccountArm,
  runSuiteShare,
} from './pulling-an-add-suite-guest-log.ts';
import {
  accountFailureOf,
} from './the-add-suite-account-result.ts';
import {
  ACCOUNT_TEST_NAME,
  addSuitePlanOf,
  addSuiteShareAssignedNamesOf,
  suiteOnlyWordOf,
} from './the-add-suite-share-plan.ts';
import {
  addSuiteCoverageProblemsOf,
  addSuiteFiltersetOf,
  mergeAddSuiteLogs,
  resultNameOf,
  type AddSuitePartLog,
} from './the-add-suite-split-across-guests.ts';
import {
  secondsSince,
} from './the-add-suite-step-seconds.ts';
import {
  step10Pool,
} from './the-step-10-add-suite-a-guest-runs.ts';
import {
  step10Teardown,
} from './the-step-10-teardown-and-record.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';
import {
  installZfsAddTestsBuild,
} from './what-the-add-tests-build-installs.ts';

//region Constants

/**
 How many trailing lines of a share or combined log are printed.
 */
const LOG_TAIL_LINES = 100;

/**
 The mode every log file this module writes is given.
 */
const LOG_FILE_MODE = 0o600;

/**
 The plan file this run's build step writes into its build folder for the later jobs.
 */
const SUITE_PLAN_FILE = 'suite-plan.json';

/**
 One saved plan written beside the archive.
 */
type SavedSuitePlan = {
  readonly shareCount: number;
  readonly accountSelected: boolean;
  readonly testNames: readonly string[];
  readonly names: readonly string[];
  readonly wholeNames: readonly string[];
};

//endregion Constants

//region Shared helpers

/**
 Print the timing lines and the tail of one log.

 @param timings - timing lines to print
 
 @param logText - the log whose tail is printed
 */
function printEndLines({
  timings,
  logText,
}: {
  readonly timings: readonly string[];
  readonly logText: string;
},): void {
  for (const line of timings)
    console.log(`zfs add suite: ${line}`,);
  /**
   The log already split, so the tail can be printed without re-reading the file.
   */
  const lines = logText.split('\n',);
  console.log(lines.slice(-LOG_TAIL_LINES,)
    .join('\n',),);
}

/**
 The build folder this run uses.

 @param options - run options

 @returns the build folder
 */
function buildDirectoryOf(options: Options,): string {
  return options.addTestsBuildDir ?? join(
    options.logDir,
    'add-tests-build',
  );
}

//endregion Shared helpers

//region Preparing this GitHub runner as the guest

/**
 Install the packages and prepare the same fixtures the guest preparation makes on a throwaway GitHub runner.

 @param options - run options
 */
export async function prepareThisMachineAsGuest(options: Options,): Promise<void> {
  await installThisMachineGuestPackages(options,);
  /**
   Where the workflow restored the module built once, so every share loads the same bytes.
   */
  const cacheDirectory = moduleCacheDirectoryOf();
  /**
   The kernel release this runner booted, because a module built for another kernel cannot load here.
   */
  const release = thisMachineKernelRelease();
  if ((cacheDirectory !== undefined) && moduleCacheHolds(
    cacheDirectory,
    release
  ))
    await useCachedModuleOnThisMachine({
      options,
      cacheDirectory,
      release,
    },);
  else {
    if (cacheDirectory !== undefined)
      console.log(`zfs add suite: no cached module for kernel ${release}, so this share builds OpenZFS ${OPENZFS_RELEASE}`,);
    await buildThisMachineModule(options,);
  }
}

/**
 Read this machine's kernel release.

 @returns the running kernel's release string

 @throws Error when `uname --kernel-release` failed or printed nothing
 */
function thisMachineKernelRelease(): string {
  /**
   The kernel release this runner booted, because a module built for another kernel cannot load here.
   */
  const release = spawnSync(
    'uname',
    ['--kernel-release'],
    { encoding: 'utf8', },
  );
  if ((release.error) || (release.status !== 0)
    || (release.stdout
      .trim()
      === ''))
    throw new Error(`this machine's kernel release could not be read: ${String(release.error ?? release.stderr,)}`,);
  return release.stdout
    .trim();
}

/**
 Where an earlier run's built module and userspace are cached, when the environment names one.

 @returns the cache folder, or undefined
 */
function moduleCacheDirectoryOf(): string | undefined {
  /**
   The environment word exactly as the workflow wrote it, trimmed before it is trusted as a path.
   */
  const value = (process.env
    .ZFS_MODULE_CACHE_DIR
    ?? '').trim();
  return (value === '') ? undefined : value;
}

/**
 Whether a cache folder holds the built OpenZFS userspace and the two modules for a kernel release.

 @param cacheDirectory - cache folder the workflow restored
 
 @param release - the running kernel's release

 @returns whether the built userspace and both module files are there
 */
function moduleCacheHolds(
  cacheDirectory: string,
  release: string,
): boolean {
  return existsSync(join(
    cacheDirectory,
    'opt',
    'openzfs-2.4.4',
    'sbin',
    'zfs',
  ),)
    && existsSync(join(
      cacheDirectory,
      'modules',
      release,
      'extra',
      'zfs.ko',
    ),)
    && existsSync(join(
      cacheDirectory,
      'modules',
      release,
      'extra',
      'spl.ko',
    ),);
}

/**
 Install the guest packages and the delegated account on this runner.

 @param options - run options
 */
async function installThisMachineGuestPackages(options: Options,): Promise<void> {
  /**
   The booted kernel’s release, because headers and modules are laid out by this string.
   */
  const kernelRelease = thisMachineKernelRelease();
  /**
   The package and tarball lines, run before the build so its tools and headers are present.
   */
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
  await guest({
    options,
    script: [
      ...install,
      'if ! id ubuntu >/dev/null 2>&1; then',
      '  if getent passwd 1000 >/dev/null 2>&1; then',
      '    useradd --non-unique --uid 1000 --create-home --shell /bin/bash ubuntu',
      '  else',
      '    useradd --uid 1000 --create-home --shell /bin/bash ubuntu',
      '  fi',
      'fi',
      'test "$(id -u ubuntu)" = 1000',
    ].join('\n',),
    log: 'this-machine-prepare.log',
    timeout: PREPARE_PACKAGES_TIMEOUT_MS,
  },);
}

/**
 Build and install OpenZFS 2.4.4 for this kernel and load its two modules.

 @param options - run options
 */
async function buildThisMachineModule(options: Options,): Promise<void> {
  /**
   The build lines, identical for a share that builds and for the job that builds once for the cache.
   */
  const build = [
    "echo \"zfs prepare: building OpenZFS for kernel $(uname --kernel-release)\"",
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
    ...loadTheBuiltModuleStep({ label: 'prepare', },),
    ...ubuntuGuestZfsDeviceLines({},),
    ...ubuntuGuestBtfLines({
      rootDirectory: '/root',
      sysDirectory: '/sys',
      modulesDirectory: '/lib/modules',
      buildLog: '/root/zfs-build.log',
    },),
    `test -f ${MODULE_BTF}`,
    `test -f ${KERNEL_BTF}`,
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version >> /root/zfs-build.log 2>&1`,
    `test "$(cat /sys/module/zfs/version)" = ${OPENZFS_RELEASE}`,
    'tail --lines=20 /root/zfs-build.log',
    'systemctl start zfs-zed || true',
  ].join('\n',);
  await guest({
    options,
    script: build,
    log: 'this-machine-module.log',
    timeout: PREPARE_BUILD_TIMEOUT_MS,
  },);
}

/**
 Copy this machine's built userspace and modules into the workflow's cache folder.

 @param options - run options
 
 @param cacheDirectory - cache folder the workflow will save
 
 @param release - the running kernel's release
 */
async function stageModuleIntoCache({
  options,
  cacheDirectory,
  release,
}: {
  readonly options: Options;
  readonly cacheDirectory: string;
  readonly release: string;
},): Promise<void> {
  /**
   The cache folder as one shell word, so the guest script cannot split it on spaces.
   */
  const quoted = shellQuote(cacheDirectory,);
  await guest({
    options,
    script: [
      'set -eu',
      `KERNEL_RELEASE=${shellQuote(release,)}`,
      `rm --recursive --force ${quoted}`,
      `mkdir --parents ${quoted}/opt ${quoted}/modules/$KERNEL_RELEASE/extra`,
      `cp --archive /opt/openzfs-2.4.4 ${quoted}/opt/openzfs-2.4.4`,
      `cp --archive /lib/modules/$KERNEL_RELEASE/extra/spl.ko /lib/modules/$KERNEL_RELEASE/extra/zfs.ko ${quoted}/modules/$KERNEL_RELEASE/extra/`,
      `echo "zfs prepare: staged the built OpenZFS userspace and $KERNEL_RELEASE modules in the cache folder"`,
    ].join('\n',),
    log: 'this-machine-module-cache.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Install the cached OpenZFS userspace and modules for this kernel and load them.

 @param options - run options
 
 @param cacheDirectory - cache folder the workflow restored
 
 @param release - the running kernel's release
 */
async function useCachedModuleOnThisMachine({
  options,
  cacheDirectory,
  release,
}: {
  readonly options: Options;
  readonly cacheDirectory: string;
  readonly release: string;
},): Promise<void> {
  /**
   The cache folder as one shell word, so the guest script cannot split it on spaces.
   */
  const quoted = shellQuote(cacheDirectory,);
  /**
   The shell whose steps build the archive from the crate folder, kept as one text so its log reads in order.
   */
  const script = [
    'set -eu',
    `KERNEL_RELEASE=${shellQuote(release,)}`,
    `echo "zfs prepare: using the cached OpenZFS userspace and modules for kernel $KERNEL_RELEASE"`,
    'rm --recursive --force /opt/openzfs-2.4.4',
    `cp --archive ${quoted}/opt/openzfs-2.4.4 /opt/openzfs-2.4.4`,
    'mkdir --parents /lib/modules/$KERNEL_RELEASE/extra',
    `cp --archive ${quoted}/modules/$KERNEL_RELEASE/extra/. /lib/modules/$KERNEL_RELEASE/extra/`,
    'depmod --all',
    ...loadTheBuiltModuleStep({ label: 'prepare', },),
    ...ubuntuGuestZfsDeviceLines({},),
    `test -f ${MODULE_BTF}`,
    `test -f ${KERNEL_BTF}`,
    `LD_LIBRARY_PATH=${OPENZFS_PREFIX}/lib PATH=${OPENZFS_PATH} zfs version >> /root/zfs-build.log 2>&1`,
    `test "$(cat /sys/module/zfs/version)" = ${OPENZFS_RELEASE}`,
    'systemctl start zfs-zed || true',
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'this-machine-module.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

/**
 Build the guest OpenZFS module once in the workflow's build job and stage it for the cache.

 @param options - run options
 */
export async function runThisMachineAddSuiteModule(options: Options,): Promise<void> {
  await installThisMachineGuestPackages(options,);
  /**
   The kernel release this runner booted, because a module built for another kernel cannot load here.
   */
  const release = thisMachineKernelRelease();
  await buildThisMachineModule(options,);
  /**
   Where the workflow restored the module built once, so every share loads the same bytes.
   */
  const cacheDirectory = moduleCacheDirectoryOf();
  if (cacheDirectory !== undefined)
    await stageModuleIntoCache({
      options,
      cacheDirectory,
      release,
    },);
}

/**
 Run the prepared pool recipe on this machine, including the zed profile and the pool of its own.

 @param options - run options
 */
async function preparePoolOnThisMachine(options: Options,): Promise<void> {
  await step10Pool({
    options,
    guest,
  },);
  await guest({
    options,
    script: 'systemctl start zfs-zed || true',
    log: 'this-machine-zed.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

//endregion Preparing this GitHub runner as the guest

//region The plan job

/**
 Write this run's matrix and plan file from the archive's list.

 @param options - run options holding the build folder and optional suite-only word
 */
export async function runThisMachineAddSuitePlan(options: Options,): Promise<void> {
  /**
   Where the archive, its list and the local nextest copy are written by this GitHub job.
   */
  const buildDirectory = buildDirectoryOf(options,);
  await mkdir(
    options.logDir,
    { recursive: true, },
  );
  /**
   The archive’s test list, the only record of which tests the archive actually contains.
   */
  const listJson = await readFile(
    join(
      buildDirectory,
      PULLED_LIST_JSON,
    ),
    'utf8',
  );
  /**
   The narrowing word from the option or environment, resolved once so the plan and this share agree.
   */
  const suiteOnly = suiteOnlyWordOf(((options.suiteOnly === undefined) ? {} : { explicit: options.suiteOnly, }),);
  /**
   The plan recomputed from the archive list, because the share must not trust a plan another job wrote.
   */
  const plan = addSuitePlanOf({
    listJson,
    ...((suiteOnly === undefined) ? {} : { suiteOnly, }),
  },);
  /**
   The plan the build job wrote, read back because the check job has only the downloaded folder.
   */
  const saved: SavedSuitePlan = {
    shareCount: plan.shareCount,
    accountSelected: plan.accountSelected,
    testNames: plan.testNames,
    names: plan.names,
    wholeNames: plan.wholeNames,
  };
  await writeFile(
    join(
      buildDirectory,
      SUITE_PLAN_FILE,
    ),
    `${JSON.stringify(saved,)}\n`,
    { mode: LOG_FILE_MODE, },
  );
  /**
   The matrix in the one-line form the workflow output takes, so the job expands it without re-planning.
   */
  const matrixJson = JSON.stringify(plan.matrix,);
  /**
   The workflow’s output file, absent outside a runner and therefore only appended when present.
   */
  const outputPath = process.env
    .GITHUB_OUTPUT;
  if ((outputPath !== undefined) && (outputPath !== ''))
    await appendFile(
      outputPath,
      `matrix=${matrixJson}\n`,
      'utf8',
    );
  console.log(`zfs add suite: ${String(plan.matrix
    .length,)} shares, ${String(plan.names
      .length,)} of ${String(plan.wholeNames
      .length,)} tests selected`,);
  console.log(matrixJson,);
}

//endregion The plan job

//region One share job

/**
 Run one share of the add suite on this machine and print its end lines.

 @param options - run options naming this share index and build folder
 */
export async function runThisMachineAddSuiteShare(options: Options,): Promise<void> {
  if (options.suiteShareIndex === undefined)
    throw new Error('a this-machine suite share needs --suite-share-index <n>',);
  if (options.addTestsBuildDir === undefined)
    throw new Error('a this-machine suite share needs --add-tests-build-dir <directory>',);
  await mkdir(
    options.logDir,
    { recursive: true, },
  );
  /**
   Where the archive, its list and the local nextest copy are written by this GitHub job.
   */
  const buildDirectory = buildDirectoryOf(options,);
  /**
   The archive’s test list, the only record of which tests the archive actually contains.
   */
  const listJson = await readFile(
    join(
      buildDirectory,
      PULLED_LIST_JSON,
    ),
    'utf8',
  );
  /**
   The narrowing word from the option or environment, resolved once so the plan and this share agree.
   */
  const suiteOnly = suiteOnlyWordOf(((options.suiteOnly === undefined) ? {} : { explicit: options.suiteOnly, }),);
  /**
   The plan recomputed from the archive list, because the share must not trust a plan another job wrote.
   */
  const plan = addSuitePlanOf({
    listJson,
    ...((suiteOnly === undefined) ? {} : { suiteOnly, }),
  },);
  /**
   Which share this job runs, naming both its tests and its log folder.
   */
  const shareIndex = options.suiteShareIndex;
  /**
   Whether this share is the trailing delegated-account share, whose arm differs from the root suite.
   */
  const accountShare = plan.accountSelected && (shareIndex === plan.shareCount);
  /**
   Exactly the tests this share must run, so a missing row is this share’s fault and no other’s.
   */
  const assignedNames = accountShare
    ? []
    : addSuiteShareAssignedNamesOf({
      testNames: plan.testNames,
      shareIndex,
      accountSelected: plan.accountSelected,
    },);
  /**
   When this share began, so its timing line covers preparation and tests together.
   */
  const started = Date.now();
  /**
   The step timings as they happen, written beside the logs because a share’s cost is judged from them.
   */
  const timings: string[] = [];
  await prepareThisMachineAsGuest(options,);
  await preparePoolOnThisMachine(options,);
  await installZfsAddTestsBuild({
    options,
    guest,
    guestCapture,
  },);
  /**
   The suite log this share produced, kept whole because the end lines and the verdict both read it.
   */
  let logText = '';
  if (accountShare) {
    logText = await runAccountArm({
      guestOptions: options,
      timings,
    },);
  }
  else {
    /**
     The share run’s log and assigned names, so the caller can merge without re-running the share.
     */
    const outcome = await runSuiteShare({
      guestOptions: options,
      filterset: addSuiteFiltersetOf(assignedNames,),
      assignedNames,
      timings,
    },);
    logText = outcome.text;
  }
  await step10Teardown({
    options,
    guest,
  },);
  timings.push(`share ${String(shareIndex,)} ${String(secondsSince(started,),)} s`,);
  await writeFile(
    join(
      options.logDir,
      'step10-suite-timing.log',
    ),
    `${timings.join('\n',)}\n`,
    { mode: LOG_FILE_MODE, },
  );
  printEndLines({
    timings,
    logText,
  },);
  if (accountShare) {
    /**
     Why the delegated account arm failed, empty only when that arm may pass.
     */
    const failure = accountFailureOf({
      accountResult: { accountText: logText, },
    },);
    if (failure !== '')
      throw new Error(`the delegated account arm failed: ${failure}`,);
    return;
  }
  /**
   The merged log and its failed and never-ran names, the words the check job prints and judges.
   */
  const merged = mergeAddSuiteLogs({
    parts: [
      {
        label: `share-${String(shareIndex,)}`,
        assignedNames,
        text: logText,
      },
    ],
    expectedNames: assignedNames,
    splitArmNames: [],
    elapsedSeconds: secondsSince(started,),
  },);
  if (merged.neverRanNames
    .length
    > 0)
    throw new Error(`share ${String(shareIndex,)} was cut off and ${String(merged.neverRanNames
      .length,)} tests never ran: ${merged.neverRanNames
        .join(', ',)}`,);
  if (merged.failedNames
    .length
    > 0)
    throw new Error(`share ${String(shareIndex,)} failed ${String(merged.failedNames
      .length,)} tests: ${merged.failedNames
        .join(', ',)}`,);
}

//endregion One share job

//region The last check job

/**
 Read one share's log, or a missing share's reason.

 @param path - the log file path
 
 @returns the log text, or no text when absent
 */
async function optionalLogOf(path: string,): Promise<string | undefined> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch {
    return undefined;
  }
}

/**
 Check every share's log and fail when a share is missing, a test did not run, or a test is red.

 @param options - run options naming the build folder and the downloaded share logs folder
 */
export async function runThisMachineAddSuiteCheck(options: Options,): Promise<void> {
  if (options.suiteLogsDir === undefined)
    throw new Error('the suite check needs --suite-logs-dir <directory>',);
  if (options.addTestsBuildDir === undefined)
    throw new Error('the suite check needs --add-tests-build-dir <directory>',);
  /**
   Where the archive, its list and the local nextest copy are written by this GitHub job.
   */
  const buildDirectory = buildDirectoryOf(options,);
  /**
   The plan the build job wrote, read back because the check job has only the downloaded folder.
   */
  const saved = JSON.parse(
    await readFile(
      join(
        buildDirectory,
        SUITE_PLAN_FILE,
      ),
      'utf8',
    ),
  ) as SavedSuitePlan;
  /**
   Every share’s part log in share order, so the merged summary follows the matrix.
   */
  const parts: AddSuitePartLog[] = [];
  for (let index = 0; index < saved.shareCount; index += 1) {
    /**
     Exactly the tests this share must run, so a missing row is this share’s fault and no other’s.
     */
    const assignedNames = addSuiteShareAssignedNamesOf({
      testNames: saved.testNames,
      shareIndex: index,
      accountSelected: saved.accountSelected,
    },);
    /**
     One share log’s text, read from its artifact folder because missing means that share never finished.
     */
    const text = await optionalLogOf(join(
      options.suiteLogsDir,
      `suite-share-${String(index,)}`,
      'step10-suite.log',
    ),);
    parts.push(text === undefined
      ? {
        label: `share-${String(index,)}`,
        assignedNames,
        failureReason: 'its log artifact is missing',
      }
      : {
        label: `share-${String(index,)}`,
        assignedNames,
        text,
      },);
  }
  /**
   Why the account arm failed, carried separately because the account test has no ordinary row.
   */
  let accountFailure = '';
  if (saved.accountSelected) {
    /**
     The account arm’s own log, read because its result is not in the root suite log.
     */
    const accountText = await optionalLogOf(join(
      options.suiteLogsDir,
      `suite-share-${String(saved.shareCount,)}`,
      'step10-account.log',
    ),);
    /**
     Exactly the tests this share must run, so a missing row is this share’s fault and no other’s.
     */
    const assignedNames = [ACCOUNT_TEST_NAME,];
    if (accountText === undefined) {
      parts.push({
        label: `share-${String(saved.shareCount,)}`,
        assignedNames,
        failureReason: 'its log artifact is missing',
      },);
      accountFailure = 'the guest carrying the account arm returned no account log';
    }
    else {
      parts.push({
        label: `share-${String(saved.shareCount,)}`,
        assignedNames,
        text: accountText,
      },);
      accountFailure = accountFailureOf({
        accountResult: { accountText, },
      },);
    }
  }
  /**
   The reboot and power-cut tests, named as not run because a cloud runner cannot cycle its guest.
   */
  const splitArmNames = splitArms
    .map(function fullName(arm: { readonly name: string }): string {
      return `zfs_add_guest::${arm.name}`;
    },)
    .filter(function selected(name: string,): boolean {
      return saved.names
        .includes(name,);
    },);
  /**
   Every test name a result row named, in log order, so the archive comparison sees repeats and gaps.
   */
  const ranNames: string[] = [];
  for (const part of parts) {
    if (part.text === undefined)
      continue;
    for (const line of part.text
      .split('\n',)) {
      /**
       The test a result row names, read from its marker because the row’s own words carry it.
       */
      const name = resultNameOf(line,);
      if (name !== '')
        ranNames.push(name,);
    }
  }
  /**
   Mismatches between rows and archive, thrown because a silent gap would read as a pass.
   */
  const coverageProblems = addSuiteCoverageProblemsOf({
    expectedNames: saved.names,
    ranNames,
  },);
  /**
   The merged log and its failed and never-ran names, the words the check job prints and judges.
   */
  const merged = mergeAddSuiteLogs({
    parts,
    expectedNames: saved.names,
    wholeTestCount: saved.wholeNames
      .length,
    splitArmNames,
    elapsedSeconds: 0,
    ...((accountFailure === '') ? {} : {
      accountFailure,
      accountName: ACCOUNT_TEST_NAME,
    }),
  },);
  printEndLines({
    timings: [],
    logText: merged.text,
  },);
  if (coverageProblems.length > 0)
    throw new Error(`the add suite's ran names do not match the archive's names: ${coverageProblems.join('; ',)}`,);
  if ((accountFailure !== '') && (!merged.failedNames
    .includes(ACCOUNT_TEST_NAME,)))
    throw new Error(`the delegated account arm failed: ${accountFailure}`,);
  if (merged.neverRanNames
    .length
    > 0)
    throw new Error(`the add suite was cut off and ${String(merged.neverRanNames
      .length,)} tests never ran: ${merged.neverRanNames
        .join(', ',)}`,);
  if (merged.failedNames
    .length
    > 0)
    throw new Error(`the add suite failed ${String(merged.failedNames
      .length,)} tests: ${merged.failedNames
        .join(', ',)}`,);
}

//endregion The last check job
