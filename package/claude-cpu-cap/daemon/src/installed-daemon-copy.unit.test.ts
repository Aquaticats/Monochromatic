import {
  chmod,
  lstat,
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  readlink,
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
  currentReleaseLinkOf,
  DAEMON_BUNDLE_FILE_NAME,
  installBuiltDaemonCopy,
  installedDaemonDirectory,
  InstalledCopyError,
  NO_CURRENT_TARGET,
  NOTIFICATION_LIBRARY_FILE_NAME,
  currentLinkTargetOf,
  releaseNameOf,
  releasesDirectoryOf,
} from '../dist/final/node/index.mjs';

/**
 Runs a call that must reject and returns what it rejected with.

 @param run - call expected to reject

 @returns rejection value, or undefined when the call resolved
 */
async function rejectionOf(run: () => Promise<unknown>,): Promise<unknown> {
  try {
    await run();
  } catch (error) {
    return error;
  }
  return undefined;
}

/**
 Runs an install expected to fail with an {@link InstalledCopyError}.

 @param run - install call expected to reject

 @returns the install error with its message

 @throws when the call resolved or rejected with another error
 */
async function installErrorOf(run: () => Promise<unknown>,): Promise<InstalledCopyError> {
  /**
   What the call rejected with.
   */
  const caught = await rejectionOf(run,);
  if (caught instanceof InstalledCopyError) return caught;
  throw new Error(
    `expected an InstalledCopyError but the call ended with ${String(caught,)}`,
    { cause: caught, },
  );
}

/**
 Writes one fixture bundle inside a disposable source folder.

 @param folder - disposable folder holding source files

 @param name - file name ending in `.mjs`

 @param content - JavaScript source text

 @returns absolute path of the source file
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
   Path of the fixture source file.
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
 Creates a disposable home folder the install may write into.

 @returns disposable folder with a `path` field
 */
async function disposableHome() {
  return await mkdtempDisposable(join(
    scratchRoot(),
    'claude-cpu-cap-install-home-',
  ),);
}

/**
 A stand-in for the notification library's bytes: the fixture bundles of this file never open it.
 */
const LIBRARY_STAND_IN = 'a stand-in for the library file\n';

/**
 Writes a stand-in library file inside a disposable source folder.

 @param folder - disposable folder holding source files

 @param content - bytes the file holds

 @returns absolute path of the file
 */
async function writeLibrary({
  folder,
  content = LIBRARY_STAND_IN,
}: Readonly<{
  folder: string;
  content?: string;
}>,): Promise<string> {
  /**
   Path of the stand-in library.
   */
  const path = join(
    folder,
    `library-${String(content.length,)}.so`,
  );
  await writeFile(
    path,
    content,
  );
  return path;
}

/**
 Name of the release that holds a bundle beside the stand-in library.

 @param bundle - text of the bundle

 @returns release folder name
 */
function releaseOf(bundle: string,): string {
  return releaseNameOf({
    bundle: Buffer.from(bundle,),
    library: Buffer.from(LIBRARY_STAND_IN,),
  },);
}

/**
 A fixture bundle that starts and exits zero.
 */
const GOOD_BUNDLE = "console.log('fixture-start', ...process.argv.slice(2));\n";

/**
 A fixture bundle that writes both streams and exits with a failure status.
 */
const OUTPUT_FAILURE_BUNDLE = "console.log('fixture-out'); console.error('fixture-err'); process.exit(3);\n";

/**
 A fixture bundle that exits with a failure status and writes nothing.
 */
const SILENT_FAILURE_BUNDLE = 'process.exit(2);\n';

/**
 A fixture bundle that ends itself with a signal.
 */
const SIGNAL_BUNDLE = "process.kill(process.pid, 'SIGTERM');\n";

/**
 A fixture bundle that never exits, so the probe deadline must kill it.
 */
const HANGING_BUNDLE = 'setInterval(function keepAlive() {}, 1000);\n';

/**
 A fixture bundle that only exits zero when every writable probe path is inside the install home's `.probe-*` folder and the
 hook run mode is end.
 */
const PROBE_PATHS_GUARD_BUNDLE = `
const keys = [
  'CPU_WATCH_CAP_FILE',
  'CPU_WATCH_CGROUP_FILE',
  'CPU_WATCH_IO_WEIGHT_FILE',
  'CPU_WATCH_IO_BFQ_WEIGHT_FILE',
  'CPU_WATCH_PROC_ROOT',
  'CPU_WATCH_SAMPLE_DIR',
  'CPU_WATCH_HOOK_CLAIMS_DIR',
];
const home = process.env.HOME ?? '';
const prefix = home + '/.local/share/claude-cpu-cap/daemon/.probe-';
for (const key of keys) {
  const value = process.env[key] ?? '';
  if (!value.startsWith(prefix)) {
    console.error(key + '=' + value);
    process.exit(5);
  }
}
if (!(process.env.DBUS_SESSION_BUS_ADDRESS ?? '').startsWith('unix:path=' + prefix)) {
  console.error('DBUS_SESSION_BUS_ADDRESS=' + process.env.DBUS_SESSION_BUS_ADDRESS);
  process.exit(5);
}
for (const key of ['XDG_DATA_HOME', 'XDG_CONFIG_HOME']) {
  const value = process.env[key] ?? '';
  if (!value.startsWith(prefix)) {
    console.error(key + '=' + value);
    process.exit(5);
  }
}
if (process.env.CPU_WATCH_HOOK_RUN_MODE !== 'end') {
  console.error('CPU_WATCH_HOOK_RUN_MODE=' + process.env.CPU_WATCH_HOOK_RUN_MODE);
  process.exit(5);
}
`;

await describe({
  name: 'installed-daemon-copy',
  children: [
    it({
      name: 'places a first copy in its own release folder and points current at it without leaving staging files',
      fn: async function firstInstall() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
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
         Result of installing the bundle.
         */
        const result = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath,
          libraryPath: await writeLibrary({ folder: work.path, },),
          nodePath: process.execPath,
        },);
        /**
         Installed daemon directory of the disposable home.
         */
        const daemonDirectory = installedDaemonDirectory(home.path,);
        /**
         Digest the release folder is named by.
         */
        const expectedName = releaseOf(GOOD_BUNDLE,);
        expect(result.releaseName,).toBe(expectedName,);
        expect(result.currentChanged,).toBe(true,);
        expect(result.previousTarget,).toBeUndefined();
        expect(result.removedReleaseNames,).toEqual([],);
        expect(result.removalWarnings,).toEqual([],);
        expect(result.daemonDirectory,).toBe(daemonDirectory,);
        expect(await readFile(result.installedBundlePath, 'utf8',),).toBe(GOOD_BUNDLE,);
        expect(result.currentLink,).toBe(currentReleaseLinkOf(daemonDirectory,),);
        expect(await readlink(result.currentLink,),).toBe(`releases/${expectedName}`,);
        expect((await readdir(daemonDirectory,)).toSorted(),).toEqual(['current', 'releases',],);
        /**
         Releases present after the first install.
         */
        const installedReleases = await readdir(releasesDirectoryOf(daemonDirectory,),);
        expect(installedReleases,).toEqual([expectedName,],);
        expect((await readdir(result.releaseDirectory,)).toSorted(),).toEqual([
          DAEMON_BUNDLE_FILE_NAME,
          NOTIFICATION_LIBRARY_FILE_NAME,
        ],);
        expect(await readFile(
          join(
            result.releaseDirectory,
            NOTIFICATION_LIBRARY_FILE_NAME,
          ),
          'utf8',
        ),).toBe(LIBRARY_STAND_IN,);
      },
    },),
    it({
      name: 'installing the same bytes again keeps the release and reports that current already pointed there',
      fn: async function idempotentInstall() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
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
         Result of the first install.
         */
        const first = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath,
          libraryPath: await writeLibrary({ folder: work.path, },),
          nodePath: process.execPath,
        },);
        /**
         Result of installing the same bundle again.
         */
        const second = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath,
          libraryPath: await writeLibrary({ folder: work.path, },),
          nodePath: process.execPath,
        },);
        expect(second.releaseName,).toBe(first.releaseName,);
        expect(second.currentChanged,).toBe(false,);
        expect(second.previousTarget,).toBe(`releases/${first.releaseName}`,);
        expect(await readlink(first.currentLink,),).toBe(`releases/${first.releaseName}`,);
        /**
         Releases present after the repeated install.
         */
        const repeatedReleases = await readdir(releasesDirectoryOf(first.daemonDirectory,),);
        expect(repeatedReleases,).toEqual([first.releaseName,],);
      },
    },),
    it({
      name: 'a library that changed while the watcher did not gets a release of its own, so a running watcher keeps the one it started with',
      fn: async function changedLibrary() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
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
         Result of the first install.
         */
        const first = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath,
          libraryPath: await writeLibrary({ folder: work.path, },),
          nodePath: process.execPath,
        },);
        /**
         Result of installing the same watcher beside another library.
         */
        const second = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath,
          libraryPath: await writeLibrary({
            folder: work.path,
            content: 'another stand-in for the library file\n',
          },),
          nodePath: process.execPath,
        },);
        expect(second.releaseName,).not.toBe(first.releaseName,);
        expect(second.currentChanged,).toBe(true,);
        expect(second.removedReleaseNames,).toEqual([first.releaseName,],);
        expect(await readFile(
          join(
            second.releaseDirectory,
            NOTIFICATION_LIBRARY_FILE_NAME,
          ),
          'utf8',
        ),).toBe('another stand-in for the library file\n',);
      },
    },),
    it({
      name: 'a library that cannot be read is reported without creating a release',
      fn: async function missingLibrary() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
        ),);
        /**
         Absolute path that has no library file.
         */
        const missingLibraryPath = join(
          work.path,
          'does-not-exist.so',
        );
        /**
         Error from installing beside the missing library.
         */
        const error = await installErrorOf(async function missingLibraryInstall() {
          await installBuiltDaemonCopy({
            home: home.path,
            bundlePath: await writeBundle({
              folder: work.path,
              name: 'good.mjs',
              content: GOOD_BUNDLE,
            },),
            libraryPath: missingLibraryPath,
            nodePath: process.execPath,
          },);
        },);
        expect(error.message,).toContain('cannot read the built notification library',);
        expect(error.message,).toContain(missingLibraryPath,);
        /**
         Releases folder that must not exist.
         */
        const releasesPath = join(
          installedDaemonDirectory(home.path,),
          'releases',
        );
        /**
         What looking for it ends with.
         */
        const lookup = await rejectionOf(async function lookForReleases() {
          await lstat(releasesPath,);
        },);
        expect(lookup,).toBeInstanceOf(Error,);
      },
    },),
    it({
      name: 'installing changed bytes switches current in one link and removes the older release',
      fn: async function upgradeInstall() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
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
         Result of installing the first bundle.
         */
        const first = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath: firstBundle,
          libraryPath: await writeLibrary({ folder: work.path, },),
          nodePath: process.execPath,
        },);
        /**
         Result of replacing it with the second bundle.
         */
        const second = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath: secondBundle,
          libraryPath: await writeLibrary({ folder: work.path, },),
          nodePath: process.execPath,
        },);
        expect(second.releaseName,).not.toBe(first.releaseName,);
        expect(second.currentChanged,).toBe(true,);
        expect(second.previousTarget,).toBe(`releases/${first.releaseName}`,);
        expect(await readlink(second.currentLink,),).toBe(`releases/${second.releaseName}`,);
        /**
         Releases left after the switch.
         */
        const releasesAfterUpgrade = await readdir(releasesDirectoryOf(first.daemonDirectory,),);
        expect(releasesAfterUpgrade,).toEqual([second.releaseName,],);
        expect(second.removedReleaseNames,).toEqual([first.releaseName,],);
        expect(await currentLinkTargetOf(second.currentLink,),).toBe(`releases/${second.releaseName}`,);
      },
    },),
    it({
      name: 'a new copy that fails its start check leaves the old current copy running and names both the failure and the copy that remains',
      fn: async function failingUpgrade() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
        ),);
        /**
         Working first bundle path.
         */
        const goodBundle = await writeBundle({
          folder: work.path,
          name: 'good.mjs',
          content: GOOD_BUNDLE,
        },);
        /**
         Failing replacement bundle path.
         */
        const failingBundle = await writeBundle({
          folder: work.path,
          name: 'failing.mjs',
          content: OUTPUT_FAILURE_BUNDLE,
        },);
        /**
         Result of the working install.
         */
        const good = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath: goodBundle,
          libraryPath: await writeLibrary({ folder: work.path, },),
          nodePath: process.execPath,
        },);
        /**
         Error from trying to replace it with the failing copy.
         */
        const error = await installErrorOf(async function failingInstall() {
          await installBuiltDaemonCopy({
            home: home.path,
            bundlePath: failingBundle,
            libraryPath: await writeLibrary({ folder: work.path, },),
            nodePath: process.execPath,
          },);
        },);
        expect(error.name,).toBe('InstalledCopyError',);
        expect(error.message,).toContain('did not start with',);
        expect(error.message,).toContain('exited with status 3',);
        expect(error.message,).toContain('output: fixture-err',);
        expect(error.message,).toContain('fixture-out',);
        expect(error.message,).toContain(`current still points at releases/${good.releaseName}`,);
        expect(await readlink(good.currentLink,),).toBe(`releases/${good.releaseName}`,);
        expect(await readFile(good.installedBundlePath, 'utf8',),).toBe(GOOD_BUNDLE,);
        /**
         Releases left after the failed start check.
         */
        const releasesAfterFailure = await readdir(releasesDirectoryOf(good.daemonDirectory,),);
        expect(releasesAfterFailure,).toEqual([good.releaseName,],);
        expect((await readdir(good.daemonDirectory,)).toSorted(),).toEqual(['current', 'releases',],);
      },
    },),
    it({
      name: 'a first copy that fails its start check installs nothing and says no copy was installed before',
      fn: async function failingFirstInstall() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
        ),);
        /**
         Silent failing fixture bundle path.
         */
        const failingBundle = await writeBundle({
          folder: work.path,
          name: 'silent.mjs',
          content: SILENT_FAILURE_BUNDLE,
        },);
        /**
         Error from installing it into an empty home.
         */
        const error = await installErrorOf(async function failingInstall() {
          await installBuiltDaemonCopy({
            home: home.path,
            bundlePath: failingBundle,
            libraryPath: await writeLibrary({ folder: work.path, },),
            nodePath: process.execPath,
          },);
        },);
        /**
         Installed daemon directory of the disposable home.
         */
        const daemonDirectory = installedDaemonDirectory(home.path,);
        expect(error.message,).toContain('exited with status 2',);
        expect(error.message,).toContain('no copy was installed before this attempt',);
        /**
         Target of the absent current link.
         */
        const remainingTarget = await currentLinkTargetOf(currentReleaseLinkOf(daemonDirectory,),);
        expect(remainingTarget,).toBe(NO_CURRENT_TARGET,);
        /**
         Releases left after the failed first install.
         */
        const remainingReleases = await readdir(releasesDirectoryOf(daemonDirectory,),);
        expect(remainingReleases,).toEqual([],);
      },
    },),
    it({
      name: 'a copy that hangs is killed at its deadline and treated as a failed start',
      fn: async function hangingCopy() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
        ),);
        /**
         Hanging fixture bundle path.
         */
        const hangingBundle = await writeBundle({
          folder: work.path,
          name: 'hanging.mjs',
          content: HANGING_BUNDLE,
        },);
        /**
         Error from installing it with a short probe deadline.
         */
        const error = await installErrorOf(async function hangingInstall() {
          await installBuiltDaemonCopy({
            home: home.path,
            bundlePath: hangingBundle,
            libraryPath: await writeLibrary({ folder: work.path, },),
            nodePath: process.execPath,
            probeTimeoutMilliseconds: 100,
          },);
        },);
        expect(error.message,).toContain('timed out after 100 ms',);
        expect(error.message,).toContain('no copy was installed before this attempt',);
      },
    },),
    it({
      name: 'a copy that ends by a signal is reported by the signal name',
      fn: async function signalCopy() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
        ),);
        /**
         Self-signalling fixture bundle path.
         */
        const signalBundle = await writeBundle({
          folder: work.path,
          name: 'signal.mjs',
          content: SIGNAL_BUNDLE,
        },);
        /**
         Error from installing it.
         */
        const error = await installErrorOf(async function signalInstall() {
          await installBuiltDaemonCopy({
            home: home.path,
            bundlePath: signalBundle,
            libraryPath: await writeLibrary({ folder: work.path, },),
            nodePath: process.execPath,
          },);
        },);
        expect(error.message,).toContain('ended by signal SIGTERM',);
      },
    },),
    it({
      name: 'a missing node executable fails the start check without changing the installation',
      fn: async function missingNode() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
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
         Node path that does not exist in the disposable home.
         */
        const missingNodePath = join(home.path, 'no-such-node',);
        /**
         Error from installing with the missing node path.
         */
        const error = await installErrorOf(async function missingNodeInstall() {
          await installBuiltDaemonCopy({
            home: home.path,
            bundlePath: goodBundle,
            libraryPath: await writeLibrary({ folder: work.path, },),
            nodePath: missingNodePath,
          },);
        },);
        expect(error.message,).toContain('could not start:',);
        expect(error.message,).toContain(missingNodePath,);
      },
    },),
    it({
      name: 'a bundle path that cannot be read is reported without creating a release',
      fn: async function missingBundle() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
        ),);
        /**
         Absolute path that has no bundle file.
         */
        const missingBundlePath = join(
          work.path,
          'does-not-exist.mjs',
        );
        /**
         Error from installing the missing bundle.
         */
        const error = await installErrorOf(async function missingBundleInstall() {
          await installBuiltDaemonCopy({
            home: home.path,
            bundlePath: missingBundlePath,
            libraryPath: await writeLibrary({ folder: work.path, },),
            nodePath: process.execPath,
          },);
        },);
        expect(error.message,).toContain('cannot read the built watcher bundle',);
        expect(error.message,).toContain(missingBundlePath,);
        /**
         Installed daemon directory of the disposable home.
         */
        const daemonDirectory = installedDaemonDirectory(home.path,);
        /**
         Releases folder that must not exist.
         */
        const releasesPath = join(daemonDirectory, 'releases',);
        await expect(lstat(releasesPath,),).rejects.toThrow();
      },
    },),
    it({
      name: 'runs the start check with every writable path and its bus address inside a disposable probe folder and the hook run mode end',
      fn: async function probePathGuard() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
        ),);
        /**
         Fixture bundle that checks its probe environment before exiting.
         */
        const guardBundle = await writeBundle({
          folder: work.path,
          name: 'probe-guard.mjs',
          content: PROBE_PATHS_GUARD_BUNDLE,
        },);
        /**
         Result of installing a bundle that passes that check.
         */
        const result = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath: guardBundle,
          libraryPath: await writeLibrary({ folder: work.path, },),
          nodePath: process.execPath,
        },);
        expect(result.currentChanged,).toBe(true,);
        expect(await readlink(result.currentLink,),).toBe(`releases/${result.releaseName}`,);
      },
    },),
    it({
      name: 'a regular file already at current is replaced by the link, and an older release is kept only when removing it fails',
      fn: async function replacesCurrentFileAndReportsRemovalWarning() {
        await using home = await disposableHome();
        await using work = await mkdtempDisposable(join(
          scratchRoot(),
          'claude-cpu-cap-install-source-',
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
         Installed daemon directory of the disposable home.
         */
        const daemonDirectory = installedDaemonDirectory(home.path,);
        await mkdir(daemonDirectory, { recursive: true, },);
        await writeFile(currentReleaseLinkOf(daemonDirectory,), 'hand made',);
        /**
         Result of installing over the regular file.
         */
        const first = await installBuiltDaemonCopy({
          home: home.path,
          bundlePath: firstBundle,
          libraryPath: await writeLibrary({ folder: work.path, },),
          nodePath: process.execPath,
        },);
        expect(first.previousTarget,).toBeUndefined();
        expect(first.currentChanged,).toBe(true,);
        expect(await readlink(first.currentLink,),).toBe(`releases/${first.releaseName}`,);
        if (process.getuid?.() !== 0) {
          await chmod(first.releaseDirectory, 0o500,);
          /**
           Result of installing the second bundle while the old release cannot be removed.
           */
          const second = await installBuiltDaemonCopy({
            home: home.path,
            bundlePath: secondBundle,
            libraryPath: await writeLibrary({ folder: work.path, },),
            nodePath: process.execPath,
          },);
          await chmod(first.releaseDirectory, 0o755,);
          expect(second.currentChanged,).toBe(true,);
          expect(second.removedReleaseNames,).toEqual([],);
          expect(second.removalWarnings.length,).toBe(1,);
          expect(second.removalWarnings[0],).toContain(`could not remove older release ${first.releaseDirectory}`,);
          expect(await readlink(second.currentLink,),).toBe(`releases/${second.releaseName}`,);
        }
      },
    },),
  ],
},);
