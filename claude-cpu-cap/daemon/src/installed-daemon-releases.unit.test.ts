import {
  lstat,
  mkdir,
  mkdtempDisposable,
  readlink,
  readdir,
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
  CURRENT_RELEASE_LINK_NAME,
  currentLinkTargetOf,
  DAEMON_BUNDLE_FILE_NAME,
  currentReleaseLinkOf,
  currentLinkTargetFor,
  NO_CURRENT_TARGET,
  NOTIFICATION_LIBRARY_FILE_NAME,
  placeRelease,
  pointCurrentAt,
  removeOtherReleases,
} from '../dist/final/node/index.mjs';

/**
 Runs a call that must reject and returns what it rejected with.

 @param run - call expected to reject

 @returns rejection value, or undefined when the call resolved
 */
async function rejectionOf(promise: Promise<unknown>,): Promise<unknown> {
  try {
    await promise;
  } catch (error) {
    return error;
  }
  return undefined;
}

/**
 Creates a disposable folder for one release-directory test.

 @returns disposable folder with a `path` field
 */
async function disposableFolder() {
  return await mkdtempDisposable(join(
    scratchRoot(),
    'claude-cpu-cap-releases-',
  ),);
}

/**
 A small release bundle for conflict fixtures.
 */
const BUNDLE_TEXT = 'export const value = 1;\n';

/**
 A stand-in for the notification library's bytes: nothing here opens it.
 */
const LIBRARY_TEXT = 'a stand-in for the library file\n';

await describe({
  name: 'installed-daemon-releases',
  children: [
    it({
      name: 'refuses a release path that is a regular file, a folder without the bundle, one holding other bytes and one holding another library',
      fn: async function conflictingReleases() {
        await using folder = await disposableFolder();
        /**
         Directory holding test releases.
         */
        const releasesDirectory = join(
          folder.path,
          'releases',
        );
        await mkdir(releasesDirectory,);
        /**
         Release name derived from the fixture bytes.
         */
        const name = 'release-name';
        /**
         Path of the release under test.
         */
        const releasePath = join(
          releasesDirectory,
          name,
        );
        await writeFile(releasePath, 'not a directory',);
        /**
         Rejection from a release path that is a regular file.
         */
        const fileAtRelease = await rejectionOf(placeRelease({
          releasesDirectory,
          releaseName: name,
          bundle: Buffer.from(BUNDLE_TEXT,),
          library: Buffer.from(LIBRARY_TEXT,),
        },),);
        expect(fileAtRelease,).toBeInstanceOf(Error,);
        await rm(releasePath,);
        await mkdir(releasePath,);
        /**
         Rejection from a release folder missing its bundle.
         */
        const missingBundle = await rejectionOf(placeRelease({
          releasesDirectory,
          releaseName: name,
          bundle: Buffer.from(BUNDLE_TEXT,),
          library: Buffer.from(LIBRARY_TEXT,),
        },),);
        expect(missingBundle,).toBeInstanceOf(Error,);
        await writeFile(join(releasePath, DAEMON_BUNDLE_FILE_NAME,), 'other bytes',);
        /**
         Rejection from a release folder holding other bytes.
         */
        const otherBytes = await rejectionOf(placeRelease({
          releasesDirectory,
          releaseName: name,
          bundle: Buffer.from(BUNDLE_TEXT,),
          library: Buffer.from(LIBRARY_TEXT,),
        },),);
        expect(otherBytes,).toBeInstanceOf(Error,);
        await writeFile(join(releasePath, DAEMON_BUNDLE_FILE_NAME,), BUNDLE_TEXT,);
        /**
         Rejection from a release folder that holds the bundle without its library.
         */
        const missingLibrary = await rejectionOf(placeRelease({
          releasesDirectory,
          releaseName: name,
          bundle: Buffer.from(BUNDLE_TEXT,),
          library: Buffer.from(LIBRARY_TEXT,),
        },),);
        expect(missingLibrary,).toBeInstanceOf(Error,);
        await writeFile(join(releasePath, NOTIFICATION_LIBRARY_FILE_NAME,), 'another library',);
        /**
         Rejection from a release folder holding another library.
         */
        const otherLibrary = await rejectionOf(placeRelease({
          releasesDirectory,
          releaseName: name,
          bundle: Buffer.from(BUNDLE_TEXT,),
          library: Buffer.from(LIBRARY_TEXT,),
        },),);
        expect(otherLibrary,).toBeInstanceOf(Error,);
        await writeFile(join(releasePath, NOTIFICATION_LIBRARY_FILE_NAME,), LIBRARY_TEXT,);
        expect(await placeRelease({
          releasesDirectory,
          releaseName: name,
          bundle: Buffer.from(BUNDLE_TEXT,),
          library: Buffer.from(LIBRARY_TEXT,),
        },),).toBe(false,);
      },
    },),
    it({
      name: 'replaces current with a sibling link in one rename and removes a stale sibling link first',
      fn: async function switchesCurrentLink() {
        await using folder = await disposableFolder();
        /**
         Directory holding releases and the current link.
         */
        const daemonDirectory = folder.path;
        await mkdir(join(daemonDirectory, 'releases', 'one',), { recursive: true, },);
        /**
         Stale sibling link left by a crashed switch.
         */
        const staleSibling = join(
          daemonDirectory,
          `.${CURRENT_RELEASE_LINK_NAME}.${String(process.pid,)}.link`,
        );
        await writeFile(staleSibling, 'stale',);
        expect(await pointCurrentAt({
          daemonDirectory,
          releaseName: 'one',
        },),).toBe('releases/one',);
        /**
         Path of the current link.
         */
        const currentPath = join(daemonDirectory, CURRENT_RELEASE_LINK_NAME,);
        /**
         Target the switch wrote into the link.
         */
        const switchedTarget = await readlink(currentPath,);
        expect(switchedTarget,).toBe('releases/one',);
        /**
         Result of looking for the stale sibling after the switch.
         */
        const staleLookup = await rejectionOf(lstat(staleSibling,),);
        expect(staleLookup,).toBeInstanceOf(Error,);
        expect(currentLinkTargetFor('one',),).toBe('releases/one',);
        /**
         Link target read through the sentinel-returning helper.
         */
        const target = await currentLinkTargetOf(currentPath,);
        expect(target,).toBe('releases/one',);
      },
    },),
    it({
      name: 'reports an existing directory at current as no target and cleans up the sibling link when the rename fails',
      fn: async function failedCurrentSwitch() {
        await using folder = await disposableFolder();
        /**
         Directory holding the blocked current path.
         */
        const daemonDirectory = folder.path;
        /**
         Directory placed where the link should go.
         */
        const blockingCurrent = join(
          daemonDirectory,
          CURRENT_RELEASE_LINK_NAME,
        );
        await mkdir(blockingCurrent,);
        expect(await currentLinkTargetOf(blockingCurrent,),).toBe(NO_CURRENT_TARGET,);
        /**
         Rejection from a switch blocked by the directory.
         */
        const blockedSwitch = await rejectionOf(pointCurrentAt({
          daemonDirectory,
          releaseName: 'one',
        },),);
        expect(blockedSwitch,).toBeInstanceOf(Error,);
        /**
         Stale sibling path the failed switch must remove.
         */
        const staleSibling = join(
          daemonDirectory,
          `.${CURRENT_RELEASE_LINK_NAME}.${String(process.pid,)}.link`,
        );
        /**
         Result of looking for the sibling the failed switch must remove.
         */
        const staleLookup = await rejectionOf(lstat(staleSibling,),);
        expect(staleLookup,).toBeInstanceOf(Error,);
        /**
         Metadata of the blocking dir at current.
         */
        const blockingStats = await lstat(blockingCurrent,);
        expect(blockingStats.isDirectory(),).toBe(true,);
      },
    },),
    it({
      name: 'removes older release directories, keeps the selected release and ignores files directly in releases',
      fn: async function removesOlderReleases() {
        await using folder = await disposableFolder();
        /**
         Directory holding test releases.
         */
        const releasesDirectory = join(
          folder.path,
          'releases',
        );
        await mkdir(join(releasesDirectory, 'keep',), { recursive: true, },);
        await mkdir(join(releasesDirectory, 'older',), { recursive: true, },);
        await writeFile(join(releasesDirectory, 'note',), 'leave me',);
        /**
         Removal result of the call.
         */
        const cleanup = await removeOtherReleases({
          releasesDirectory,
          keepName: 'keep',
        },);
        expect(cleanup.removed,).toEqual(['older',],);
        expect(cleanup.warnings,).toEqual([],);
        expect((await readdir(releasesDirectory,)).toSorted(),).toEqual(['keep', 'note',],);
      },
    },),
    it({
      name: 'names the current link inside the installed daemon folder',
      fn: async function namesCurrentLink() {
        expect(currentReleaseLinkOf('/d',),).toBe(`/d/${CURRENT_RELEASE_LINK_NAME}`,);
      },
    },),
  ],
},);
