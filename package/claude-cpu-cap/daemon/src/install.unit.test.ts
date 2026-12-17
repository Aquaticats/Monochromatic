import {
  spawnSync,
  type SpawnSyncReturns,
} from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  readlink,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  currentReleaseLinkOf,
  defaultNodePath,
  installedDaemonDirectory,
  releaseNameOf,
} from '../dist/final/node/index.mjs';

/**
 Built install CLI the tests run.
 */
const INSTALL_ENTRY = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'install.mjs',
);

/**
 Package folder used as the CLI working directory.
 */
const PACKAGE_FOLDER = join(
  import.meta.dirname,
  '..',
);

/**
 A fixture bundle that starts and exits zero.
 */
const GOOD_BUNDLE = "console.log('fixture-start', ...process.argv.slice(2));\n";

/**
 A fixture bundle that fails with output.
 */
const FAILING_BUNDLE = "console.error('fixture-boom'); process.exit(4);\n";

/**
 Creates a disposable home folder for one CLI run.

 @returns disposable folder with a `path` field
 */
async function disposableHome() {
  return await mkdtempDisposable(join(
    scratchRoot(),
    'claude-cpu-cap-cli-home-',
  ),);
}

/**
 Writes one fixture bundle under a disposable source folder.

 @param folder - disposable folder holding source files

 @param name - file name ending in `.mjs`

 @param content - JavaScript source text

 @returns absolute path of the fixture file
 */
async function writeBundle({
  folder,
  name,
  content,
}: Readonly<{
  folder: string;
  name: string;
  content: string;
}>): Promise<string> {
  /**
   Absolute path of the fixture file.
   */
  const path = join(
    folder,
    name,
  );
  await writeFile(
    path,
    content,
  );
  return path;
}

/**
 Runs the built install CLI with a disposable home.

 @param home - home folder the CLI installs into

 @param args - command line arguments after the entry file

 @returns the completed child process result
 */
function runInstall({
  home,
  args,
}: Readonly<{
  home: string;
  args: readonly string[];
}>): SpawnSyncReturns<string> {
  return spawnSync(
    process.execPath,
    [
      INSTALL_ENTRY,
      ...args,
    ],
    {
      cwd: PACKAGE_FOLDER,
      encoding: 'utf8',
      env: {
        HOME: home,
        PATH: [
          dirname(process.execPath,),
          '/usr/bin',
          '/bin',
        ].join(':',),
        MONOCHROMATIC_LOG_FILE: 'off',
      },
    },
  );
}

await describe({
  name: 'install',
  children: [
    it({
      name: 'installs the bundle into a home using the toolchain node path and prints the installed path and restart command',
      fn: async function freshCliInstall() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-cli-source-',
        ),);
        /**
         Path of the source bundle.
         */
        const bundlePath = await writeBundle({
          folder: work.path,
          name: 'good.mjs',
          content: GOOD_BUNDLE,
        },);
        /**
         Toolchain node path the CLI uses when `--node` is absent.
         */
        const nodePath = defaultNodePath(home.path,);
        await mkdir(dirname(nodePath,), { recursive: true, },);
        await symlink(process.execPath, nodePath,);
        /**
         Completed CLI invocation.
         */
        const result = runInstall({
          home: home.path,
          args: [
            `--home=${home.path}`,
            `--bundle=${bundlePath}`,
          ],
        },);
        /**
         Installed daemon folder of the disposable home.
         */
        const daemonDirectory = installedDaemonDirectory(home.path,);
        /**
         Release name derived from the source bytes.
         */
        const expectedName = releaseNameOf(Buffer.from(GOOD_BUNDLE,),);
        expect(result.status,).toBe(0,);
        expect(result.stderr,).toBe('',);
        expect(result.stdout,).toContain(`installed ${join(daemonDirectory, 'releases', expectedName, 'cpu-watch.mjs',)}`,);
        expect(result.stdout,).toContain(`current now points at releases/${expectedName}`,);
        expect(result.stdout,).toContain('run systemctl --user restart claude-cpu-watch.service to start the installed copy',);
        /**
         Link target after the fresh install.
         */
        const freshTarget = await readlink(currentReleaseLinkOf(daemonDirectory,),);
        expect(freshTarget,).toBe(`releases/${expectedName}`,);
      },
    },),
    it({
      name: 'installs the watcher built beside the install command when no bundle is named',
      fn: async function installsItsOwnBuild() {
        await using home = await disposableHome();
        /**
         Toolchain node path the CLI uses when `--node` is absent.
         */
        const nodePath = defaultNodePath(home.path,);
        await mkdir(dirname(nodePath,), { recursive: true, },);
        await symlink(process.execPath, nodePath,);
        /**
         Completed CLI invocation, as the package's install task makes it.
         */
        const result = runInstall({
          home: home.path,
          args: [],
        },);
        /**
         Watcher the build wrote beside the install command.
         */
        const builtWatcher = join(
          dirname(INSTALL_ENTRY,),
          'cpu-watch.mjs',
        );
        /**
         Release name derived from that watcher's bytes.
         */
        const expectedName = releaseNameOf(await readFile(builtWatcher,),);
        expect(result.stderr,).toBe('',);
        expect(result.status,).toBe(0,);
        /**
         Link the installed unit follows.
         */
        const currentLink = currentReleaseLinkOf(installedDaemonDirectory(home.path,),);
        expect(await readlink(currentLink,),).toBe(`releases/${expectedName}`,);
      },
    },),
    it({
      name: 'reports an upgrade with what current was, lists the removed older release and reports a repeated install as already pointed',
      fn: async function upgradeAndRepeatCli() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-cli-source-',
        ),);
        /**
         First fixture bundle path.
         */
        const firstBundle = await writeBundle({
          folder: work.path,
          name: 'first.mjs',
          content: GOOD_BUNDLE,
        },);
        /**
         Changed fixture bundle path.
         */
        const secondBundle = await writeBundle({
          folder: work.path,
          name: 'second.mjs',
          content: `${GOOD_BUNDLE}// changed\n`,
        },);
        /**
         First release name.
         */
        const firstName = releaseNameOf(Buffer.from(GOOD_BUNDLE,),);
        /**
         Second release name.
         */
        const secondName = releaseNameOf(Buffer.from(`${GOOD_BUNDLE}// changed\n`,),);
        /**
         Common CLI arguments.
         */
        const commonArgs = [
          `--home=${home.path}`,
          `--node=${process.execPath}`,
        ];
        /**
         Result of the first install.
         */
        const first = runInstall({
          home: home.path,
          args: [
            ...commonArgs,
            `--bundle=${firstBundle}`,
          ],
        },);
        expect(first.status,).toBe(0,);
        /**
         Result of upgrading to the second bundle.
         */
        const upgrade = runInstall({
          home: home.path,
          args: [
            ...commonArgs,
            `--bundle=${secondBundle}`,
          ],
        },);
        expect(upgrade.status,).toBe(0,);
        expect(upgrade.stdout,).toContain(`current now points at releases/${secondName} (was releases/${firstName})`,);
        expect(upgrade.stdout,).toContain(`removed older release ${firstName}`,);
        /**
         Result of installing the second bundle again.
         */
        const repeated = runInstall({
          home: home.path,
          args: [
            ...commonArgs,
            `--bundle=${secondBundle}`,
          ],
        },);
        expect(repeated.status,).toBe(0,);
        expect(repeated.stdout,).toContain(`current already pointed at releases/${secondName}`,);
        expect(repeated.stdout,).not.toContain('removed older release',);
      },
    },),
    it({
      name: 'exits one and names the failure and the old copy when the new bundle does not start',
      fn: async function failedCliInstall() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-cli-source-',
        ),);
        /**
         Working fixture bundle path.
         */
        const goodBundle = await writeBundle({
          folder: work.path,
          name: 'good.mjs',
          content: GOOD_BUNDLE,
        },);
        /**
         Failing fixture bundle path.
         */
        const failingBundle = await writeBundle({
          folder: work.path,
          name: 'failing.mjs',
          content: FAILING_BUNDLE,
        },);
        /**
         Release name of the working copy.
         */
        const goodName = releaseNameOf(Buffer.from(GOOD_BUNDLE,),);
        /**
         Common CLI arguments.
         */
        const commonArgs = [
          `--home=${home.path}`,
          `--node=${process.execPath}`,
        ];
        /**
         Result of the working install.
         */
        const good = runInstall({
          home: home.path,
          args: [
            ...commonArgs,
            `--bundle=${goodBundle}`,
          ],
        },);
        expect(good.status,).toBe(0,);
        /**
         Result of the failing replacement.
         */
        const failing = runInstall({
          home: home.path,
          args: [
            ...commonArgs,
            `--bundle=${failingBundle}`,
          ],
        },);
        expect(failing.status,).toBe(1,);
        expect(failing.stdout,).toBe('',);
        expect(failing.stderr,).toContain('claude-cpu-cap install:',);
        expect(failing.stderr,).toContain('did not start with',);
        expect(failing.stderr,).toContain('exited with status 4',);
        expect(failing.stderr,).toContain('fixture-boom',);
        expect(failing.stderr,).toContain(`current still points at releases/${goodName}`,);
        expect(failing.stderr,).not.toContain('run systemctl --user restart',);
        /**
         Current link still pointing at the working copy.
         */
        const currentLink = currentReleaseLinkOf(installedDaemonDirectory(home.path,),);
        expect(await readlink(currentLink,),).toBe(`releases/${goodName}`,);
        /**
         Bundle bytes of the working copy.
         */
        const installedBundle = join(
          installedDaemonDirectory(home.path,),
          'releases',
          goodName,
          'cpu-watch.mjs',
        );
        expect(await readFile(installedBundle, 'utf8',),).toBe(GOOD_BUNDLE,);
      },
    },),
    it({
      name: 'refuses an unknown option and an empty option value with the usage line and exit status one',
      fn: async function refusedCliOptions() {
        await using home = await disposableHome();
        /**
         Result of an unknown option.
         */
        const unknown = runInstall({
          home: home.path,
          args: ['--bogus=1',],
        },);
        expect(unknown.status,).toBe(1,);
        expect(unknown.stderr,).toContain('claude-cpu-cap install:',);
        expect(unknown.stderr,).toContain('usage: install [--home=<folder>] [--node=<path>] [--bundle=<path>]',);
        /**
         Result of an empty home value.
         */
        const empty = runInstall({
          home: home.path,
          args: ['--home=',],
        },);
        expect(empty.status,).toBe(1,);
        expect(empty.stderr,).toContain('--home needs a value',);
      },
    },),
  ],
},);
