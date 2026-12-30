/**
 Build the wrapper and its ZFS add guest tests once outside the guest, and run the same nextest archive on every
 prepared guest without a compiler there.

 What:
  the Ubuntu 24.04 container command that makes the nextest archive,
  the host files the build folder holds,
  the files pushed into a guest,
  the shell lines that install and verify them there,
  and the direct `cargo-nextest nextest run --archive-file` command each add arm uses.
 Why a container with Ubuntu 24.04:
  this machine runs CachyOS with glibc 2.44, while the Ubuntu 24.04 guests carry glibc 2.39, so a binary linked here does
  not start there; a build in Ubuntu 24.04 links the guest's own C library floor, and the wrapper publishes no static
  musl target for releases (`.github/workflows/cargo-publish.yml`, the monochromatic-git-policy-cli matrix names only the
  two GNU targets).
 Why nextest archive:
  it packs the test binary and the non-test wrapper binary the tests start through `NEXTEST_BIN_EXE_`, and
  `cargo-nextest nextest run --archive-file` extracts both and runs the named tests without cargo or rustc on the
  target machine (nextest's "Archiving and reusing builds": "Cargo does not need to be installed on the target
  machine"). The workspace remap folder only has to hold a Cargo.toml for nextest to accept it.
 */

import {
  createHash,
} from 'node:crypto';
import {
  createReadStream,
} from 'node:fs';
import {
  access,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  pipeline,
} from 'node:stream/promises';

/**
 Sentinel saying one PATH directory holds no nextest executable.
 */
const NO_CANDIDATE: unique symbol = Symbol('this PATH directory holds no nextest executable',);

/**
 The shared lowest disk weight of `package/container-limit/core`, loaded at run time because this package's TypeScript
 project holds only its own files (its `rootDir` is the package directory), as `build-gate-image.ts` loads its bounds.
 */
type DiskWeightModule = {
  readonly diskWeightArguments: () => readonly string[];
};

/**
 Whether a value is a plain record, so its named fields can be read without a type assertion.

 @param value - the loaded value to inspect

 @returns whether the value holds named fields

 @example
 ```ts
 isRecord(value); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 The loaded disk weight module checked against its expected shape.

 @param value - what the dynamic import answered

 @returns the checked module

 @throws Error when the module exports no diskWeightArguments function

 @example
 ```ts
 const module = diskWeightModuleOf(loaded);
 ```
 */
function diskWeightModuleOf(value: unknown,): DiskWeightModule {
  if ((!isRecord(value,)) || ((typeof value.diskWeightArguments) !== 'function'))
    throw new Error('the container limit module exports no diskWeightArguments',);
  /**
   The builder function read out of the loaded module.
   */
  const loaded = value.diskWeightArguments;
  return {
    diskWeightArguments: function diskWeightWords(): readonly string[] {
      /**
       What the builder answered, checked as a word list before use.
       */
      const words: unknown = Reflect.apply(
        loaded,
        undefined,
        [],
      );
      if (!Array.isArray(words,))
        throw new Error('diskWeightArguments answered no word list',);
      return words.filter(function isWord(word: unknown,): word is string {
        return (typeof word) === 'string';
      },);
    },
  };
}

/**
 What the dynamic import of the container limit module answered.
 */
const loadedDiskWeights: unknown = await import(
  new URL(
    '../../../container-limit/core/src/index.ts',
    import.meta.url,
  ).href,
);
/**
 The shared disk weight argument builder of `package/container-limit/core`.
 */
const { diskWeightArguments, } = diskWeightModuleOf(loadedDiskWeights,);

//region Where the build and the guest copies live

/**
 The container image the add tests are built in: Ubuntu 24.04, the release whose glibc floor the guests carry.
 */
export const ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE: string = 'docker.io/library/ubuntu:24.04';

/**
 The nextest archive's name in the host build folder and in the guest.
 */
export const ZFS_ADD_TESTS_ARCHIVE_NAME: string = 'add-tests.tar.zst';

/**
 The nextest executable's name in the host build folder and in the guest.
 It is the same version that wrote the archive, so the archive's format and the runner agree.
 */
export const ZFS_ADD_TESTS_NEXTEST_NAME: string = 'cargo-nextest';

/**
 The folder under the host build folder and under the guest build folder that nextest remaps the workspace to.
 */
export const ZFS_ADD_TESTS_WORKSPACE_NAME: string = 'workspace';

/**
 The digest marker the guest install writes last, so a later arm step can skip the push when this exact archive is
 already installed.
 */
export const ZFS_ADD_TESTS_DIGEST_NAME: string = 'archive.sha256';

/**
 The folder inside a guest holding the installed nextest archive, runner, workspace manifest and nextest config.
 `/opt` is traversable by the delegated account, unlike `/root`.
 */
export const ZFS_ADD_TESTS_GUEST_FOLDER: string = '/opt/zfs-add-tests-build';

/**
 The folder nextest extracts the archive into inside the guest.
 */
export const ZFS_ADD_TESTS_EXTRACT_FOLDER: string = `${ZFS_ADD_TESTS_GUEST_FOLDER}/extract`;

/**
 How many compile jobs the container's build gets: the run's owner set one build at a time under a 6 GiB cap, and two
 jobs stay inside that cap.
 */
export const ZFS_ADD_TESTS_BUILD_JOBS: string = '2';

/**
 The container's CPU bound, matching the four vCPUs the repository's build containers take.
 */
export const ZFS_ADD_TESTS_BUILD_CPUS: string = '4';

/**
 The container's memory bound, the owner's 6 GiB cap on the one build at a time.
 */
export const ZFS_ADD_TESTS_BUILD_MEMORY: string = '6g';

/**
 The container's process bound, enough for rustc's threads and cargo's build scripts under `TasksMax` 2048.
 */
export const ZFS_ADD_TESTS_BUILD_PIDS_LIMIT: string = '4096';

/**
 Milliseconds the container build may take.
 Sized from the host build measurement recorded in the run's report; a build that outlives it stops rather than holding
 a guest run.
 */
export const ZFS_ADD_TESTS_BUILD_TIMEOUT_MS: number = 3_600_000;

/**
 Milliseconds pushing the archive into a guest may take.
 The local push of the measured archive took a few seconds; a cloud backend has more room here.
 */
export const ZFS_ADD_TESTS_PUSH_TIMEOUT_MS: number = 300_000;

//endregion Where the build and the guest copies live

//region The host build folder

/**
 One file the host build folder holds and one guest receives.
 */
export type ZfsAddTestsBuildFile = {
  /**
   The path in the host build folder.
   */
  readonly localPath: string;
  /**
   The file name in the backend's pushed folder inside the guest.
   */
  readonly sharedName: string;
  /**
   The path the guest install gives the file.
   */
  readonly guestPath: string;
};

/**
 Every file pushed into a guest for the prebuilt add tests.

 @param buildDirectory - host folder the `zfs-add-build` step wrote
 
 @param guestFolder - guest folder that holds the installed build

 @returns each local path, its shared upload name and its installed guest path

 @example
 ```ts
 zfsAddTestsBuildFiles('/work/add-build');
 ```
 */
export function zfsAddTestsBuildFiles({
  buildDirectory,
  guestFolder = ZFS_ADD_TESTS_GUEST_FOLDER,
}: {
  readonly buildDirectory: string;
  readonly guestFolder?: string;
}): readonly ZfsAddTestsBuildFile[] {
  return [
    {
      localPath: join(
        buildDirectory,
        ZFS_ADD_TESTS_ARCHIVE_NAME,
      ),
      sharedName: ZFS_ADD_TESTS_ARCHIVE_NAME,
      guestPath: `${guestFolder}/${ZFS_ADD_TESTS_ARCHIVE_NAME}`,
    },
    {
      localPath: join(
        buildDirectory,
        ZFS_ADD_TESTS_NEXTEST_NAME,
      ),
      sharedName: ZFS_ADD_TESTS_NEXTEST_NAME,
      guestPath: `${guestFolder}/${ZFS_ADD_TESTS_NEXTEST_NAME}`,
    },
    {
      localPath: join(
        buildDirectory,
        ZFS_ADD_TESTS_WORKSPACE_NAME,
        'Cargo.toml',
      ),
      sharedName: 'add-tests-Cargo.toml',
      guestPath: `${guestFolder}/${ZFS_ADD_TESTS_WORKSPACE_NAME}/Cargo.toml`,
    },
    {
      localPath: join(
        buildDirectory,
        ZFS_ADD_TESTS_WORKSPACE_NAME,
        '.config',
        'nextest.toml',
      ),
      sharedName: 'add-tests-nextest.toml',
      guestPath: `${guestFolder}/${ZFS_ADD_TESTS_WORKSPACE_NAME}/.config/nextest.toml`,
    },
  ];
}

/**
 Find the host's `cargo-nextest` executable on `PATH`.

 @param path - the search path, colon separated

 @returns the first executable's path

 @throws Error naming the missing executable when no directory on the path holds it
 
 @example
 ```ts
 cargoNextestOnPath();
 ```
 */
export async function cargoNextestOnPath(path: string = '',): Promise<string> {
  /**
   Every directory the path names, skipping empty entries.
   */
  const directories = path
    .split(':',)
    .filter(function nonEmpty(directory: string,): boolean {
      return directory.length > 0;
    },);
  /**
   The candidate executable in each path directory, or {@link NO_CANDIDATE} where none stands.
   */
  const candidates = await Promise.all(directories.map(async function candidateIn(
    directory: string,
  ): Promise<string | typeof NO_CANDIDATE> {
    /**
     The candidate executable in this path directory.
     */
    const candidate = join(
      directory,
      ZFS_ADD_TESTS_NEXTEST_NAME,
    );
    try {
      await access(candidate,);
      return candidate;
    }
    catch (caught: unknown) {
      if (!(Error.isError(caught,) && ('code' in caught)
        && (caught.code === 'ENOENT')))
        console.error(
          'zfs add tests: a file that may not be read counts as absent:',
          caught,
        );
      return NO_CANDIDATE;
    }
  },),);
  /**
   The first candidate executable the path holds.
   */
  const found = candidates.find(function isCandidate(
    value: string | typeof NO_CANDIDATE,
  ): boolean {
    return value !== NO_CANDIDATE;
  },);
  if ((found === NO_CANDIDATE) || (found === undefined))
    throw new Error(
      `no ${ZFS_ADD_TESTS_NEXTEST_NAME} executable is on PATH, so the add tests cannot be archived: run 'pants --no-pantsd run //:chromapm.install' to install the repository's locked cargo-nextest`,
    );
  return found;
}

/**
 The SHA-256 hex digest of one file, read in fixed-size blocks so a large archive needs no matching buffer.

 @param path - the file to read

 @returns its lowercase hexadecimal SHA-256 digest

 @throws Error when the file cannot be opened or read
 
 @example
 ```ts
 sha256OfFile();
 ```
 */
export async function sha256OfFile(path: string,): Promise<string> {
  /**
   The incremental hash the file bytes are fed into.
   */
  const hash = createHash('sha256',);
  await pipeline(
    createReadStream(path,),
    hash,
  );
  return hash.digest('hex',);
}

/**
 Check that the host build folder holds every file the guest install pushes.

 @param buildDirectory - host folder the `zfs-add-build` step wrote

 @throws Error naming the first missing file and the step that writes it
 
 @example
 ```ts
 requireCompleteZfsAddTestsBuild();
 ```
 */
export async function requireCompleteZfsAddTestsBuild(buildDirectory: string,): Promise<void> {
  /**
   Every file the guest install pushes into the guest.
   */
  const files = zfsAddTestsBuildFiles({ buildDirectory, },);
  /**
   Whether each file stands in the host build folder.
   */
  const present = await Promise.all(files.map(async function isThere(file: ZfsAddTestsBuildFile,): Promise<boolean> {
    try {
      await access(file.localPath,);
      return true;
    }
    catch (caught: unknown) {
      if (!(Error.isError(caught,) && ('code' in caught)
        && (caught.code === 'ENOENT')))
        console.error(
          'zfs add tests: a file that may not be read counts as absent:',
          caught,
        );
      return false;
    }
  },),);
  for (const [index, file,] of files.entries()) {
    if (present[index] !== true) {
      throw new Error(
        `the add tests build in '${buildDirectory}' holds no '${file.localPath}', so there is no prebuilt test to run: run the 'zfs-add-build' step with --add-tests-build-dir '${buildDirectory}' first`,
      );
    }
  }
  /**
   The archive must hold bytes, because nextest refuses an empty archive and a build that wrote nothing must be named.
   */
  const archiveBytes = (await stat(join(
    buildDirectory,
    ZFS_ADD_TESTS_ARCHIVE_NAME,
  ),))
    .size;
  if (archiveBytes === 0)
    throw new Error(
      `the add tests archive '${join(
        buildDirectory,
        ZFS_ADD_TESTS_ARCHIVE_NAME,
      )}' is empty: run the 'zfs-add-build' step again with --add-tests-build-dir '${buildDirectory}'`,
    );
}

//endregion The host build folder

//region The host container build

/**
 The shell script the Ubuntu 24.04 container runs to produce the nextest archive.

 It installs the C toolchain the dependency build scripts need, then runs the same test selection the old guest build
 used: `--release --locked --features test-only-switches --lib --test native_binary`.
 The archive holds the `lib` and `native_binary` test binaries and the wrapper binary the native binary starts through
 `NEXTEST_BIN_EXE_`.

 @returns the script text passed to the container's `sh -ec`
 
 @example
 ```ts
 zfsAddTestsBuildContainerScript();
 ```
 */
export function zfsAddTestsBuildContainerScript(): string {
  return [
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    'apt-get update',
    'apt-get install --yes --no-install-recommends build-essential ca-certificates pkg-config',
    'mkdir --parents /add-tests-build/cargo-home /add-tests-build/cargo-target',
    'rm --force /add-tests-build/add-tests.tar.zst',
    'cargo nextest archive --release --locked --features test-only-switches --lib --test native_binary --archive-file /add-tests-build/add-tests.tar.zst --target-dir /add-tests-build/cargo-target',
  ].join('\n',);
}

/**
 The `podman run` arguments that build the wrapper and its add tests in the Ubuntu 24.04 container.

 @param buildDirectory - host build folder mounted writable at `/add-tests-build`
 
 @param repositoryRoot - repository checkout mounted read-only at `/source`
 
 @param rustSysroot - host Rust toolchain mounted read-only at `/opt/rust-toolchain`
 
 @param image - the container image whose glibc floor the binary links against

 @returns the arguments after `podman`
 
 @example
 ```ts
 zfsAddTestsBuildContainerArguments();
 ```
 */
export function zfsAddTestsBuildContainerArguments({
  buildDirectory,
  repositoryRoot,
  rustSysroot,
  image = ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,
}: {
  readonly buildDirectory: string;
  readonly repositoryRoot: string;
  readonly rustSysroot: string;
  readonly image?: string;
}): readonly string[] {
  return [
    'run',
    '--rm',
    '--cpus',
    ZFS_ADD_TESTS_BUILD_CPUS,
    '--memory',
    ZFS_ADD_TESTS_BUILD_MEMORY,
    '--pids-limit',
    ZFS_ADD_TESTS_BUILD_PIDS_LIMIT,
    // Both block-layer weight files, or neither on a machine whose control groups offer no disk weight.
    ...diskWeightArguments(),
    `--volume=${repositoryRoot}:/source:ro`,
    `--volume=${buildDirectory}:/add-tests-build`,
    `--volume=${rustSysroot}:/opt/rust-toolchain:ro`,
    '--env=PATH=/opt/rust-toolchain/bin:/add-tests-build:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin',
    '--env=CARGO_HOME=/add-tests-build/cargo-home',
    `--env=CARGO_BUILD_JOBS=${ZFS_ADD_TESTS_BUILD_JOBS}`,
    '--workdir=/source/package/git-policy/cli',
    image,
    'sh',
    '-ec',
    zfsAddTestsBuildContainerScript(),
  ];
}

//endregion The host container build

//region Installing the build in one guest

/**
 The guest shell script that reports the digest marker when a build is installed, and nothing otherwise.

 The caller compares the trimmed answer with the host archive's SHA-256 digest; an empty answer sends the install.

 @returns the script for the guest command
 
 @example
 ```ts
 zfsAddTestsGuestInstalledDigestScript();
 ```
 */
export function zfsAddTestsGuestInstalledDigestScript(): string {
  return `if test -f ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_DIGEST_NAME}; then cat ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_DIGEST_NAME}; fi`;
}

/**
 The guest shell lines that install every pushed file where the nextest invocation reads it, verify the archive's
 digest, and publish the marker last.

 @param pushedFolder - the folder inside the guest that holds the files the backend pushed
 
 @param digest - the host archive's SHA-256 hex digest
 
 @param guestFolder - guest folder that holds the installed build

 @returns the shell lines for the guest script
 
 @example
 ```ts
 zfsAddTestsGuestInstallLines();
 ```
 */
export function zfsAddTestsGuestInstallLines({
  pushedFolder,
  digest,
  guestFolder = ZFS_ADD_TESTS_GUEST_FOLDER,
}: {
  readonly pushedFolder: string;
  readonly digest: string;
  readonly guestFolder?: string;
}): readonly string[] {
  /**
   Every pushed file's shared name and installed guest path.
   */
  const files = zfsAddTestsBuildFiles({
    buildDirectory: '',
    guestFolder,
  },);
  return [
    'set -eu',
    `test -f ${pushedFolder}/${ZFS_ADD_TESTS_ARCHIVE_NAME}`,
    `mkdir --parents ${guestFolder} ${guestFolder}/${ZFS_ADD_TESTS_WORKSPACE_NAME}/.config ${ZFS_ADD_TESTS_EXTRACT_FOLDER}`,
    ...files.map(function copyOne(file: ZfsAddTestsBuildFile,): string {
      return `cp ${pushedFolder}/${file.sharedName} ${file.guestPath}`;
    },),
    `chmod 0755 ${guestFolder}/${ZFS_ADD_TESTS_NEXTEST_NAME}`,
    `chmod --recursive a+rX ${guestFolder}`,
    `printf '%s  %s\\n' '${digest}' ${guestFolder}/${ZFS_ADD_TESTS_ARCHIVE_NAME} | sha256sum --check --strict -`,
    `printf '%s\\n' '${digest}' > ${guestFolder}/${ZFS_ADD_TESTS_DIGEST_NAME}`,
    // The power-cut arms cut the guest's power seconds after this install and after the build of the ZFS modules.
    // Without this the kernel's modules are still in memory only, and the next boot finds an spl.ko it cannot load.
    'sync',
  ];
}

//endregion Installing the build in one guest

//region Running one archived test set

/**
 The nextest invocation that runs the archived test program in the guest without cargo or rustc.

 @param filterset - the nextest filterset selecting the tests, or `undefined` to apply none at the call site

 @returns the shell command from the installed `cargo-nextest` onward

 @example
 ```ts
 zfsAddTestsNextestRunCommand({ filterset: 'test(zfs_add_guest::)' });
 ```
 */
export function zfsAddTestsNextestRunCommand({
  filterset,
}: {
  readonly filterset?: string;
} = {},): string {
  /**
   The archive, remapped workspace and persistent extraction folder the direct runner reads.
   */
  const archiveOptions = `nextest run --archive-file ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_ARCHIVE_NAME} --workspace-remap ${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_WORKSPACE_NAME} --extract-to ${ZFS_ADD_TESTS_EXTRACT_FOLDER} --extract-overwrite --no-capture --run-ignored all --color never`;
  return (filterset === undefined)
    ? `${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_NEXTEST_NAME} ${archiveOptions}`
    : `${ZFS_ADD_TESTS_GUEST_FOLDER}/${ZFS_ADD_TESTS_NEXTEST_NAME} ${archiveOptions} --filterset "${filterset}"`;
}

//endregion Running one archived test set
