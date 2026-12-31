/**
 The Android NDK the player is built with: the highest version GitHub's machines carry, by the owner's rule of 2026-12-31
 (`doc/decision/the-android-ndk-is-the-highest-one-on-githubs-machines.md`). No file of the repository names a version.

 On one of GitHub's machines that NDK is linked into the SDK `chromapm` installed, so nothing is downloaded. On any other
 computer GitHub's published list of what its newest Ubuntu machine carries names the version, and Google's own program
 installs it.

 Imports only `node:` modules and sibling files that do, because workflow steps run it with the runner's own Node.

 @module
 */

import {
  access,
  mkdir,
  readdir,
  symlink,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  runProgram,
  say,
} from './github-actions-step-support.ts';

//region Versions

/**
 The folder of an Android SDK that holds its NDKs, each under its version.
 */
const NDK_FOLDER = 'ndk';

/**
 The file every NDK carries and no half-written one does until its end, by which the app's own build steps know one too.
 */
const NDK_MARK = join(
  'meta',
  'abis.json',
);

/**
 The highest of some versions, by their numbers, as the app's build steps and cargo-ndk order them.

 @param versions - the versions

 @returns the highest one, or nothing for an empty list

 @example
 ```ts
 highestOf(['29.0.1', '30.0.1']); // { present: true, value: '30.0.1' }
 ```
 */
function highestOf(versions: readonly string[],): Absence<string> {
  /**
   The last one in order.
   */
  const highest = versions.toSorted(function byNumbers(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(
      right,
      'en',
      { numeric: true, },
    );
  },)
    .at(-1,);
  return highest === undefined ? NOTHING_FOUND : present(highest,);
}

/**
 Whether a file or folder could not be read because it is not there.

 @param error - what the read threw

 @returns whether it is that

 @example
 ```ts
 isAbsent(new Error('other')); // false
 ```
 */
function isAbsent(error: unknown,): boolean {
  if (!Error.isError(error,)) return false;
  return ('code' in error) && (error.code === 'ENOENT');
}

/**
 The names in one folder, or none when it is absent.

 @param folder - the folder

 @returns the names

 @example
 ```ts
 await namesIn('/usr/local/lib/android/sdk/ndk');
 ```
 */
async function namesIn(folder: string,): Promise<readonly string[]> {
  try {
    return await readdir(folder,);
  }
  catch (error) {
    if (isAbsent(error,)) return [];
    throw error;
  }
}

/**
 The highest NDK one Android SDK holds.

 @param sdk - the SDK's folder

 @returns its version, or nothing when the SDK holds none

 @example
 ```ts
 await highestNdkIn('/usr/local/lib/android/sdk');
 ```
 */
export async function highestNdkIn(sdk: string,): Promise<Absence<string>> {
  /**
   The folder of its NDKs.
   */
  const folder = join(
    sdk,
    NDK_FOLDER,
  );
  /**
   Each name, with whether a whole NDK stands under it.
   */
  const found = await Promise.all((await namesIn(folder,)).map(async function lookAt(name: string,): Promise<readonly string[]> {
    try {
      await access(join(
        folder,
        name,
        NDK_MARK,
      ),);
      return [name,];
    }
    catch (error) {
      if (isAbsent(error,)) return [];
      throw error;
    }
  },),);
  return highestOf(found.flat(),);
}

//endregion Versions

//region GitHub's published list

/**
 Where GitHub publishes each version of its machines, the newest first.
 */
export const MACHINE_RELEASES_ADDRESS = 'https://api.github.com/repos/actions/runner-images/releases?per_page=50';

/**
 How the name of an Ubuntu machine starts, before its number.
 */
const UBUNTU = 'ubuntu';

/**
 The first cell of the row that lists the NDKs.
 */
const NDK_ROW = 'NDK';

/**
 A JSON value's fields, or none when it is no object.

 @param value - the value

 @returns its fields

 @example
 ```ts
 fieldsOf(1); // {}
 ```
 */
function fieldsOf(value: unknown,): Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null) ? Object.fromEntries(Object.entries(value,),) : {};
}

/**
 A JSON value's entries, or none when it is no list.

 @param value - the value

 @returns its entries

 @example
 ```ts
 entriesOf('text'); // []
 ```
 */
function entriesOf(value: unknown,): readonly unknown[] {
  return Array.isArray(value,) ? value : [];
}

/**
 The number of an Ubuntu machine, from the tag of one of its releases.

 @param tag - the tag, such as `ubuntu26/20261220.41`

 @returns the number, or nothing for a tag of another machine or a draft without a tag

 @example
 ```ts
 ubuntuNumberOf('ubuntu26/20261220.41'); // { present: true, value: 26 }
 ```
 */
function ubuntuNumberOf(tag: unknown,): Absence<number> {
  if (((typeof tag) !== 'string') || (!tag.startsWith(UBUNTU,))) return NOTHING_FOUND;
  /**
   What stands between the name and the slash: digits alone for the usual machine, more for one of another kind.
   */
  const number = Number(tag.slice(
    UBUNTU.length,
    tag.indexOf('/',),
  ),);
  return Number.isInteger(number,) ? present(number,) : NOTHING_FOUND;
}

/**
 The address of the list of what GitHub's newest Ubuntu machine carries.

 @param releases - the parsed answer of {@link MACHINE_RELEASES_ADDRESS}

 @returns the address, or nothing when no finished release of an Ubuntu machine carries a list

 @example
 ```ts
 newestMachineListOf(await (await fetch(MACHINE_RELEASES_ADDRESS)).json());
 ```
 */
export function newestMachineListOf(releases: unknown,): Absence<string> {
  /**
   Each finished release of an Ubuntu machine that carries a list, in GitHub's order.
   */
  const lists = entriesOf(releases,)
    .flatMap(function listOf(release: unknown,): readonly {
      readonly number: number;
      readonly address: string;
    }[] {
      /**
       The release's fields.
       */
      const {
        tag_name: tag,
        prerelease,
        assets,
      } = fieldsOf(release,);
      /**
       The number of its machine.
       */
      const number = ubuntuNumberOf(tag,);
      if ((!number.present) || (prerelease === true)) return [];
      return entriesOf(assets,)
        .flatMap(function addressOf(asset: unknown,): readonly {
          readonly number: number;
          readonly address: string;
        }[] {
          /**
           The file's fields.
           */
          const {
            name,
            browser_download_url: address,
          } = fieldsOf(asset,);
          return (name === `internal.${UBUNTU}${String(number.value,)}.json`) && ((typeof address) === 'string')
            ? [{
              number: number.value,
              address,
            },]
            : [];
        },);
    },);
  /**
   The highest Ubuntu among them.
   */
  const newest = Math.max(...lists.map(function numberOf({ number, },): number {
    return number;
  },),);
  /**
   Its first list, which is its newest.
   */
  const list = lists.find(function isNewest({ number, },): boolean {
    return number === newest;
  },);
  return list === undefined ? NOTHING_FOUND : present(list.address,);
}

/**
 Whether a text is a version: numbers with dots between them.

 @param text - the text

 @returns whether it is one

 @example
 ```ts
 isVersion('30.0.16248370'); // true
 ```
 */
function isVersion(text: string,): boolean {
  return text.split('.',)
    .every(function isNumber(part: string,): boolean {
      return (part !== '') && Number.isInteger(Number(part,),);
    },);
}

/**
 The highest NDK a machine carries, from GitHub's published list.

 The list is a tree of headings and tables. One table row reads `NDK|27.3.13750724 (default)<br>29.0.14206865`.

 @param list - the parsed list

 @returns the version, or nothing when no row lists NDKs

 @example
 ```ts
 ndkOfMachineList({ Rows: ['NDK|27.3.1 (default)<br>30.0.1'] }); // { present: true, value: '30.0.1' }
 ```
 */
export function ndkOfMachineList(list: unknown,): Absence<string> {
  /**
   The values still to look at.
   */
  const pending: unknown[] = [list,];
  /**
   The versions found.
   */
  const versions: string[] = [];
  while (pending.length > 0) {
    /**
     The next value.
     */
    const value = pending.pop();
    if ((typeof value) === 'string') {
      /**
       The row's cells.
       */
      const [
        name = '',
        cell = '',
      ] = value.split('|',);
      if (name.trim() === NDK_ROW) {
        versions.push(...cell.split('<br>',)
          .map(function versionOf(entry: string,): string {
            /**
             The version, and after a space what is said about it.
             */
            const [version = '',] = entry.trim()
              .split(' ',);
            return version;
          },)
          .filter(isVersion,),);
      }
      continue;
    }
    /**
     The value's parts, none for a number or a truth value.
     */
    const parts = fieldsOf(value,);
    pending.push(...Object.values(parts,),);
  }
  return highestOf(versions,);
}

//endregion GitHub's published list

//region Giving an SDK its NDK

/**
 Puts the highest NDK of GitHub's machines into an Android SDK.

 @param sdk - the SDK `chromapm` installed

 @param machineSdk - the SDK of the GitHub machine this runs on, left out on any other computer

 @param readJson - reads one address of GitHub

 @param install - installs one package of Google's repository into the SDK, such as `ndk/30.0.1`

 @param print - where what it did is said

 @returns the version the SDK is built with now

 @throws {@link Error} When GitHub names no NDK and the SDK holds none

 @example
 ```ts
 await giveTheSdkItsNdk({ sdk: '/store/android-sdk', machineSdk: '/usr/local/lib/android/sdk', readJson, install, print });
 ```
 */
export async function giveTheSdkItsNdk({
  sdk,
  machineSdk,
  readJson,
  install,
  print,
}: {
  readonly sdk: string;
  readonly machineSdk?: string;
  readonly readJson: (address: string,) => Promise<unknown>;
  readonly install: (androidPackage: string,) => Promise<void>;
  readonly print: (line: string,) => void;
},): Promise<string> {
  /**
   The highest NDK of the machine itself.
   */
  const ofMachine = machineSdk === undefined ? NOTHING_FOUND : await highestNdkIn(machineSdk,);
  if (ofMachine.present && (machineSdk !== undefined)) {
    /**
     The folder of the SDK's NDKs.
     */
    const folder = join(
      sdk,
      NDK_FOLDER,
    );
    await mkdir(
      folder,
      { recursive: true, },
    );
    if (!(await namesIn(folder,)).includes(ofMachine.value,)) {
      await symlink(
        join(
          machineSdk,
          NDK_FOLDER,
          ofMachine.value,
        ),
        join(
          folder,
          ofMachine.value,
        ),
      );
    }
    print(`Android NDK ${ofMachine.value}, the highest on this machine`,);
    return ofMachine.value;
  }
  /**
   The highest NDK the SDK already holds.
   */
  const held = await highestNdkIn(sdk,);
  try {
    /**
     Where the newest machine's list is.
     */
    const address = newestMachineListOf(await readJson(MACHINE_RELEASES_ADDRESS,),);
    if (!address.present) throw new Error(`${MACHINE_RELEASES_ADDRESS} names no list of an Ubuntu machine`,);
    /**
     The highest NDK in it.
     */
    const listed = ndkOfMachineList(await readJson(address.value,),);
    if (!listed.present) throw new Error(`${address.value} lists no NDK`,);
    if (held.present && (held.value === listed.value)) {
      print(`Android NDK ${listed.value}, the highest on GitHub's machines, is already here`,);
      return listed.value;
    }
    await install(`${NDK_FOLDER}/${listed.value}`,);
    print(`Android NDK ${listed.value}, the highest on GitHub's machines, is installed`,);
    return listed.value;
  }
  catch (error) {
    // A computer without a network still builds with the NDK it has.
    if (!held.present) throw error;
    print(`Android NDK ${held.value} stays, because GitHub's highest one could not be read or installed: ${String(error,)}`,);
    return held.value;
  }
}

/**
 The folder of an Android SDK that holds Google's command-line programs, each version under its number.
 */
const COMMAND_LINE_TOOLS_FOLDER = 'cmdline-tools';

/**
 {@link giveTheSdkItsNdk} with the real network and Google's own installer.

 @param sdk - the SDK `chromapm` installed

 @param environment - the environment this runs in: on a GitHub machine its `ANDROID_HOME` names the machine's own SDK until
 a step replaces it, and `GITHUB_TOKEN` lifts GitHub's limit for anonymous readers

 @returns the version the SDK is built with now

 @throws {@link Error} When GitHub names no NDK and the SDK holds none

 @example
 ```ts
 await giveTheSdkGithubsNdk({ sdk: '/store/android-sdk/24.0', environment: process.env });
 ```
 */
export async function giveTheSdkGithubsNdk({
  sdk,
  environment,
}: {
  readonly sdk: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
},): Promise<string> {
  /**
   What this needs of the environment.
   */
  const {
    ANDROID_HOME: machineSdk = '',
    GITHUB_ACTIONS: onGithub = '',
    GITHUB_TOKEN: token = '',
  } = environment;
  /**
   Whether a GitHub machine's own SDK is there beside the installed one.
   */
  const hasMachineSdk = (onGithub === 'true')
    && (machineSdk !== '')
    && (machineSdk !== sdk);
  return await giveTheSdkItsNdk({
    sdk,
    ...(hasMachineSdk ? { machineSdk, } : {}),
    readJson: async function readJson(address: string,): Promise<unknown> {
      /**
       GitHub's answer.
       */
      const response = await fetch(
        address,
        { headers: token === '' ? {} : { authorization: `Bearer ${token}`, }, },
      );
      if (!response.ok) throw new Error(`${address} answered ${String(response.status,)}`,);
      return await response.json();
    },
    install: async function installPackage(androidPackage: string,): Promise<void> {
      /**
       The versions of the command-line programs the SDK holds.
       */
      const held = await namesIn(join(
        sdk,
        COMMAND_LINE_TOOLS_FOLDER,
      ),);
      /**
       The newest of them.
       */
      const tools = highestOf(held,);
      if (!tools.present) throw new Error(`${sdk} holds no ${COMMAND_LINE_TOOLS_FOLDER}; run \`chromapm install\` first`,);
      /**
       How Google's installer ended.
       */
      const { status, } = await runProgram({
        file: join(
          sdk,
          COMMAND_LINE_TOOLS_FOLDER,
          tools.value,
          'bin',
          'android',
        ),
        args: [
          'sdk',
          'install',
          androidPackage,
        ],
        cwd: sdk,
        env: {
          ...environment,
          ANDROID_HOME: sdk,
          ANDROID_SDK_ROOT: sdk,
        },
      },);
      if (status !== 0) throw new Error(`installing ${androidPackage} ended with status ${String(status,)}`,);
    },
    print: say,
  },);
}

//endregion Giving an SDK its NDK
