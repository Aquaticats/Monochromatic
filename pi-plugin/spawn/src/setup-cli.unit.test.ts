import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  writeFileSync,
} from 'node:fs';
import { stat, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  autoSetupCli,
  cliIsOnPath,
  cliPathFromExtensionPath,
  isBuiltExtensionPath,
  NO_CLI_SETUP_WARNING,
  packageRootFromExtensionPath,
} from '../dist/final/node/index.mjs';
import {
  envVar,
  tempDir,
} from './test-support.ts';

/**
 Permission bits of a created fixture CLI whose mode must stay untouched.
 */
const FIXTURE_CLI_MODE = 0o600;

/**
 Permission bits covered by a file mode comparison.
 */
const FILE_MODE_MASK = 0o777;

/**
 Permission bits of an executable fixture command.
 */
const EXECUTABLE_FIXTURE_MODE = 0o755;

/**
 Creates a fixture package whose `src/cli.ts` is the standalone CLI target.

 @param packageDir - disposable package root

 @returns absolute path of the created fixture CLI
 */
function writeFixtureCli(packageDir: string,): string {
  mkdirSync(
    join(
      packageDir,
      'src',
    ),
    { recursive: true, },
  );
  /**
   Path of the fixture CLI named in the package's warning.
   */
  const cliPath = join(
    packageDir,
    'src',
    'cli.ts',
  );
  writeFileSync(
    cliPath,
    '#!/usr/bin/env node\n',
  );
  return cliPath;
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: isBuiltExtensionPath.name,
      children: [
        it({
          name: 'detects tsdown node output path shape',
          fn: async function testBuiltPathDetection() {
            expect(isBuiltExtensionPath('/pkg/dist/final/node/index.mjs',),).toBe(true,);
            expect(isBuiltExtensionPath('/pkg/src/index.ts',),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: packageRootFromExtensionPath.name,
      children: [
        it({
          name: 'resolves source package root',
          fn: async function testSourceRoot() {
            expect(packageRootFromExtensionPath('/pkg/src/index.ts',),).toBe('/pkg',);
          },
        },),
        it({
          name: 'resolves built package root',
          fn: async function testBuiltRoot() {
            expect(packageRootFromExtensionPath('/pkg/dist/final/node/index.mjs',),).toBe('/pkg',);
          },
        },),
      ],
    },),
    describe({
      name: cliPathFromExtensionPath.name,
      children: [
        it({
          name: 'points at source cli beside extension source root',
          fn: async function testSourceCliPath() {
            expect(cliPathFromExtensionPath('/pkg/src/index.ts',),).toBe('/pkg/src/cli.ts',);
          },
        },),
        it({
          name: 'points at built cli beside built extension output',
          fn: async function testBuiltCliPath() {
            expect(cliPathFromExtensionPath('/pkg/dist/final/node/index.mjs',),)
              .toBe('/pkg/dist/final/node/cli.mjs',);
          },
        },),
      ],
    },),
    describe({
      name: cliIsOnPath.name,
      children: [
        it({
          name: 'reports false when PATH holds no spawn-pi executable',
          fn: async function testCliAbsent() {
            expect(await cliIsOnPath({
              PATH: '/usr/bin:/bin',
              HOME: '/nonexistent',
            },),).toBe(false,);
          },
        },),
        it({
          name: 'reports true when PATH holds an executable spawn-pi',
          fn: async function testCliPresent() {
            await using binDir = await tempDir({ prefix: 'spawn-pi-path-bin-', },);
            /**
             Fixture spawn-pi command placed on PATH.
             */
            const commandPath = join(
              binDir.path,
              'spawn-pi',
            );
            writeFileSync(
              commandPath,
              '#!/bin/sh\n',
            );
            chmodSync(
              commandPath,
              EXECUTABLE_FIXTURE_MODE,
            );
            expect(await cliIsOnPath({
              PATH: `${binDir.path}:/usr/bin:/bin`,
              HOME: '/nonexistent',
            },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: autoSetupCli.name,
      children: [
        it({
          name: 'warns with workspace PATH remedy and standalone instructions when command is absent',
          fn: async function testMissingCommandWarning() {
            await using packageDir = await tempDir({ prefix: 'spawn-pi-package-', },);
            await using homeDir = await tempDir({ prefix: 'spawn-pi-home-', },);
            /**
             Fixture CLI path named in the standalone instruction.
             */
            const cliPath = writeFixtureCli(packageDir.path,);
            /**
             Warning text returned when PATH has no spawn-pi command.
             */
            const result = await autoSetupCli({
              extensionPath: join(
                packageDir.path,
                'src',
                'index.ts',
              ),
              env: {
                HOME: homeDir.path,
                PATH: '/usr/bin:/bin',
              },
            },);
            /**
             User-local bin directory the retired setup used to create.
             */
            const localBin = join(
              homeDir.path,
              '.local',
              'bin',
            );

            expect(result,).toBeTypeOf('string',);
            expect(result,).toContain('[spawn-pi]',);
            expect(result,).toContain('export PATH="$PWD/node_modules/.bin:$PATH"',);
            expect(result,).toContain('standalone',);
            expect(result,).toContain(cliPath,);
            /**
             Home-local directory the retired setup used to create.
             */
            const localDir = join(
              homeDir.path,
              '.local',
            );
            /**
             Retired home link path.
             */
            const linkPath = join(
              localBin,
              'spawn-pi',
            );
            expect(existsSync(localDir,),).toBe(false,);
            expect(existsSync(linkPath,),).toBe(false,);
          },
        },),
        it({
          name: 'leaves an existing conflicting file unchanged and does not chmod the command target',
          fn: async function testExistingFilePreserved() {
            await using packageDir = await tempDir({ prefix: 'spawn-pi-package-', },);
            await using homeDir = await tempDir({ prefix: 'spawn-pi-home-', },);
            /**
             Fixture CLI whose permission bits must stay as written.
             */
            const cliPath = writeFixtureCli(packageDir.path,);
            chmodSync(
              cliPath,
              FIXTURE_CLI_MODE,
            );
            /**
             User-local bin directory holding a conflicting personal script.
             */
            const localBin = join(
              homeDir.path,
              '.local',
              'bin',
            );
            mkdirSync(
              localBin,
              { recursive: true, },
            );
            /**
             Conflicting file at the retired symlink path.
             */
            const conflictingPath = join(
              localBin,
              'spawn-pi',
            );
            writeFileSync(
              conflictingPath,
              'user-owned spawn-pi script\n',
            );
            /**
             Warning text returned when PATH has no spawn-pi command.
             */
            const result = await autoSetupCli({
              extensionPath: join(
                packageDir.path,
                'src',
                'index.ts',
              ),
              env: {
                HOME: homeDir.path,
                PATH: '/usr/bin:/bin',
              },
            },);
            /**
             Mode of the fixture CLI after the PATH check.
             */
            const cliStats = await stat(cliPath,);

            expect(result,).toBeTypeOf('string',);
            expect(readFileSync(conflictingPath, 'utf8',),)
              .toBe('user-owned spawn-pi script\n',);
            expect(cliStats.mode & FILE_MODE_MASK,).toBe(FIXTURE_CLI_MODE,);
          },
        },),
        it({
          name: 'stays silent and creates no home link when the command is on PATH',
          fn: async function testAvailableCommandNoWarning() {
            await using packageDir = await tempDir({ prefix: 'spawn-pi-package-', },);
            await using homeDir = await tempDir({ prefix: 'spawn-pi-home-', },);
            await using binDir = await tempDir({ prefix: 'spawn-pi-bin-', },);
            writeFixtureCli(packageDir.path,);
            /**
             Fixture spawn-pi command placed on PATH.
             */
            const commandPath = join(
              binDir.path,
              'spawn-pi',
            );
            writeFileSync(
              commandPath,
              '#!/bin/sh\n',
            );
            chmodSync(
              commandPath,
              EXECUTABLE_FIXTURE_MODE,
            );
            /**
             Result when `which spawn-pi` finds the fixture command.
             */
            const result = await autoSetupCli({
              extensionPath: join(
                packageDir.path,
                'src',
                'index.ts',
              ),
              env: {
                HOME: homeDir.path,
                PATH: `${binDir.path}:/usr/bin:/bin`,
              },
            },);

            expect(result,).toBe(NO_CLI_SETUP_WARNING,);
            /**
             Home-local directory that must stay absent.
             */
            const localDir = join(
              homeDir.path,
              '.local',
            );
            expect(existsSync(localDir,),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
