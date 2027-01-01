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
  appendRunnerWorkspaceCargoSettings,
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
          },
        },),
        it({
          name: 'leaves the file as it is when a second run on the same machine brings the same settings',
          fn: async function leavesTheSameSettings() {
            await using scratch = await usingTempDirectory({ prefix: 'cargo-runner-settings-', },);
            /**
             The Cargo home this case writes into.
             */
            const cargoHome = join(scratch.path, 'cargo-home',);
            await appendCargoSettings({ cargoHome, },);
            await appendCargoSettings({ cargoHome, },);
            expect(await readFile(join(cargoHome, 'config.toml',), 'utf8',),).toBe(DEFAULT_SETTINGS,);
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
          name: 'gives a GitHub runner, a Namespace machine and a rented machine their processors as front-end threads, at most eight, and writes no line for a personal computer',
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
              githubActions: 'true',
              runnerName: '',
              processors: 16,
            },),).toEqual(['rustflags = ["-Zunstable-options", "--jobs-frontend=8"]',],);
            expect(parallelFrontendBuildLinesOf({
              githubActions: '',
              runnerName: 'GitHub Actions 1',
              processors: 4,
            },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: appendRunnerWorkspaceCargoSettings.name,
      children: [
        it({
          name: 'writes build lines into the runner workspace configuration\'s build table, keeping what is already there and writing nothing for an empty folder or no lines',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'runner-workspace-cargo-settings-', },);
            const runnerWorkspace = join(scratch.path, 'runner-workspace',);
            await appendRunnerWorkspaceCargoSettings({
              runnerWorkspace,
              buildLines: ['rustflags = ["-Zunstable-options", "--jobs-frontend=4"]',],
            },);
            const config = join(runnerWorkspace, '.cargo', 'config.toml',);
            expect(await readFile(config, 'utf8',),).toBe('[build]\nrustflags = ["-Zunstable-options", "--jobs-frontend=4"]\n',);
            await writeFile(config, '[build]\nbuild-dir = "x"\n[unstable]\nchecksum-freshness = true\n',);
            await appendRunnerWorkspaceCargoSettings({
              runnerWorkspace,
              buildLines: ['rustflags = ["-Zunstable-options", "--jobs-frontend=8"]',],
            },);
            expect(await readFile(config, 'utf8',),).toBe('[build]\nrustflags = ["-Zunstable-options", "--jobs-frontend=8"]\nbuild-dir = "x"\n[unstable]\nchecksum-freshness = true\n',);
            await appendRunnerWorkspaceCargoSettings({
              runnerWorkspace: '',
              buildLines: ['rustflags = ["-Zunstable-options", "--jobs-frontend=4"]',],
            },);
            await appendRunnerWorkspaceCargoSettings({
              runnerWorkspace,
              buildLines: [],
            },);
            expect(await readFile(config, 'utf8',),).toBe('[build]\nrustflags = ["-Zunstable-options", "--jobs-frontend=8"]\nbuild-dir = "x"\n[unstable]\nchecksum-freshness = true\n',);
          },
        },),
        it({
          name: 'leaves the file as it is when a second run on the same machine brings the same build lines',
          fn: async () => {
            await using scratch = await usingTempDirectory({ prefix: 'runner-workspace-cargo-settings-', },);
            const runnerWorkspace = join(scratch.path, 'runner-workspace',);
            const buildLines = ['rustflags = ["-Zunstable-options", "--jobs-frontend=4"]',];
            await appendRunnerWorkspaceCargoSettings({
              runnerWorkspace,
              buildLines,
            },);
            await appendRunnerWorkspaceCargoSettings({
              runnerWorkspace,
              buildLines,
            },);
            expect(await readFile(join(runnerWorkspace, '.cargo', 'config.toml',), 'utf8',),)
              .toBe('[build]\nrustflags = ["-Zunstable-options", "--jobs-frontend=4"]\n',);
          },
        },),
      ],
    },),
  ],
},);
