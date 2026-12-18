/**
 Controls for the environment the daily update hands its package checks: the lock's Rust toolchain as the overlay and
 no inherited Cargo build-folder override in the child.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_TOOLCHAIN_VARIABLE,
  checkChildEnvironment,
  checkToolchainOverlay,
  INHERITED_BUILD_FOLDER_VARIABLES,
} from '../dist/final/node/testing.mjs';

/**
 A lock naming the Rust toolchain the after-update check must compile with.
 */
const LOCK_WITH_RUST = '{"tools":{"rust":{"version":"nightly-2026-12-18"}}}';

/**
 A lock with no Rust row, as a repository that pins no Rust toolchain has.
 */
const LOCK_WITHOUT_RUST = '{"tools":{"node":{"version":"26.15.1"}}}';

/**
 A lock whose Rust row cannot be parsed.
 */
const LOCK_WITH_BROKEN_RUST = '{"tools":{"rust":';

await describe({
  name: '',
  children: [
    describe({
      name: checkToolchainOverlay.name,
      children: [
        it({
          name: 'names the toolchain the lock pins, with no journal line',
          fn: async () => {
            const lines: string[] = [];
            expect(
              checkToolchainOverlay({
                lockText: LOCK_WITH_RUST,
                log: (line,) => {
                  lines.push(line,);
                },
              },),
            ).toEqual({ [CHECK_TOOLCHAIN_VARIABLE]: 'nightly-2026-12-18', },);
            expect(lines,).toEqual([],);
          },
        },),
        it({
          name: 'returns no overlay when the lock is absent or names no Rust row',
          fn: async () => {
            const lines: string[] = [];
            for (const lockText of ['', LOCK_WITHOUT_RUST,]) {
              expect(checkToolchainOverlay({
                lockText,
                log: (line,) => {
                  lines.push(line,);
                },
              },),).toEqual({},);
            }
            expect(lines,).toEqual([],);
          },
        },),
        it({
          name: 'logs a Rust row that cannot be read and leaves the toolchain to mise',
          fn: async () => {
            const lines: string[] = [];
            expect(
              checkToolchainOverlay({
                lockText: LOCK_WITH_BROKEN_RUST,
                log: (line,) => {
                  lines.push(line,);
                },
              },),
            ).toEqual({},);
            expect(lines.length,).toBe(1,);
            expect(lines[0],).toContain('the check toolchain is left to mise because the lock\'s Rust row is not usable',);
          },
        },),
      ],
    },),
    describe({
      name: checkChildEnvironment.name,
      children: [
        it({
          name: 'drops every inherited Cargo build-folder override and applies the pass overlay',
          fn: async () => {
            /**
             The inherited overrides that would pin a check to the parent's old-toolchain build folder.
             */
            const inheritedOverrides = Object.fromEntries(INHERITED_BUILD_FOLDER_VARIABLES.map(function overrideOf(name,) {
              return [name, `/old/${name}`,] as const;
            },),);
            expect(
              checkChildEnvironment({
                inherited: {
                  PATH: '/bin',
                  HOST_ONLY: 'kept',
                  UNSET: undefined,
                  [CHECK_TOOLCHAIN_VARIABLE]: 'nightly-2026-12-17',
                  ...inheritedOverrides,
                },
                overlay: {
                  [CHECK_TOOLCHAIN_VARIABLE]: 'nightly-2026-12-18',
                  CARGO_TERM_COLOR: 'never',
                },
              },),
            ).toEqual({
              PATH: '/bin',
              HOST_ONLY: 'kept',
              [CHECK_TOOLCHAIN_VARIABLE]: 'nightly-2026-12-18',
              CARGO_TERM_COLOR: 'never',
            },);
          },
        },),
        it({
          name: 'keeps a build-folder variable the overlay sets itself',
          fn: async () => {
            expect(
              checkChildEnvironment({
                inherited: { CARGO_TARGET_DIR: '/old', },
                overlay: { CARGO_TARGET_DIR: '/new', },
              },),
            ).toEqual({ CARGO_TARGET_DIR: '/new', },);
          },
        },),
      ],
    },),
  ],
},);
