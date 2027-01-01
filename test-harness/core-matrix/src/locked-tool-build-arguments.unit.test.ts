/**
 Tests for reading the build arguments of a locked tool from `chromapm.lock.json`.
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
  LOCK_FILE_NAME,
  LockedToolBuildArgumentsError,
  lockedToolArchiveFromText,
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
 Version the fixture lock records for `cargo-nextest`.
 */
const FIXTURE_CARGO_NEXTEST_VERSION = '4.5.6';

/**
 Lock platform the fixture cargo-nextest archive is filed under.
 */
const FIXTURE_NEXTEST_PLATFORM = 'linux-x64-musl';

/**
 Archive address the fixture lock records for cargo-nextest.
 */
const FIXTURE_NEXTEST_URL = 'https://example.invalid/cargo-nextest-fixture.tar.gz';

/**
 Archive checksum the fixture lock records for cargo-nextest.
 */
const FIXTURE_NEXTEST_SHA256 = 'fixture-archive-sha256';

/**
 Sentence a lock without the complete cargo-nextest row refuses with.
 */
const FIXTURE_NEXTEST_ABSENT = 'chromapm.lock.json names no complete cargo-nextest row';

/**
 Lock text carrying a cargo-nextest release with its musl archive.
 */
const FIXTURE_NEXTEST_LOCK = JSON.stringify({
  tools: {
    'cargo:cargo-nextest': {
      version: FIXTURE_CARGO_NEXTEST_VERSION,
      artifacts: {
        [FIXTURE_NEXTEST_PLATFORM]: { url: FIXTURE_NEXTEST_URL, sha256: FIXTURE_NEXTEST_SHA256, },
      },
    },
  },
},);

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
    'cargo:cargo-nextest': { version: FIXTURE_CARGO_NEXTEST_VERSION, artifacts: {}, },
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
          name: 'returns only the version for cargo-nextest, whatever the host architecture',
          fn: async () => {
            expect(lockedToolBuildArgumentsFromText({
              lockText: FIXTURE_LOCK,
              tool: 'cargo-nextest',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE_WITHOUT_PLATFORM,
            },),).toEqual([`NEXTEST_VERSION=${FIXTURE_CARGO_NEXTEST_VERSION}`,],);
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
      name: lockedToolArchiveFromText.name,
      children: [
        it({
          name: 'returns the version, archive address and checksum of the tool artifact',
          fn: async () => {
            expect(lockedToolArchiveFromText({
              lockText: FIXTURE_NEXTEST_LOCK,
              tool: 'cargo-nextest',
              platform: FIXTURE_NEXTEST_PLATFORM,
              absent: FIXTURE_NEXTEST_ABSENT,
            },),).toEqual({
              version: FIXTURE_CARGO_NEXTEST_VERSION,
              url: FIXTURE_NEXTEST_URL,
              sha256: FIXTURE_NEXTEST_SHA256,
            },);
          },
        },),
        it({
          name: 'refuses a lock without the row, the platform artifact or a field, with the absent sentence',
          fn: async () => {
            for (const lockText of [
              '{"tools":{}}',
              JSON.stringify({
                tools: {
                  'cargo:cargo-nextest': {
                    version: FIXTURE_CARGO_NEXTEST_VERSION,
                    artifacts: { 'linux-x64': { url: FIXTURE_NEXTEST_URL, sha256: FIXTURE_NEXTEST_SHA256, }, },
                  },
                },
              },),
              JSON.stringify({
                tools: {
                  'cargo:cargo-nextest': {
                    version: FIXTURE_CARGO_NEXTEST_VERSION,
                    artifacts: { [FIXTURE_NEXTEST_PLATFORM]: { url: FIXTURE_NEXTEST_URL, sha256: '', }, },
                  },
                },
              },),
            ]) {
              expect(() =>
                lockedToolArchiveFromText({
                  lockText,
                  tool: 'cargo-nextest',
                  platform: FIXTURE_NEXTEST_PLATFORM,
                  absent: FIXTURE_NEXTEST_ABSENT,
                },)
              ).toThrow(FIXTURE_NEXTEST_ABSENT,);
            }
          },
        },),
      ],
    },),
    describe({
      name: readLockedToolBuildArguments.name,
      children: [
        it({
          name: 'finds the lock in an ancestor directory',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAME,), FIXTURE_LOCK,);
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
          name: 'reports a lock without the tool instead of looking further up',
          fn: async () => {
            await using directory = await createScratchDirectory();
            await writeFile(join(directory.path, LOCK_FILE_NAME,), '{"tools":{}}',);
            await expect(readLockedToolBuildArguments({
              startDirectory: directory.path,
              tool: 'zig',
              hostArchitecture: FIXTURE_HOST_ARCHITECTURE,
            },),).rejects.toThrow(LockedToolBuildArgumentsError,);
          },
        },),
      ],
    },),
  ],
},);
