/**
 Controls for the Cargo settings the Rust jobs write before their tasks run, and for the Cargo home folder they go into.

 The settings go into the runner's real `HOME` here, so each fixture gives the folder a disposable home of its own.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { mkdir, readFile, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  appendCargoSettings,
  cargoHomeOf,
  parallelFrontendBuildLinesOf,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region Fixtures

/**
 The settings one call appends when it adds no lines of its own.
 */
const DEFAULT_SETTINGS = [
  '[build]',
  'incremental = false',
  '[profile.dev]',
  'debug = 0',
  '',
].join('\n',);

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: appendCargoSettings.name,
      children: [
        it({
          name: 'creates the Cargo home, appends the default settings once, and lets a build line stand inside the build table and another table follow',
          fn: async function appendsSettings() {
            await using scratch = await usingTempDirectory({ prefix: 'cargo-runner-settings-', },);
            /**
             The Cargo home this case writes into.
             */
            const cargoHome = join(scratch.path, 'cargo-home',);
            await appendCargoSettings({
              cargoHome,
              buildLines: [
                'build-dir = "{cargo-cache-home}/build/{workspace-path-hash}"',
              ],
              furtherLines: [
                '[profile.dev.build-override]',
                'opt-level = 3',
              ],
            },);
            expect(await readFile(join(cargoHome, 'config.toml',), 'utf8',),).toBe([
              '[build]',
              'build-dir = "{cargo-cache-home}/build/{workspace-path-hash}"',
              'incremental = false',
              '[profile.dev]',
              'debug = 0',
              '[profile.dev.build-override]',
              'opt-level = 3',
              '',
            ].join('\n',),);
            await appendCargoSettings({ cargoHome, },);
            expect(await readFile(join(cargoHome, 'config.toml',), 'utf8',),).toBe(`${[
              '[build]',
              'build-dir = "{cargo-cache-home}/build/{workspace-path-hash}"',
              'incremental = false',
              '[profile.dev]',
              'debug = 0',
              '[profile.dev.build-override]',
              'opt-level = 3',
              '',
            ].join('\n',)}${DEFAULT_SETTINGS}`,);
          },
        },),
        it({
          name: 'appends to an existing config.toml instead of replacing it',
          fn: async function appendsToExistingConfig() {
            await using scratch = await usingTempDirectory({ prefix: 'cargo-runner-settings-', },);
            /**
             The Cargo home this case writes into.
             */
            const cargoHome = join(scratch.path, 'cargo-home',);
            await mkdir(cargoHome, { recursive: true, },);
            await writeFile(join(cargoHome, 'config.toml',), '[net]\noffline = true\n',);
            await appendCargoSettings({ cargoHome, },);
            expect(await readFile(join(cargoHome, 'config.toml',), 'utf8',),)
              .toBe(`[net]\noffline = true\n${DEFAULT_SETTINGS}`,);
          },
        },),
      ],
    },),
    describe({
      name: cargoHomeOf.name,
      children: [
        it({
          name: 'takes CARGO_HOME when it is set and the home folder\'s .cargo otherwise',
          fn: async () => {
            expect(cargoHomeOf({ cargoHome: '/a/cargo', home: '/a/home', },),).toBe('/a/cargo',);
            expect(cargoHomeOf({ cargoHome: '', home: '/a/home', },),).toBe('/a/home/.cargo',);
          },
        },),
      ],
    },),
    describe({
      name: parallelFrontendBuildLinesOf.name,
      children: [
        it({
          name: 'gives a GitHub machine its processors as front-end threads, at most eight, and writes no line for a personal computer or a rented machine',
          fn: async () => {
            expect(parallelFrontendBuildLinesOf({
              githubActions: 'true',
              runnerName: 'GitHub Actions 1',
              processors: 4,
            },),).toEqual(['rustflags = ["-Zunstable-options", "--jobs-frontend=4"]',],);
            expect(parallelFrontendBuildLinesOf({
              githubActions: 'true',
              runnerName: 'nsc-ubuntu',
              processors: 16,
            },),).toEqual(['rustflags = ["-Zunstable-options", "--jobs-frontend=8"]',],);
            expect(parallelFrontendBuildLinesOf({
              githubActions: '',
              runnerName: 'GitHub Actions 1',
              processors: 4,
            },),).toEqual([],);
            expect(parallelFrontendBuildLinesOf({
              githubActions: 'true',
              runnerName: '',
              processors: 16,
            },),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
