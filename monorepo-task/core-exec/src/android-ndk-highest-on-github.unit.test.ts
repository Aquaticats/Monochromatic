/**
 Controls for the rule that the player is built with the highest Android NDK of GitHub's machines.

 The machine list keeps the row GitHub published for its Ubuntu machine on 2026-12-20, in a tree cut down to that row. The
 versions of the made-up SDKs mean nothing.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  mkdir,
  realpath,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  giveTheSdkItsNdk,
  highestNdkIn,
  MACHINE_RELEASES_ADDRESS,
  ndkOfMachineList,
  newestMachineListOf,
} from '../dist/final/node/ci-push-checks-android-app-testing.mjs';

//region Fixtures

/**
 A low, a middle and a high version. By their letters alone the low one would come last.
 */
const [LOW, MIDDLE, HIGH,] = ['9.0.1', '29.0.14206865', '30.0.16248370',] as const;

/**
 Where the made-up machine's list is.
 */
const LIST_ADDRESS = 'https://example.invalid/internal.ubuntu26.json';

/**
 GitHub's list with one NDK row.

 @param row - the row

 @returns the parsed list

 @example
 ```ts
 machineList('NDK|30.0.1');
 ```
 */
function machineList(row: string,): unknown {
  return {
    NodeType: 'HeaderNode',
    Title: 'Ubuntu 26.04',
    Children: [
      { NodeType: 'ToolVersionNode', ToolName: 'Bash', Version: '5.3', },
      { NodeType: 'TableNode', Headers: 'Package Name|Version', Rows: ['CMake|4.1.2', row, 'ANDROID_NDK|/usr/local/lib/android/sdk/ndk/99.0.1',], },
    ],
  };
}

/**
 One release of a machine, as GitHub's listing gives it.

 @param tag - the release's tag

 @param asset - the name of its one file

 @param address - where that file is

 @param prerelease - whether it is unfinished

 @returns the release

 @example
 ```ts
 release({ tag: 'ubuntu26/1', asset: 'internal.ubuntu26.json', address: LIST_ADDRESS });
 ```
 */
function release({
  tag,
  asset,
  address,
  prerelease = false,
}: {
  readonly tag: string;
  readonly asset: string;
  readonly address: string;
  readonly prerelease?: boolean;
},): unknown {
  return {
    tag_name: tag,
    prerelease,
    assets: [{ name: asset, browser_download_url: address, },],
  };
}

/**
 Makes an SDK that holds whole NDKs.

 @param sdk - the SDK's folder

 @param versions - the NDKs

 @example
 ```ts
 await makeSdk({ sdk: '/tmp/sdk', versions: ['30.0.1'] });
 ```
 */
async function makeSdk({
  sdk,
  versions,
}: {
  readonly sdk: string;
  readonly versions: readonly string[];
},): Promise<void> {
  await Promise.all(versions.map(async function makeNdk(version,) {
    const meta = join(sdk, 'ndk', version, 'meta',);
    await mkdir(meta, { recursive: true, },);
    await writeFile(join(meta, 'abis.json',), '{}',);
  },),);
}

/**
 Gives a made-up SDK its NDK.

 @param held - the NDKs it holds

 @param machine - the NDKs of the GitHub machine, left out on another computer

 @param listed - GitHub's NDK row, left out when GitHub cannot be reached

 @returns the version it took, what was installed and said, and where each NDK of the SDK really is

 @example
 ```ts
 await give({ held: [], machine: ['30.0.1'] });
 ```
 */
async function give({
  held,
  machine,
  listed,
}: {
  readonly held: readonly string[];
  readonly machine?: readonly string[];
  readonly listed?: string;
},) {
  await using folder = await usingTempDirectory({ prefix: 'highest-ndk-', },);
  const sdk = join(folder.path, 'ours',);
  const machineSdk = join(folder.path, 'machine',);
  await makeSdk({ sdk, versions: held, },);
  await makeSdk({ sdk: machineSdk, versions: machine ?? [], },);
  const installed: string[] = [];
  const said: string[] = [];
  const version = await giveTheSdkItsNdk({
    sdk,
    ...(machine === undefined ? {} : { machineSdk, }),
    readJson: async function answer(address,) {
      if (listed === undefined) throw new Error('no network',);
      return address === MACHINE_RELEASES_ADDRESS
        ? [release({ tag: 'ubuntu26/20261220.41', asset: 'internal.ubuntu26.json', address: LIST_ADDRESS, },),]
        : machineList(listed,);
    },
    install: async function install(androidPackage,) {
      installed.push(androidPackage,);
    },
    print: function keep(line,) {
      said.push(line,);
    },
  },);
  const highest = await highestNdkIn(sdk,);
  return {
    version,
    installed,
    said,
    highest,
    fromMachine: highest.present
      && (await realpath(join(sdk, 'ndk', highest.value,),)).startsWith(await realpath(folder.path,),)
      && (await realpath(join(sdk, 'ndk', highest.value,),)).includes('/machine/',),
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: highestNdkIn.name,
      children: [
        it({
          name: 'takes the highest number, not the last name, and passes over a half-written one',
          fn: async () => {
            await using folder = await usingTempDirectory({ prefix: 'ndks-of-an-sdk-', },);
            expect(await highestNdkIn(folder.path,),).toStrictEqual({ present: false, },);
            await makeSdk({ sdk: folder.path, versions: [LOW, MIDDLE,], },);
            await mkdir(join(folder.path, 'ndk', HIGH,), { recursive: true, },);
            expect(await highestNdkIn(folder.path,),).toStrictEqual({ present: true, value: MIDDLE, },);
          },
        },),
      ],
    },),
    describe({
      name: newestMachineListOf.name,
      children: [
        it({
          name: 'takes the newest finished list of the highest Ubuntu, and none of another machine',
          fn: async () => {
            const other = 'https://example.invalid/other';
            expect(newestMachineListOf([
              release({ tag: 'win25/1', asset: 'internal.win25.json', address: other, },),
              release({ tag: 'ubuntu26-arm64/9', asset: 'internal.ubuntu26-arm64.json', address: other, },),
              release({ tag: 'ubuntu24/9', asset: 'internal.ubuntu24.json', address: other, },),
              release({ tag: 'ubuntu26/3', asset: 'internal.ubuntu26.json', address: other, prerelease: true, },),
              release({ tag: 'ubuntu26/2', asset: 'internal.ubuntu26.json', address: LIST_ADDRESS, },),
              release({ tag: 'ubuntu26/1', asset: 'internal.ubuntu26.json', address: other, },),
            ],),).toStrictEqual({ present: true, value: LIST_ADDRESS, },);
            /**
             A finished release without a list.
             */
            const withoutList = release({ tag: 'ubuntu26/1', asset: 'sbom.zip', address: other, },);
            for (const nothing of [[], {}, [withoutList,],])
              expect(newestMachineListOf(nothing,),).toStrictEqual({ present: false, },);
          },
        },),
      ],
    },),
    describe({
      name: ndkOfMachineList.name,
      children: [
        it({
          name: 'reads the highest version of the NDK row and no path of another row',
          fn: async () => {
            const listed = machineList(`NDK|27.3.13750724 (default)<br>${MIDDLE}<br>${HIGH}`,);
            expect(ndkOfMachineList(listed,),).toStrictEqual({ present: true, value: HIGH, },);
            const unlisted = machineList('Java|25',);
            expect(ndkOfMachineList(unlisted,),).toStrictEqual({ present: false, },);
          },
        },),
      ],
    },),
    describe({
      name: giveTheSdkItsNdk.name,
      children: [
        it({
          name: 'links the highest one of a GitHub machine and downloads nothing',
          fn: async () => {
            const given = await give({ held: [], machine: [LOW, HIGH, MIDDLE,], },);
            expect(given.version,).toBe(HIGH,);
            expect(given.highest,).toStrictEqual({ present: true, value: HIGH, },);
            expect(given.fromMachine,).toBe(true,);
            expect(given.installed,).toStrictEqual([],);
            expect(given.said.join('\n',),).toContain(HIGH,);
          },
        },),
        it({
          name: 'installs the listed one where the machine carries none, and nothing when it is here',
          fn: async () => {
            const listed = `NDK|${MIDDLE}<br>${HIGH}`;
            const onAnyComputer = await give({ held: [MIDDLE,], listed, },);
            const onAMachineWithoutOne = await give({ held: [MIDDLE,], listed, machine: [], },);
            for (const given of [onAnyComputer, onAMachineWithoutOne,]) {
              expect(given.version,).toBe(HIGH,);
              expect(given.installed,).toStrictEqual([`ndk/${HIGH}`,],);
            }
            const again = await give({ held: [HIGH,], listed: `NDK|${HIGH}`, },);
            expect(again.version,).toBe(HIGH,);
            expect(again.installed,).toStrictEqual([],);
          },
        },),
        it({
          name: 'keeps the one it has without a network, and fails when it has none',
          fn: async () => {
            const kept = await give({ held: [MIDDLE,], },);
            expect(kept.version,).toBe(MIDDLE,);
            expect(kept.said.join('\n',),).toContain('no network',);
            let caught: unknown;
            try {
              await give({ held: [], },);
            }
            catch (error) {
              caught = error;
            }
            expect(String(caught,),).toContain('no network',);
          },
        },),
      ],
    },),
  ],
},);
