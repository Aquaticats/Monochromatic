/**
 The JDK, Android SDK and Android NDK groups of the dev-tools recipe.

 The JDK and the Android SDK come from the lock rows `java` and `android-sdk`.
 The NDK has no lock row: the recipe resolves the highest version GitHub's
 newest Ubuntu machine lists and installs that through Google's own tool, as
 `prepare.android` does.

 @module
 */

import { componentLinesOf, } from './dev-tools-recipe-component-lines.ts';
import {
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_NODE_DIR,
  DEV_TOOLS_ROOT,
  DEV_TOOLS_RUSTUP_CARGO_HOME,
  DEV_TOOLS_RUSTUP_HOME,
} from './dev-tools-recipe-paths.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';
import type { DevToolsRecipeNeed, } from './dev-tools-recipe-systems.ts';
import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

/**
 The recipe pin fields the Android and Java groups read.
 */
export type DevToolsAndroidPins = Pick<DevToolsRecipePins, 'androidSdk' | 'java'>;

//region Constants

/**
 Where GitHub publishes each version of its Ubuntu machines, newest first.
 */
const MACHINE_RELEASES_ADDRESS = 'https://api.github.com/repos/actions/runner-images/releases?per_page=50';

/**
 Delimiter of the NDK version program's here-document.
 */
const NDK_VERSION_HEREDOC_END = 'MVM_ANDROID_NDK_VERSION_END';

/**
 Node program that reads GitHub's published list of what its newest Ubuntu
 machine carries and prints the highest NDK version.
 */
const NDK_VERSION_PROGRAM: readonly string[] = [
  `const address = ${JSON.stringify(MACHINE_RELEASES_ADDRESS)};`,
  'const response = await fetch(address, { headers: { "User-Agent": "mvm-dev-tools-recipe" } });',
  `if (!response.ok) throw new Error(\`GitHub answered \${response.status}\`);`,
  'const releases = await response.json();',
  'const lists = [];',
  'for (const release of releases) {',
  '  if (release.prerelease === true || typeof release.tag_name !== "string") continue;',
  '  if (!release.tag_name.startsWith("ubuntu")) continue;',
  '  const slash = release.tag_name.indexOf("/");',
  '  if (slash === -1) continue;',
  '  const number = Number(release.tag_name.slice("ubuntu".length, slash));',
  '  if (!Number.isInteger(number)) continue;',
  `  const name = \`internal.ubuntu\${number}.json\`;`,
  '  for (const asset of release.assets ?? []) {',
  '    if (asset.name === name && typeof asset.browser_download_url === "string") {',
  '      lists.push({ number, address: asset.browser_download_url });',
  '    }',
  '  }',
  '}',
  'if (lists.length === 0) throw new Error("GitHub lists no Ubuntu machine release");',
  'const newest = Math.max(...lists.map((list) => list.number));',
  'const listAddress = lists.find((list) => list.number === newest).address;',
  'const listResponse = await fetch(listAddress, { headers: { "User-Agent": "mvm-dev-tools-recipe" } });',
  `if (!listResponse.ok) throw new Error(\`GitHub answered \${listResponse.status}\`);`,
  'const pending = [await listResponse.json()];',
  'const versions = [];',
  'while (pending.length > 0) {',
  '  const value = pending.pop();',
  '  if (typeof value === "string") {',
  '    const [name = "", cell = ""] = value.split("|");',
  '    if (name.trim() !== "NDK") continue;',
  '    for (const entry of cell.split("<br>")) {',
  '      const version = entry.trim().split(" ")[0];',
  '      if (version.split(".").every((part) => part !== "" && Number.isInteger(Number(part)))) {',
  '        versions.push(version);',
  '      }',
  '    }',
  '  } else if (value !== null && typeof value === "object") {',
  '    pending.push(...Object.values(value));',
  '  }',
  '}',
  `if (versions.length === 0) throw new Error(\`\${listAddress} lists no NDK\`);`,
  'versions.sort((left, right) => left.localeCompare(right, "en", { numeric: true }));',
  `process.stdout.write(\`\${versions.at(-1)}\\n\`);`,
];

//endregion Constants

//region Paths

/**
 Absolute folder inside the recipe's root for one relative folder a lock row
 names.

 @param relative - relative folder from the lock

 @param what - lock field named in the error

 @returns the absolute folder

 @throws Error when the relative folder names an absolute path, an empty part or an upward step

 @example
 ```ts
 folderInRoot({ relative: 'java/temurin-21', what: 'JAVA_HOME' });
 ```
 */
function folderInRoot({
  relative,
  what,
}: {
  readonly relative: string;
  readonly what: string;
},): string {
  for (const segment of relative.split('/',)) {
    if ((segment === '')
      || (segment === '.')
      || (segment === '..'))
      throw new Error(`${what} is not a relative folder inside the dev-tools root: ${relative}`,);
  }
  return `${DEV_TOOLS_ROOT}/${relative}`;
}

/**
 The JDK's folder inside an image.

 @param pins - recipe pins

 @returns the absolute folder the lock's `JAVA_HOME` names

 @example
 ```ts
 javaHomeOf(pins);
 ```
 */
export function javaHomeOf(pins: DevToolsAndroidPins,): string {
  return folderInRoot({
    relative: pins.java
      .home,
    what: 'JAVA_HOME',
  },);
}

/**
 The Android SDK's folder inside an image.

 @param pins - recipe pins

 @returns the absolute folder the lock's `ANDROID_HOME` names

 @example
 ```ts
 androidHomeOf(pins);
 ```
 */
export function androidHomeOf(pins: DevToolsAndroidPins,): string {
  return folderInRoot({
    relative: pins.androidSdk
      .home,
    what: 'ANDROID_HOME',
  },);
}

/**
 The folder `ANDROID_SDK_ROOT` names inside an image.

 @param pins - recipe pins

 @returns the absolute folder the lock's `ANDROID_SDK_ROOT` names

 @example
 ```ts
 androidSdkRootOf(pins);
 ```
 */
export function androidSdkRootOf(pins: DevToolsAndroidPins,): string {
  return folderInRoot({
    relative: pins.androidSdk
      .sdkRoot,
    what: 'ANDROID_SDK_ROOT',
  },);
}

/**
 The folder holding the command-line tools' programs.

 @param pins - recipe pins

 @returns the absolute folder `android` stands in

 @example
 ```ts
 androidCommandLineToolsBinOf(pins);
 ```
 */
export function androidCommandLineToolsBinOf(pins: DevToolsAndroidPins,): string {
  return `${androidHomeOf(pins,)}/cmdline-tools/${pins.androidSdk
    .release}/bin`;
}

/**
 The newest build-tools version among the lock's Android packages.

 @param pins - recipe pins

 @returns the newest version, or the SDK release when no package names one

 @example
 ```ts
 androidBuildToolsVersionOf(pins); // '37.0.0'
 ```
 */
export function androidBuildToolsVersionOf(pins: DevToolsAndroidPins,): string {
  /**
   Build-tools versions named in the lock's Android packages.
   */
  const versions = pins.androidSdk
    .packages
    .flatMap(function versionOf(packageName: string,): readonly string[] {
      for (const prefix of [
        'build-tools;',
        'build-tools/',
      ]) {
        if (packageName.startsWith(prefix,))
          return [packageName.slice(prefix.length,),];
      }
      return [];
    },)
    .toSorted(function byNumbers(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(
        right,
        'en',
        { numeric: true, },
      );
    },);
  return versions.at(-1,)
    ?? pins.androidSdk
      .release;
}

//endregion Paths

//region Installation

/**
 The guarded recipe blocks that install the JDK, the Android SDK and its NDK
 for the needs that ask for them.

 @param needs - what the image was asked to carry

 @param pins - recipe pins

 @param values - manifest values collected for this recipe

 @returns shell lines, in order

 @example
 ```ts
 devToolsAndroidLinesOf({ needs: ['android'], pins, values: {} });
 ```
 */
export function devToolsAndroidLinesOf({
  needs,
  pins,
  values,
}: {
  readonly needs: readonly DevToolsRecipeNeed[];
  readonly pins: DevToolsAndroidPins;
  readonly values: Record<string, string>;
},): readonly string[] {
  /**
   Whether the NDK package is the one the lock's Android packages ask for.
   */
  const wantsNdk = needs.includes('android-ndk',);
  /**
   Whether the Android SDK packages are the ones the lock's Android packages ask for.
   */
  const wantsAndroid = wantsNdk
    || needs.includes('android',);
  /**
   Whether the JDK is the one the lock's Android packages ask for.
   */
  const wantsJava = wantsAndroid
    || needs.includes('java',);
  if (!wantsJava)
    return [];
  /**
   Folder the JDK unpacked into.
   */
  const javaHome = javaHomeOf(pins,);
  /**
   Shell lines collected so far.
   */
  const lines: string[] = [
    ...componentLinesOf({
      body: [
        `echo ${shellQuote(`mvm dev tools: installing Java ${pins.java
          .release}`,)}`,
        `mkdir --parents ${shellQuote(javaHome,)}`,
        `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.java
          .url}`,
        String.raw`printf '%s  %s\n' ${pins.java
          .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
        `tar --extract --gzip --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory ${shellQuote(javaHome,)} --strip-components=1`,
        `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
        `${shellQuote(`${javaHome}/bin/java`,)} --version >/dev/null`,
      ],
      entries: {
        java: pins.java
          .release,
      },
      remove: [javaHome,],
      values,
    },),
  ];
  if (!wantsAndroid)
    return lines;
  /**
   Folder `ANDROID_HOME` names for the Android SDK.
   */
  const androidHome = androidHomeOf(pins,);
  /**
   Folder `ANDROID_SDK_ROOT` names for the Android SDK.
   */
  const androidRoot = androidSdkRootOf(pins,);
  /**
   Folder the command-line tools unpack into.
   */
  const destination = `${androidHome}/cmdline-tools/${pins.androidSdk
    .release}`;
  /**
   Temporary folder the command-line tools archive unpacks into first.
   */
  const staging = `${androidHome}/.cmdline-tools-staging`;
  /**
   Quoted Android packages one shell word each.
   */
  const packages = pins.androidSdk
    .packages
    .map(function quoted(packageName: string,): string {
      return shellQuote(packageName,);
    },)
    .join(' ',);
  lines.push(...componentLinesOf({
    body: [
      `echo ${shellQuote(`mvm dev tools: installing the Android SDK ${pins.androidSdk
        .release}`,)}`,
      `mkdir --parents ${shellQuote(androidHome,)}`,
      `rm --recursive --force ${shellQuote(staging,)}`,
      `mkdir --parents ${shellQuote(staging,)}`,
      `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.androidSdk
        .url}`,
      String.raw`printf '%s  %s\n' ${pins.androidSdk
        .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
      `unzip -q ${DEV_TOOLS_DOWNLOAD_PATH} -d ${shellQuote(staging,)}`,
      `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
      `rm --recursive --force ${shellQuote(destination,)}`,
      `mkdir --parents ${shellQuote(`${androidHome}/cmdline-tools`,)}`,
      `mv ${shellQuote(`${staging}/cmdline-tools`,)} ${shellQuote(destination,)}`,
      `chmod 0755 ${shellQuote(`${destination}/bin`,)}/*`,
      `rm --recursive --force ${shellQuote(staging,)}`,
      `yes | ANDROID_HOME=${shellQuote(androidHome,)} ANDROID_SDK_ROOT=${shellQuote(androidRoot,)} ${shellQuote(`${destination}/bin/android`,)} sdk install${(packages === '') ? '' : ` ${packages}`}`,
    ],
    entries: {
      'android-sdk': pins.androidSdk
        .release,
    },
    remove: [androidHome,],
    values,
  },),);
  if (!wantsNdk)
    return lines;
  lines.push(...componentLinesOf({
    body: [
      `echo ${shellQuote('mvm dev tools: installing the highest Android NDK GitHub lists',)}`,
      `ndk_version=$(${shellQuote(`${DEV_TOOLS_NODE_DIR}/bin/node`,)} --input-type=module <<'${NDK_VERSION_HEREDOC_END}'`,
      ...NDK_VERSION_PROGRAM,
      NDK_VERSION_HEREDOC_END,
      ')',
      `yes | ANDROID_HOME=${shellQuote(androidHome,)} ANDROID_SDK_ROOT=${shellQuote(androidRoot,)} ${shellQuote(`${destination}/bin/android`,)} sdk install "ndk/$ndk_version"`,
      `RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME} CARGO_HOME=${DEV_TOOLS_RUSTUP_CARGO_HOME} ${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup target add aarch64-linux-android x86_64-linux-android`,
    ],
    entries: { 'android-ndk': 'highest-on-github', },
    remove: [`${androidHome}/ndk`,],
    values,
  },),);
  return lines;
}

/**
 The environment exports that reach the installed JDK and Android SDK.

 @param needs - what the image carries

 @param pins - recipe pins

 @returns shell lines that export `JAVA_HOME`, `ANDROID_HOME`, `ANDROID_SDK_ROOT` and their program folders

 @example
 ```ts
 androidEnvironmentLinesOf({ needs: ['android'], pins });
 ```
 */
export function androidEnvironmentLinesOf({
  needs,
  pins,
}: {
  readonly needs: readonly DevToolsRecipeNeed[];
  readonly pins: DevToolsAndroidPins;
},): readonly string[] {
  /**
   Whether the NDK package is the one the lock's Android packages ask for.
   */
  const wantsNdk = needs.includes('android-ndk',);
  /**
   Whether the Android SDK packages are the ones the lock's Android packages ask for.
   */
  const wantsAndroid = wantsNdk
    || needs.includes('android',);
  /**
   Whether the JDK is the one the lock's Android packages ask for.
   */
  const wantsJava = wantsAndroid
    || needs.includes('java',);
  if (!wantsJava)
    return [];
  /**
   Folder the JDK unpacked into.
   */
  const javaHome = javaHomeOf(pins,);
  /**
   Shell lines collected so far.
   */
  const lines: string[] = [
    `export JAVA_HOME=${shellQuote(javaHome,)}`,
    `export PATH=${shellQuote(`${javaHome}/bin`,)}:$PATH`,
  ];
  if (!wantsAndroid)
    return lines;
  /**
   Folder `ANDROID_HOME` names for the Android SDK.
   */
  const androidHome = androidHomeOf(pins,);
  /**
   Folder `ANDROID_SDK_ROOT` names for the Android SDK.
   */
  const androidRoot = androidSdkRootOf(pins,);
  /**
   Folder holding the newest build-tools version the lock names.
   */
  const buildTools = `${androidHome}/build-tools/${androidBuildToolsVersionOf(pins,)}`;
  lines.push(
    `export ANDROID_HOME=${shellQuote(androidHome,)}`,
    `export ANDROID_SDK_ROOT=${shellQuote(androidRoot,)}`,
    `export PATH=${shellQuote(androidCommandLineToolsBinOf(pins,),)}:${shellQuote(`${androidHome}/platform-tools`,)}:${shellQuote(buildTools,)}:$PATH`,
  );
  return lines;
}

//endregion Installation
