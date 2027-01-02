/**
 The parts of the dev-tools recipe that differ between the systems it prepares:
 the package names, the command that installs missing packages and the
 command that cleans the package manager's caches afterwards. Everything else
 the recipe does comes from the lock file and stays one text.

 @module
 */

import {
  DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES,
  DEV_TOOLS_CACHYOS_PACKAGES,
  DEV_TOOLS_CACHYOS_QML_PACKAGES,
  DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,
  DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES,
  DEV_TOOLS_DESKTOP_PACKAGES,
  DEV_TOOLS_PACKAGES,
  DEV_TOOLS_QML_PACKAGES,
  DEV_TOOLS_VIRTUALIZATION_PACKAGES,
  DEV_TOOLS_WINDOWS_TARGET_PACKAGES,
} from './dev-tools-recipe-packages.ts';

//region Shapes

/**
 One system the dev-tools recipe prepares.

 @example
 ```ts
 const system: DevToolsSystem = 'cachyos';
 ```
 */
export type DevToolsSystem = 'cachyos' | 'ubuntu';

/**
 One processor architecture a recipe's downloads can target.

 @example
 ```ts
 const architecture: DevToolsArchitecture = 'arm64';
 ```
 */
export type DevToolsArchitecture = 'arm64' | 'x64';

/**
 One large tool a recipe installs only when a `--needs` word asks for it.

 @example
 ```ts
 const need: DevToolsRecipeNeed = 'qml';
 ```
 */
export type DevToolsRecipeNeed = 'android' | 'android-ndk' | 'desktop' | 'java' | 'pinned-tools' | 'qml' | 'windows-target';

/**
 Every architecture the recipe can target; `x64` is the default so every image
 made before Haswell or Arm existed stays the same byte for byte.

 @example
 ```ts
 DEV_TOOLS_ARCHITECTURES.includes('arm64'); // true
 ```
 */
export const DEV_TOOLS_ARCHITECTURES: readonly DevToolsArchitecture[] = [
  'x64',
  'arm64',
];

/**
 Every system the recipe prepares, in the order a refusal lists them.

 @example
 ```ts
 DEV_TOOLS_SYSTEMS.includes('cachyos'); // true
 ```
 */
export const DEV_TOOLS_SYSTEMS: readonly DevToolsSystem[] = [
  'ubuntu',
  'cachyos',
];

//endregion Shapes

//region Packages

/**
 The package names one system installs, each in that system's own package
 manager spelling.

 @param system - system whose package list the recipe needs

 @returns the package names in the recipe's order

 @example
 ```ts
 devToolsPackagesOf('ubuntu').includes('build-essential');
 ```
 */
export function devToolsPackagesOf(system: DevToolsSystem,): readonly string[] {
  return system === 'cachyos' ? DEV_TOOLS_CACHYOS_PACKAGES : DEV_TOOLS_PACKAGES;
}

/**
 The system packages one recipe installs, including those its `--needs` words
 ask for.

 @param needs - large tools the caller asked for

 @param system - system whose package list the recipe needs

 @returns the base packages followed by the asked-for tools

 @example
 ```ts
 devToolsPackagesForNeedsOf({ needs: ['qml'], system: 'ubuntu' }).includes('qml-qt6');
 ```
 */
export function devToolsPackagesForNeedsOf({
  needs = [],
  system,
}: {
  readonly needs?: readonly DevToolsRecipeNeed[];
  readonly system: DevToolsSystem;
},): readonly string[] {
  return [
    ...devToolsPackagesOf(system,),
    ...(needs.includes('qml',)
      ? (system === 'cachyos' ? DEV_TOOLS_CACHYOS_QML_PACKAGES : DEV_TOOLS_QML_PACKAGES)
      : []),
    ...(needs.includes('windows-target',)
      ? (system === 'cachyos' ? DEV_TOOLS_CACHYOS_WINDOWS_TARGET_PACKAGES : DEV_TOOLS_WINDOWS_TARGET_PACKAGES)
      : []),
    ...(needs.includes('desktop',)
      ? (system === 'cachyos' ? DEV_TOOLS_CACHYOS_DESKTOP_PACKAGES : DEV_TOOLS_DESKTOP_PACKAGES)
      : []),
  ];
}

//endregion Packages

//region Install commands

/**
 Lines that install the Ubuntu packages that are missing, using `dpkg-query`
 to find which ones are not installed and waiting for another package manager
 to release its lock.

 @param packages - Ubuntu package names

 @returns shell lines

 @example
 ```ts
 ubuntuInstallLinesOf(DEV_TOOLS_PACKAGES);
 ```
 */
function ubuntuInstallLinesOf(packages: readonly string[],): readonly string[] {
  return [
    "missing_packages=''",
    `for package in ${packages.join(' ',)}; do`,
    "  if ! dpkg-query --list \"$package\" 2>/dev/null | grep --quiet '^ii'; then",
    '    missing_packages="$missing_packages $package"',
    '  fi',
    'done',
    "if test \"$missing_packages\" != ''; then",
    '  echo "mvm dev tools: installing Ubuntu packages$missing_packages"',
    '  if command -v systemctl >/dev/null 2>&1; then',
    '    systemctl mask --now unattended-upgrades.service apt-daily.service apt-daily-upgrade.service apt-daily.timer apt-daily-upgrade.timer >/dev/null 2>&1 || true',
    '  fi',
    '  if command -v fuser >/dev/null 2>&1; then',
    "    timeout 300 sh -c 'while fuser /var/lib/dpkg/lock-frontend >/dev/null 2>&1; do sleep 2; done' || true",
    '  fi',
    '  apt-get --option Acquire::Retries=2 update',
    '  apt-get --option Acquire::Retries=2 --yes --no-install-recommends install $missing_packages',
    'fi',
  ];
}

/**
 Lines that install the CachyOS packages that are missing. Arch-based systems
 do not support partial upgrades, so `--sysupgrade` runs in the same
 transaction as `--refresh` and the missing packages: the Arch Wiki's system
 maintenance page says "Partial upgrades are unsupported"
 (https://wiki.archlinux.org/title/System_maintenance#Partial_upgrades_are_unsupported),
 and `pacman(8)` says `--sysupgrade` upgrades every out-of-date package before
 installing the named packages. `--disable-sandbox` keeps pacman's hook
 sandbox working in a rootless container, which lacks the network namespace it
 needs (doc/troubleshooting/pacman-hook-sandbox-rootless-podman-build.md).

 @param packages - pacman package names

 @returns shell lines

 @example
 ```ts
 cachyosInstallLinesOf(DEV_TOOLS_CACHYOS_PACKAGES);
 ```
 */
function cachyosInstallLinesOf(packages: readonly string[],): readonly string[] {
  return [
    "missing_packages=''",
    `for package in ${packages.join(' ',)}; do`,
    '  if ! pacman --query --quiet "$package" >/dev/null 2>&1; then',
    '    missing_packages="$missing_packages $package"',
    '  fi',
    'done',
    "if test \"$missing_packages\" != ''; then",
    '  echo "mvm dev tools: installing CachyOS packages$missing_packages"',
    '  pacman --disable-sandbox --sync --refresh --sysupgrade --noconfirm --needed $missing_packages',
    'fi',
  ];
}

/**
 Lines that install missing packages on one system.

 @param packages - package names in the system's own spelling

 @param system - system whose package manager installs the packages

 @returns shell lines

 @example
 ```ts
 devToolsPackageInstallLinesOf({ system: 'cachyos' });
 ```
 */
export function devToolsPackageInstallLinesOf({
  system,
  packages = devToolsPackagesOf(system,),
}: {
  readonly packages?: readonly string[];
  readonly system: DevToolsSystem;
},): readonly string[] {
  return system === 'cachyos'
    ? cachyosInstallLinesOf(packages,)
    : ubuntuInstallLinesOf(packages,);
}

/**
 Lines that install the missing virtualization tools on one system.

 @param system - system whose package manager installs the packages

 @returns shell lines

 @example
 ```ts
 virtualizationInstallLinesOf('ubuntu');
 ```
 */
export function virtualizationInstallLinesOf(system: DevToolsSystem,): readonly string[] {
  return system === 'cachyos'
    ? cachyosInstallLinesOf(DEV_TOOLS_CACHYOS_VIRTUALIZATION_PACKAGES,)
    : ubuntuInstallLinesOf(DEV_TOOLS_VIRTUALIZATION_PACKAGES,);
}

//endregion Install commands

//region Cleaning

/**
 Lines that remove the package manager's caches from the image after every
 install step succeeded.

 @param system - system whose package manager caches are cleaned

 @returns shell lines

 @example
 ```ts
 devToolsPackageCleanLinesOf('ubuntu');
 ```
 */
export function devToolsPackageCleanLinesOf(system: DevToolsSystem,): readonly string[] {
  if (system === 'cachyos') {
    return [
      'rm --recursive --force /var/cache/pacman/pkg/*',
      'rm --recursive --force /var/lib/pacman/sync/*',
    ];
  }
  return [
    'apt-get --option Acquire::Retries=2 clean',
    'rm --recursive --force /var/lib/apt/lists/*',
  ];
}

//endregion Cleaning
