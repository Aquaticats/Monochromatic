// The claims about the build step run through the stand-in container.
//
// What:
//  runs the recipe's `zfs-add-build` step against the stand-in `podman`, `rustc` and `cargo-nextest`,
//  and checks the archive, the copied files and the archive digest it leaves in the build folder.

import {
  access,
  mkdir,
  readdir,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  sha256OfFile,
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,
  ZFS_ADD_TESTS_NEXTEST_NAME,
  ZFS_ADD_TESTS_WORKSPACE_NAME,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import {
  host,
  hostCapture,
} from './host-commands.ts';
import { runTheGuestRecipe, } from './running-the-create-step.ts';
import {
  BUILD_DIRECTORY,
  FAKE_RUST_SYSROOT,
  loggedCalls,
  PODMAN_CALLS,
  STAND_IN_PROGRAMS,
  WORK,
} from './the-zfs-add-tests-build-check-stands.ts';
import { hold, } from './the-claims-a-check-holds.ts';

//region Constants

/**
 The execute bits of a file mode, any of which makes the runner executable.
 */
const EXECUTABLE_MODE_BITS = 0o111;

/**
 The name of the file a command writes as its last act after its bound asked it to end.
 */
const LAST_ACT_FILE_NAME = 'the-last-act-of-a-command-past-its-bound';

/**
 Milliseconds the grandchild-pipe probe allows before it counts as ended at its bound.
 */
const GRANDCHILD_PROBE_ALLOWED_MS = 1_000;

/**
 How many hexadecimal digits a SHA-256 digest holds.
 */
const SHA256_HEX_DIGITS = 64;

/**
 The lowercase hexadecimal digits a digest can hold.
 */
const LOWERCASE_HEX_DIGITS = '0123456789abcdef';

//endregion Constants

//region Helpers

/**
 Whether a path is there.

 @param path - the path to look at

 @returns whether an entry holds that path

 @example
 ```ts
 await pathIsThere('/a/build/cargo-nextest'); // true
 ```
 */
async function pathIsThere(path: string,): Promise<boolean> {
  try {
    await access(path,);
    return true;
  }
  catch (caught) {
    if (Error.isError(caught,)
      && ('code' in caught)
      && (caught.code === 'ENOENT'))
      return false;
    throw caught;
  }
}

/**
 Whether a text holds only lowercase hexadecimal digits.

 @param text - the text to check

 @returns whether every character is one of `0` to `9` or `a` to `f`

 @example
 ```ts
 isLowercaseHex('0a9f'); // true
 ```
 */
function isLowercaseHex(text: string,): boolean {
  for (const character of text) {
    if (!LOWERCASE_HEX_DIGITS.includes(character,))
      return false;
  }
  return true;
}

//endregion Helpers

//region The claims

/**
 Whether the archive the build wrote has a SHA-256 digest that is a lowercase 64-digit hex string.

 @returns whether the digest has the expected length and only lowercase hex digits

 @example
 ```ts
 checksDigest(); // true
 ```
 */
async function checksDigest(): Promise<boolean> {
  /**
   The SHA-256 digest of the archive the build wrote.
   */
  const digest = await sha256OfFile(join(
    BUILD_DIRECTORY,
    ZFS_ADD_TESTS_ARCHIVE_NAME,
  ),);
  return (digest.length === SHA256_HEX_DIGITS) && isLowercaseHex(digest,);
}

/**
 Hold the claims about the build step run through the stand-in container.

 @throws Error when the step's files or digest no longer hold what the check claims

 @example
 ```ts
 await holdTheBuildStepClaims();
 ```
 */
export async function holdTheBuildStepClaims(): Promise<void> {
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
    extraArguments: [
      '--add-tests-build-dir',
      BUILD_DIRECTORY,
    ],
    standInPrograms: STAND_IN_PROGRAMS,
  },);
  /**
   Whether the build step left the nextest archive in the build folder.
   */
  const archiveIsThere = await pathIsThere(join(
    BUILD_DIRECTORY,
    ZFS_ADD_TESTS_ARCHIVE_NAME,
  ),);
  hold({
    claim: `the build step succeeds and writes its archive through podman (said: ${buildRun.said})`,
    holds: (buildRun.said === '') && archiveIsThere,
  },);
  /**
   The calls the stand-in podman logged.
   */
  const podmanCalls = await loggedCalls(PODMAN_CALLS,);
  /**
   Every podman call as one text, which the claims read.
   */
  const containerCall = podmanCalls.join('\n',);
  hold({
    claim: 'the build step asks podman for the Ubuntu 24.04 container with the archive command',
    holds: containerCall.includes(ZFS_ADD_TESTS_BUILD_CONTAINER_IMAGE,)
      && containerCall.includes('cargo nextest archive --release --locked --features test-only-switches --lib --test native_binary --archive-file /add-tests-build/add-tests.tar.zst',),
  },);
  /**
   Whether the nextest runner, the remapped workspace manifest and the nextest config are in the build folder.
   */
  const buildFilesAreThere = (await Promise.all([
    pathIsThere(join(
      BUILD_DIRECTORY,
      ZFS_ADD_TESTS_NEXTEST_NAME,
    ),),
    pathIsThere(join(
      BUILD_DIRECTORY,
      ZFS_ADD_TESTS_WORKSPACE_NAME,
      'Cargo.toml',
    ),),
    pathIsThere(join(
      BUILD_DIRECTORY,
      ZFS_ADD_TESTS_WORKSPACE_NAME,
      '.config',
      'nextest.toml',
    ),),
  ]))
    .every(function isThere(present: boolean,): boolean {
      return present;
    },);
  /**
   The file metadata of the nextest runner in the build folder.
   */
  const nextestStat = await stat(join(
    BUILD_DIRECTORY,
    ZFS_ADD_TESTS_NEXTEST_NAME,
  ),);
  /**
   Whether the nextest runner carries any execute bit.
   */
  const nextestIsExecutable = (nextestStat.mode & EXECUTABLE_MODE_BITS) !== 0;
  hold({
    claim: 'the build step copies the nextest runner and the remapped workspace manifest and config into the build folder',
    holds: buildFilesAreThere && nextestIsExecutable,
  },);
  hold({
    claim: 'the archive digest is a 64-digit hex string of the archive bytes',
    holds: await checksDigest(),
  },);
  hold({
    claim: 'the build step makes no guest call, because its subject is the host container',
    holds: buildRun.calls
      .length
      === 0,
  },);
  /**
   When the grandchild-pipe probe began, in milliseconds since the epoch.
   */
  const probeStarted = Date.now();
  /**
   What the captured command threw.
   */
  const probe = { error: '', };
  try {
    await hostCapture({
      options: { logDir: WORK, },
      command: 'sh',
      args: [
        '-c',
        'sleep 2 &',
      ],
      log: 'grandchild-pipe.log',
      timeoutMs: 100,
    },);
  }
  catch (caught: unknown) {
    probe.error = String(caught,);
  }
  hold({
    claim: 'a child that leaves a sleeping grandchild on its pipe ends at the bound',
    holds: probe.error
      .includes('spawn sh ETIMEDOUT',)
      && ((Date.now() - probeStarted) < GRANDCHILD_PROBE_ALLOWED_MS),
  },);
  /**
   The file a command writes as its last act after its bound asked it to end.
   */
  const lastAct = join(
    WORK,
    LAST_ACT_FILE_NAME,
  );
  /**
   What the command past its bound was reported with.
   */
  const pastItsBound = { error: '', };
  try {
    await host({
      options: { logDir: WORK, },
      command: 'sh',
      args: [
        '-c',
        `trap 'kill $!; sleep 0.3; : > "$0"; exit 0' TERM; sleep 5 & wait`,
        lastAct,
      ],
      log: 'past-its-bound.log',
      timeoutMs: 100,
    },);
  }
  catch (caught: unknown) {
    pastItsBound.error = String(caught,);
  }
  hold({
    claim: 'a command past its bound is answered for only after it has ended, so nothing it still does comes later',
    holds: pastItsBound.error
      .includes('spawn sh ETIMEDOUT',)
      && (await readdir(WORK,)).includes(LAST_ACT_FILE_NAME,),
  },);
}

//endregion The claims
