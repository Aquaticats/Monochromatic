/**
 The library test binary the forced act's two guest arms start, built in a container on this host at the crate's own
 path and handed to the guest as one pushed archive.

 What:
  Start the container the round of 2026-11-29 measured (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-forced-act/README.md`,
  "What would have to be kept" under `outside-standing`) at the crate's own path,
  build the library's test target with `cargo zigbuild` against the guest's glibc floor,
  read the executable `cargo` reported,
  pack it,
  and push the pack into the guest's shared folder.
 Why:
  `cargo nextest run` inside the guest compiles whatever the round pushed before it runs it,
  so an arm started that way can never be the binary the round built outside the guest (issue 6733).
  The page above reported that the route would have to keep "a helper of the package's that starts the container at the
  driver's crate path and packs the executable `cargo` reported, which does not exist on `main` or on any branch";
  this is that helper.
 Where the binary stands:
  the arm starts {@link LIBTEST_BINARY_IN_THE_GUEST}, which the scripts of `forced-act-guest-arm-scripts.ts` unpack from
  {@link LIBTEST_ARCHIVE_IN_THE_GUEST} into {@link LIBTEST_FOLDER_IN_THE_GUEST}.
 What it does not do:
  it builds no image. The image is built once, from {@link LIBTEST_IMAGE_CONTAINERFILE}, and its tools are the driver's;
  a run that finds no such tag refuses and names the command that makes it, rather than spending a round's minutes on a
  build whose inputs moved.
 */

import {
  appendFile,
  copyFile,
  mkdir,
  readFile,
  rm,
  stat,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import {
  type ContainerLimits,
  runLimitArguments,
} from '../bin/container-limits.ts';
import {
  FOLDER_MODE,
  HOST_COMMAND_TIMEOUT_MS,
} from '../bin/mvm-guest-bounds.ts';
import { GuestDriverError, } from '../bin/mvm-guest-error.ts';
import { guestBackend, } from '../bin/mvm-guest-backend.ts';
import {
  host,
} from '../bin/mvm-guest-host-command.ts';
import { ensureTheGuestSharedFolder, } from '../bin/mvm-guest-shared-folder.ts';
import {
  statusOf,
} from '../bin/mvm-guest-step-command.ts';
import { copyWrapperSnapshot, } from '../bin/native-wrapper-snapshot.ts';
import type { GuestFacts, } from '../bin/mvm-guest-guest-facts.ts';

//region The image, the folder, and the binary the arms start

/**
 The image the container builds in: CachyOS with `zig` and `cargo-zigbuild`, and the Rust release this crate builds
 with, as the round of 2026-11-29 built it and named it.
 */
export const LIBTEST_IMAGE: string = 'localhost/guest-build-measurement-cachyos-zigbuild:2026-11-29';

/**
 The Containerfile that makes {@link LIBTEST_IMAGE}, beside this file: the image's own build history, written out, so a
 host that holds no such tag can make one rather than borrow an untraceable image.
 */
export const LIBTEST_IMAGE_CONTAINERFILE: string = join(
  import.meta.dirname,
  'forced-act-guest-libtest-image.Containerfile',
);

/**
 The guest folder the pushed archive is unpacked into, and the only folder either arm unpacks into.
 */
export const LIBTEST_FOLDER_IN_THE_GUEST: string = '/root/forced-act-libtest';

/**
 The guest path of the pushed binary, which both arms start.
 */
export const LIBTEST_BINARY_IN_THE_GUEST: string = '/root/forced-act-libtest/git-policy-cli-libtest';

/**
 The archive's own name, which the push and the guest's unpack both spell.
 */
export const LIBTEST_ARCHIVE_NAME: string = 'forced-act-libtest.tar.gz';

/**
 The guest path the pushed archive lands at: `/mnt/shared` is the folder every backend gives a guest
 (`GuestBackend.guestSharedFolder`), and the name is {@link LIBTEST_ARCHIVE_NAME}.
 */
export const LIBTEST_ARCHIVE_IN_THE_GUEST: string = '/mnt/shared/forced-act-libtest.tar.gz';

/**
 Where the container finds the crate: the guest's own folder for it, so the paths this binary takes at compile time are
 the paths its arm runs at.
 */
const CONTAINER_SOURCE_ROOT = '/opt/forced-act';

/**
 What every path `cargo` reports inside the container opens with, which this module translates to the folder the
 container's own mount was taken from.
 */
const CONTAINER_SOURCE_ROOT_PREFIX = `${CONTAINER_SOURCE_ROOT}/`;

/**
 The crate's own path below {@link CONTAINER_SOURCE_ROOT}, which is where `cargo` runs in the container.
 */
const CONTAINER_CRATE_PATH = 'package/git-policy/cli';

/**
 The glibc floor the binary is built against: the release on the catalogue's `Ubuntu 24.04` image the guest boots
 (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-forced-act/README.md`,
 "The four facts of each guest").
 */
const GUEST_GLIBC_FLOOR = '2.39';

/**
 The triple `cargo zigbuild` is given, whose own suffix asks zig for that floor.
 */
const LIBTEST_TARGET = `x86_64-unknown-linux-gnu.${GUEST_GLIBC_FLOOR}`;

/**
 The container's own bounds, the ones the measured round ran its build under: four CPUs, ten gigabytes, which its build
 took whole, and the process cap and the lowest disk weight every container of this package takes
 (`doc/planning/mvm-guest-memory-held-for-a-rounds-life-evidence/measured-2026-11-29-driver-forced-act/README.md`,
 "The commands as run").
 */
const LIBTEST_CONTAINER_LIMITS: ContainerLimits = {
  memory: '10g',
  cpus: 4,
  pidsLimit: 4_096,
};

/**
 Milliseconds the container's build may take.

 Measured, in a container of these bounds: 415 s, 434 s and 458 s in the three builds of the round of 2026-11-29, and
 the crate's own library test target is 92,764,376 bytes of that build. A host under another round's load was timed at
 96.3 on `/proc/loadavg` while one of them ran, so this bound is four times the longest of them: a stop for a build that
 hangs, not a deadline an honest one meets.
 */
const LIBTEST_BUILD_TIMEOUT_MS = 1_800_000;

/**
 The log the container's own output lands in, which this module reads the executable out of and appends its answer to.
 */
const BUILD_LOG = 'host-libtest-build.log';

//endregion The image, the folder, and the binary the arms start

//region Reading the artefact `cargo` reported

/**
 What the reading wants out of `cargo`'s own messages: one target's path, and nothing else.
 */
type TheBuiltTarget = {
  /**
   The path the built target stands at, which `cargo` reports for a target a program can start.
   */
  readonly executable: string;
};

/**
 What:
  Whether one message `cargo` wrote is the library's own test target, built and given a path to start.
 Why:
  `cargo` writes one JSON line per artifact and a run of progress lines between them,
  and the library's test target is the one artifact whose own kind is `lib`:
  the crate's two integration test targets are kinds `test`,
  and their paths would run tests that are not this arm.
 Narrowed by `in`:
  the message arrives as parsed JSON,
  so every field is read by its own name and checked before it is used,
  and a message of another shape leaves the reading with nothing rather than with a guess.

 @param value - one parsed line `cargo` wrote

 @returns true for the artifact this module packs

 @example
 ```ts
 isTheLibraryTestArtifact({ reason: 'compiler-artifact', executable: '/x/git_policy_cli-1', target: { kind: ['lib'] } }); // true
 ```
 */
function isTheLibraryTestArtifact(value: unknown,): value is TheBuiltTarget {
  if ((typeof value) !== 'object')
    return false;
  if (value === null)
    return false;
  if (!('reason' in value))
    return false;
  if (value.reason !== 'compiler-artifact')
    return false;
  if (!('executable' in value))
    return false;
  if ((typeof value.executable) !== 'string')
    return false;
  if (!('target' in value))
    return false;
  /**
   The message's own target, which holds the kind read next.
   */
  const target: unknown = value.target;
  if ((typeof target) !== 'object')
    return false;
  if (target === null)
    return false;
  if (!('kind' in target))
    return false;
  /**
   The target's own kinds, one of which is `lib` for the library and `test` for an integration test.
   */
  const kind: unknown = target.kind;
  if (!Array.isArray(kind))
    return false;
  return kind
    .includes('lib',);
}

/**
 What the artifact line opens with: `cargo` writes one compact JSON object per line, and only an artifact's own reason
 stands first in the ones this reading parses.

 Those lines are parsed rather than every line that begins with a brace, so a progress line that happens to open with one
 is a line the reading passes over instead of a parse error.
 */
const THE_ARTIFACT_LINE_OPENS = '{"reason":"compiler-artifact"';

/**
 The executable `cargo` reported for the library's test target.

 @param buildLog - the container build's whole output, both streams

 @returns the path `cargo` gave, as the container holds it

 @throws GuestDriverError when the log holds no such artifact, or holds a line this reading cannot parse

 @example
 ```ts
 const built = executableOf({ buildLog: await readFile('/logs/host-libtest-build.log', 'utf8') });
 ```
 */
function executableOf({ buildLog, }: { readonly buildLog: string; },): string {
  /**
   Every artifact of the log that is the library's test target, in the order `cargo` wrote them.
   */
  const artifacts: readonly TheBuiltTarget[] = buildLog
    .split('\n',)
    .filter(function isAnArtifactLine(line: string,): boolean {
      return line
        .startsWith(THE_ARTIFACT_LINE_OPENS,);
    },)
    .map(function parsed(line: string,): unknown {
      try {
        return JSON.parse(line,) as unknown;
      }
      catch (error) {
        // A line this reading cannot parse is a line its own reading of `cargo` is wrong about, so it is refused with the
        // line in the sentence rather than passed over as a message of another kind.
        throw new GuestDriverError(
          `cargo wrote an artifact line this reading cannot parse: ${line}`,
          { cause: error, },
        );
      }
    },)
    .filter(isTheLibraryTestArtifact,);
  /**
   The last one, which is the path a rebuild reported: a second build of one target writes the same path.
   */
  const [found] = artifacts
    .slice(-1,);
  if (found === undefined) {
    throw new GuestDriverError(
      `the container's build reported no executable for the library's test target, so there is no binary for the arm to start; the whole of its output is in ${BUILD_LOG}`,
    );
  }
  return found.executable;
}

//endregion Reading the artefact `cargo` reported

//region The steps

/**
 Refuse a run whose host holds no {@link LIBTEST_IMAGE}, and name the one command that makes it.

 The image is built once and its tools are the driver's, so a run never builds one: a build here would spend a round's
 half hour on an input that moves with the distribution.

 @param chosen - the run's guest and log folder

 @throws GuestDriverError when the image is absent, naming the Containerfile and the `podman build` that makes it
 */
async function refuseUnlessTheImageStands({ chosen, }: { readonly chosen: GuestFacts; },): Promise<void> {
  /**
   What `podman` answered when asked whether the tag stands: zero when it does, and one when it does not.
   */
  const stands: number = await statusOf({
    command: 'podman',
    args: [
      'image',
      'exists',
      LIBTEST_IMAGE,
    ],
    timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
  },);
  if (stands === 0)
    return;
  throw new GuestDriverError(
    `the image ${LIBTEST_IMAGE} does not stand on this host, so no container can build the forced act's arm; build it once as that tag from ${basename(
      LIBTEST_IMAGE_CONTAINERFILE,
    )}, whose own first lines carry the command that does, and run this step again (the log of the run that found it absent is in ${chosen.logDir})`,
  );
}

/**
 Copy this checkout's crate sources into the folder the container mounts, over whatever an earlier run left there.

 @param context - the folder the container's source mount is taken from

 @throws GuestDriverError when a copy failed
 */
async function makeTheBuildContext({ context, }: { readonly context: string; },): Promise<void> {
  await rm(
    context,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    context,
    {
      recursive: true,
      mode: FOLDER_MODE,
    },
  );
  await copyWrapperSnapshot({ context, },);
}

/**
 Build the library's test target in {@link LIBTEST_IMAGE} at the crate's own path, and answer the executable's path.

 @param chosen - the run's guest and log folder

 @param context - the folder the container's source mount is taken from

 @returns the executable `cargo` reported, as the container holds it

 @throws GuestDriverError when the container refused, or when its output reports no such executable
 */
async function buildInTheContainer({
  chosen,
  context,
}: {
  readonly chosen: GuestFacts;
  readonly context: string;
},): Promise<string> {
  await host({
    chosen,
    command: 'podman',
    args: [
      'run',
      '--rm',
      ...runLimitArguments({
        limits: LIBTEST_CONTAINER_LIMITS,
        withPidsLimit: true,
      },),
      // The crate's own path, so a path this binary carries at compile time is the path its arm runs at.
      `--volume=${context}:${CONTAINER_SOURCE_ROOT}:rw`,
      `--workdir=${CONTAINER_SOURCE_ROOT}/${CONTAINER_CRATE_PATH}`,
      LIBTEST_IMAGE,
      // `cargo zigbuild` is `cargo build` with zig's linker, and it refuses `--no-run`, so the library's test target is
      // built by the words that select test targets; the crate's two integration test targets come with it.
      'cargo',
      'zigbuild',
      '--release',
      '--locked',
      '--lib',
      '--tests',
      `--target=${LIBTEST_TARGET}`,
      '--message-format=json',
    ],
    log: BUILD_LOG,
    timeoutMilliseconds: LIBTEST_BUILD_TIMEOUT_MS,
  },);
  return executableOf({
    buildLog: await readFile(
      join(
        chosen.logDir,
        BUILD_LOG,
      ),
      'utf8',
    ),
  },);
}

/**
 Pack one executable as {@link LIBTEST_ARCHIVE_NAME}, under the name {@link LIBTEST_BINARY_IN_THE_GUEST} ends with.

 @param chosen - the run's guest and log folder

 @param executable - the path `cargo` reported, inside the folder the container mounted

 @returns the archive's path on this host

 @throws GuestDriverError when the copy or the packing refused
 */
async function packTheBinary({
  chosen,
  context,
  executable,
}: {
  readonly chosen: GuestFacts;
  readonly context: string;
  readonly executable: string;
},): Promise<string> {
  if (!executable
    .startsWith(CONTAINER_SOURCE_ROOT_PREFIX,)) {
    throw new GuestDriverError(
      `cargo reported the library's test target at ${executable}, which is not under the folder the container mounted (${CONTAINER_SOURCE_ROOT}), so this reading cannot say which file on this host holds it`,
    );
  }
  /**
   The executable's own path on this host: the container's mount is this run's snapshot folder, so what stands below the
   mount's path stands below that folder here.
   */
  const onThisHost = join(
    context,
    executable
      .slice(CONTAINER_SOURCE_ROOT_PREFIX.length,),
  );
  /**
   The folder the archive is made from, holding the binary under the name the guest starts it by.
   */
  const staging = join(
    chosen.logDir,
    'libtest',
  );
  await rm(
    staging,
    {
      recursive: true,
      force: true,
    },
  );
  await mkdir(
    staging,
    {
      recursive: true,
      mode: FOLDER_MODE,
    },
  );
  /**
   The binary's own name in the guest, which is the last part of the path the arm starts.
   */
  const nameInTheGuest = basename(
    LIBTEST_BINARY_IN_THE_GUEST,
  );
  await copyFile(
    onThisHost,
    join(
      staging,
      nameInTheGuest,
    ),
  );
  /**
   The archive's path on this host.
   */
  const archive = join(
    chosen.logDir,
    LIBTEST_ARCHIVE_NAME,
  );
  await host({
    chosen,
    command: 'tar',
    args: [
      '--create',
      '--gzip',
      '--file',
      archive,
      '--directory',
      staging,
      '.',
    ],
    log: 'host-libtest-pack.log',
  },);
  return archive;
}

/**
 Push one archive into the guest's shared folder, where the arm's own script unpacks it.

 @param chosen - the run's guest and log folder

 @param archive - the archive's path on this host

 @throws GuestDriverError when the push refused
 */
async function pushTheArchive({
  chosen,
  archive,
}: {
  readonly chosen: GuestFacts;
  readonly archive: string;
},): Promise<void> {
  /**
   The backend this run drives, which decides where `mvm push` puts the archive.
   */
  const backend = guestBackend();
  // A backend that mounts no share has no folder for the archive to land in until this makes one.
  await ensureTheGuestSharedFolder({ chosen, },);
  await host({
    chosen,
    command: 'mvm',
    args: [
      ...backend.mvmArgumentWords,
      'push',
      chosen.name,
      archive,
      backend.pushDestinationOf(LIBTEST_ARCHIVE_NAME,),
    ],
    log: 'guest-push-libtest.log',
  },);
}

/**
 What:
  Build the library's test binary in the container and pack it,
  so a step of its own can run beside the guest's create and preparation.
 Why:
  The machine bills by the second,
  and the round of 2026-11-29 measured the container's build as wholly hidden behind the create and the preparation,
  which is only true when the build is started before the guest exists.

 @param chosen - the run's guest and log folder

 @returns the archive's path on this host, which {@link pushTheLibtestBinary} pushes

 @throws GuestDriverError from any step that refused

 @example
 ```ts
 const archive = await buildTheLibtestBinary({ chosen: { name: 'forced-act', logDir: '/logs' } });
 ```
 */
export async function buildTheLibtestBinary({ chosen, }: { readonly chosen: GuestFacts; },): Promise<string> {
  await refuseUnlessTheImageStands({ chosen, },);
  /**
   The folder the container's source mount is taken from, inside this run's own log folder.
   */
  const context = join(
    chosen.logDir,
    'snapshot',
  );
  await makeTheBuildContext({ context, },);
  /**
   The executable `cargo` reported.
   */
  const executable = await buildInTheContainer({
    chosen,
    context,
  },);
  /**
   The archive this run pushes.
   */
  const archive = await packTheBinary({
    chosen,
    context,
    executable,
  },);
  await appendFile(
    join(
      chosen.logDir,
      BUILD_LOG,
    ),
    [
      `libtest-image ${LIBTEST_IMAGE}`,
      `libtest-executable ${executable}`,
      `libtest-executable-on-this-host ${join(
        context,
        executable
          .slice(CONTAINER_SOURCE_ROOT_PREFIX.length,),
      )}`,
      `libtest-archive-bytes ${String(
        (await stat(archive,)).size,
      )}`,
      `libtest-guest-path ${LIBTEST_BINARY_IN_THE_GUEST}`,
      '',
    ].join('\n',),
  );
  return archive;
}

/**
 What:
  Push the archive a build left in this run's log folder into the guest,
  where each arm's own script unpacks it.
 Why:
  A step of its own,
  so the build can run before the machine exists and the push is the only part of the route the machine's billed window
  carries.
 Refuses rather than building:
  a run that names no built archive has not run the build step,
  and building here would put a compile inside the machine's window without saying so.

 @param chosen - the run's guest and log folder

 @throws GuestDriverError when this run holds no archive, naming the build step

 @example
 ```ts
 await pushTheLibtestBinary({ chosen: { name: 'forced-act', logDir: '/logs' } });
 ```
 */
export async function pushTheLibtestBinary({ chosen, }: { readonly chosen: GuestFacts; },): Promise<void> {
  /**
   The archive a build of this run packed.
   */
  const archive = join(
    chosen.logDir,
    LIBTEST_ARCHIVE_NAME,
  );
  try {
    await stat(archive,);
  }
  catch (error) {
    // A run that never ran the build step holds no archive, and that is the refusal named here; a read that failed for
    // another reason is the error it was, thrown on unchanged.
    /**
     Whether the read failed because the file is not there, which a run that skipped the build step has not made.
     */
    const absent: boolean = Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT');
    if (absent) {
      throw new GuestDriverError(
        `this run holds no ${LIBTEST_ARCHIVE_NAME} in ${chosen.logDir}, so there is no binary to push: run the driver's 'build' step first, which builds it in ${LIBTEST_IMAGE} and packs it there`,
        { cause: error, },
      );
    }
    throw error;
  }
  await pushTheArchive({
    chosen,
    archive,
  },);
}

//endregion The steps
