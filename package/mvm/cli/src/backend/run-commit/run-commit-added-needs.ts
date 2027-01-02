/**
 What `--needs` adds to what the words of a `run-commit` command were
 recognized to need: simple names directly, and a package folder through what
 that package holds.

 @module
 */

import { join, } from 'node:path';

import {
  packageNeedsAndroidSdk,
  pathExists,
} from './run-commit-package-needs.ts';
import {
  isKnownNeedName,
  packageKindOf,
  unknownNeedError,
  type MutableNeedReasons,
  type PackageKind,
} from './run-commit-need-reasons.ts';

//region Reading

/**
 Reads what one package folder named by `--needs` would add.

 @param lockRoot - worktree root holding the toolchain lock

 @param value - package folder the caller named

 @returns the folder, what it holds and whether it needs the Android SDK and Java

 @throws Error when the folder is not one of this repository's package folders

 @example
 ```ts
 await addedPackageOf({ lockRoot: '/work', value: 'package/music-player/android-app' });
 ```
 */
async function addedPackageOf({
  lockRoot,
  value,
}: {
  readonly lockRoot: string;
  readonly value: string;
},): Promise<{
  readonly android: boolean;
  readonly kind: PackageKind;
  readonly value: string;
}> {
  if (!(await pathExists(join(
    lockRoot,
    value,
  ),)))
    throw unknownNeedError(value,);
  return {
    android: await packageNeedsAndroidSdk({
      packagePath: value,
      root: lockRoot,
    },),
    kind: await packageKindOf({
      lockRoot,
      path: value,
    },),
    value,
  };
}

/**
 Adds the reasons `--needs` names to the reasons the command's words gave.

 @param addedNeeds - things named by `--needs`, each a known name or a package folder

 @param lockRoot - worktree root holding the toolchain lock

 @param reasons - reasons collected for each thing, added to in place

 @throws Error when `--needs` names something neither a known need nor a package folder of this repository

 @example
 ```ts
 await applyAddedNeeds({ addedNeeds: ['android'], lockRoot: '/work', reasons });
 ```
 */
export async function applyAddedNeeds({
  addedNeeds,
  lockRoot,
  reasons,
}: {
  readonly addedNeeds: readonly string[];
  readonly lockRoot: string;
  readonly reasons: MutableNeedReasons;
},): Promise<void> {
  for (const value of addedNeeds) {
    if (value === 'rust')
      reasons
        .rust
        .add(`--needs ${value}`,);
    else if (value === 'npm')
      reasons
        .npm
        .add(`--needs ${value}`,);
    else if (value === 'android')
      reasons
        .android
        .add(`--needs ${value}`,);
    else if (value === 'android-ndk') {
      reasons
        .android
        .add(`--needs ${value}`,);
      reasons
        .androidNdk
        .add(`--needs ${value}`,);
    }
    else if (value === 'pinned-tools')
      reasons
        .pinnedTools
        .add(`--needs ${value}`,);
    else if (value === 'java')
      reasons
        .java
        .add(`--needs ${value}`,);
    else if (value === 'windows-target')
      reasons
        .windowsTarget
        .add(`--needs ${value}`,);
    else if (value === 'qml')
      reasons
        .qml
        .add(`--needs ${value}`,);
    else if (value === 'desktop')
      reasons
        .desktop
        .add(`--needs ${value}`,);
    else if ((!value.startsWith('package/',)) && (!isKnownNeedName(value,)))
      throw unknownNeedError(value,);
  }
  /**
   Package folders named by `--needs`.
   */
  const packageValues = addedNeeds.filter(function isPackageFolder(value: string,): boolean {
    return value.startsWith('package/',);
  },);
  /**
   What each package folder named by `--needs` would add.
   */
  const packages = await Promise.all(packageValues.map(async function addedPackage(value: string,) {
    return await addedPackageOf({
      lockRoot,
      value,
    },);
  },),);
  for (const added of packages) {
    /**
     Whether the package holds manifests this machine prepares separately.
     */
    const {
      javascript,
      rust,
    } = added.kind;
    /**
     Whether the package needs the Android SDK and Java.
     */
    const hasAndroid = added.android;
    if (rust)
      reasons
        .rust
        .add(added.value,);
    if (javascript)
      reasons
        .npm
        .add(added.value,);
    if (hasAndroid)
      reasons
        .android
        .add(added.value,);
    if ((!rust)
      && (!javascript)
      && (!hasAndroid))
      reasons
        .pinnedTools
        .add(added.value,);
  }
}

//endregion Reading
