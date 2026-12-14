/**
 Tests for reading the build arguments of a locked tool from a `chromapm.lock.json`, and from the `toolchain.lock.json`
 an install older than the rename left.
 Lock files are written into disposable directories, so no test reads the repository's own lock.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  LOCK_FILE_NAMES,
  LockedToolBuildArgumentsError,
  lockedToolBuildArgumentsFromText,
  readLockedToolBuildArguments,
  ZIG_LOCK_PLATFORM_BY_HOST_ARCHITECTURE,
} from '../dist/final/node/index.mjs';

/**
 Host architecture whose lock platform carries the fixture archive.
 */
const FIXTURE_HOST_ARCHITECTURE = 'x64';

/**
 Host architecture the lock maps to a platform, though the fixture holds no archive for it.
 */
const FIXTURE_HOST_ARCHITECTURE_WITHOUT_ARCHIVE = 'arm64';

/**
 Host architecture the lock maps to no platform at all.
 */
const FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM = 'riscv64';

/**
 Lock platform the fixture archives are filed under.
 */
const FIXTURE_PLATFORM = ZIG_LOCK_PLATFORM_BY_HOST_ARCHITECTURE[FIXTURE_HOST_ARCHITECTURE];

/**
 Archive address the fixture lock records for Zig.
 */
const FIXTURE_ZIG_URL = 'https://example.invalid/zig-fixture.tar.xz';

/**
 Archive checksum the fixture lock records for Zig.
 */
const FIXTURE_ZIG_SHA256 = 'fixture-sha256';

/**
 Version the fixture lock records for `cargo-about`.
 */
const FIXTURE_CARGO_ABOUT_VERSION = '1.2.3';

/**
 Version the fixture lock records for `cargo-about` under the file name an install older than the rename left, so a
 read of the two names can say which one answered.
 */
const FIXTURE_OLDER_CARGO_ABOUT_VERSION = '0.0.1';

/**
 Lock text with a Zig archive for one platform and a `cargo-about` version.
 */
const FIXTURE_LOCK = JSON.stringify({
  tools: {
    'zig': {
      version: '9.9.9',
      artifacts: { [FIXTURE_PLATFORM]: { url: FIXTURE_ZIG_URL, sha256: FIXTURE_ZIG_SHA256, }, },
    },
    'cargo:cargo-about': { version: FIXTURE_CARGO_ABOUT_VERSION, artifacts: {}, },
  },
},);

/**
 The same lock under the older file name, with another `cargo-about` version.
 */
const FIXTURE_OLDER_LOCK = JSON.stringify({
  tools: {
    'cargo:cargo-about': { version: FIXTURE_OLDER_CARGO_ABOUT_VERSION, artifacts: {}, },
  },
},);

/**
 Creates a disposable directory that is removed when the `await using` binding ends.

 @returns the directory path and its disposer
 */
async function createScratchDirectory(): Promise<{ readonly path: string; [Symbol.asyncDispose]: () => Promise<void>; }> {
  /**
   Disposable directory under the repository's scratch root.
   */
  const path = await mkdtemp(join(scratchRoot(), 'locked-tool-build-arguments-',),);
  return {
    path,
    [Symbol.asyncDispose]: async function cleanup() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

await describe({
  name: 'locked tool build arguments',
  children: [
    describe({
      name: lockedToolBuildArgumentsFromText.name,
      children: [
        it({
          name: 'returns the archive address and checksum of the platform for zig',
          fn: async () => {
            expect(lockedToolBuildArgumentsFromText({
              lockText: FIXTURE_LOCK,
              tool: 'zig',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE,
            },),).toEqual([`ZIG_ARCHIVE_URL=${FIXTURE_ZIG_URL}`, `ZIG_ARCHIVE_SHA256=${FIXTURE_ZIG_SHA256}`,],);
          },
        },),
        it({
          name: 'returns only the version for cargo-about, whatever the host architecture',
          fn: async () => {
            expect(lockedToolBuildArgumentsFromText({
              lockText: FIXTURE_LOCK,
              tool: 'cargo-about',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM,
            },),).toEqual([`CARGO_ABOUT_VERSION=${FIXTURE_CARGO_ABOUT_VERSION}`,],);
          },
        },),
        it({
          name: 'rejects text that is not JSON',
          fn: async () => {
            expect(() =>
              lockedToolBuildArgumentsFromText({
                lockText: '{',
                tool: 'zig',
                hostArchitecture: FIXTURE_HOST_ARCHITECTURE,
              },)
            ).toThrow(LockedToolBuildArgumentsError,);
          },
        },),
        it({
          name: 'rejects a zig lock without an archive for the platform, for an architecture the lock has no platform for, and with an empty checksum',
          fn: async () => {
            expect(() =>
              lockedToolBuildArgumentsFromText({
                lockText: FIXTURE_LOCK,
                tool: 'zig',
                hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_ARCHIVE,
              },)
            ).toThrow(LockedToolBuildArgumentsError,);
            expect(() =>
              lockedToolBuildArgumentsFromText({
                lockText: FIXTURE_LOCK,
                tool: 'zig',
                hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM,
              },)
            ).toThrow(LockedToolBuildArgumentsError,);
            expect(() =>
              lockedToolBuildArgumentsFromText({
                lockText: JSON.stringify({
                  tools: { zig: { artifacts: { [FIXTURE_PLATFORM]: { url: FIXTURE_ZIG_URL, sha256: '', }, }, }, },
                },),
                tool: 'zig',
                hostArchitecture: FIXTURE_HOST_ARCHITECTURE,
              },)
            ).toThrow(LockedToolBuildArgumentsError,);
          },
        },),
        it({
          name: 'rejects a cargo-about lock without a row, with an empty version, and with a null document',
          fn: async () => {
            for (const lockText of ['{"tools":{}}', '{"tools":{"cargo:cargo-about":{"version":""}}}', 'null',]) {
              expect(() =>
                lockedToolBuildArgumentsFromText({
                  lockText,
                  tool: 'cargo-about',
                  hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM,
                },)
              ).toThrow(LockedToolBuildArgumentsError,);
            }
          },
        },),
      ],
    },),
    describe({
      name: readLockedToolBuildArguments.name,
      children: [
        it({
          name: 'finds the lock under the current file name in an ancestor directory',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[0],), FIXTURE_LOCK,);
            /**
             Directory two levels below the lock.
             */
            const nested = join(directory.path, 'one', 'two',);
            await mkdir(nested, { recursive: true, },);
            expect(await readLockedToolBuildArguments({
              startDirectory: nested,
              tool: 'cargo-about',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM,
            },),).toEqual([`CARGO_ABOUT_VERSION=${FIXTURE_CARGO_ABOUT_VERSION}`,],);
          },
        },),
        it({
          name: 'finds the lock under the file name an install older than the rename left',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[1],), FIXTURE_LOCK,);
            expect(await readLockedToolBuildArguments({
              startDirectory: directory.path,
              tool: 'zig',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE,
            },),).toEqual([`ZIG_ARCHIVE_URL=${FIXTURE_ZIG_URL}`, `ZIG_ARCHIVE_SHA256=${FIXTURE_ZIG_SHA256}`,],);
          },
        },),
        it({
          name: 'answers from the current file name when a directory holds both names',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[0],), FIXTURE_LOCK,);
            await writeFile(join(directory.path, LOCK_FILE_NAMES[1],), FIXTURE_OLDER_LOCK,);
            expect(await readLockedToolBuildArguments({
              startDirectory: directory.path,
              tool: 'cargo-about',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM,
            },),).toEqual([`CARGO_ABOUT_VERSION=${FIXTURE_CARGO_ABOUT_VERSION}`,],);
          },
        },),
        it({
          name: 'reports a lock without the tool instead of looking further up',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[0],), '{"tools":{}}',);
            await expect(readLockedToolBuildArguments({
              startDirectory: directory.path,
              tool: 'cargo-about',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM,
            },),).rejects.toBeInstanceOf(LockedToolBuildArgumentsError,);
          },
        },),
        it({
          name: 'names the file it read when that lock is not JSON',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAMES[1],), '{',);
            /**
             The refusal the older file answers with, which names that file rather than the current name.
             */
            const refusal = readLockedToolBuildArguments({
              startDirectory: directory.path,
              tool: 'cargo-about',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM,
            },);
            await expect(refusal,).rejects.toBeInstanceOf(LockedToolBuildArgumentsError,);
            await expect(refusal,).rejects.toThrow(LOCK_FILE_NAMES[1],);
          },
        },),
        it({
          name: 'reports no lock above the directory, naming both file names',
          fn: async () => {
            /**
             A directory whose every ancestor holds no lock: the scratch root lives in the user cache directory, outside
             every checkout (`@monochromatic-dev/test-harness-core/ts/scratch-root.ts`), so only a host that keeps a lock
             file above that cache directory fails this case.
             */
            await using directory = await createScratchDirectory();
            /**
             The refusal a directory holding neither name answers with.
             */
            const refusal = readLockedToolBuildArguments({
              startDirectory: directory.path,
              tool: 'cargo-about',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM,
            },);
            await expect(refusal,).rejects.toBeInstanceOf(LockedToolBuildArgumentsError,);
            await expect(refusal,).rejects.toThrow(LOCK_FILE_NAMES[0],);
            await expect(refusal,).rejects.toThrow(LOCK_FILE_NAMES[1],);
          },
        },),
      ],
    },),
  ],
},);
