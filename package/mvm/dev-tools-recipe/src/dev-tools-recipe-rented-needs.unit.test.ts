/**
 Unit tests for the tools a rented machine needs whose packages are part of
 every image, and for the two large tools that stay behind a `--needs` word.

 @module
 */

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import { devToolsPinsOf, devToolsRecipeOf, } from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

await describe({
  name: 'the dev-tools recipe of a rented machine',
  children: [
    it({
      name: 'installs cmake and the fontconfig development files, and links dylint-link',
      fn: async () => {
        const recipe = await devToolsRecipeOf({ root: REPO_ROOT, },);
        expect(recipe.script,).toContain('cmake',);
        expect(recipe.script,).toContain('libfontconfig-dev',);
        expect(recipe.script,).toContain('libglib2.0-dev',);
        expect(recipe.script,).toContain('/usr/local/bin/dylint-link',);
      },
    },),
    it({
      name: 'leaves the QML runtime, the Windows target, the JDK, the Android SDK and its NDK out of an image with no need for them',
      fn: async () => {
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        const recipe = await devToolsRecipeOf({ root: REPO_ROOT, },);
        expect(recipe.script,).not.toContain('qml-qt6',);
        expect(recipe.script,).not.toContain('gcc-mingw-w64-x86-64',);
        expect(recipe.script,).not.toContain('rustup target add x86_64-pc-windows-gnu',);
        expect(recipe.script,).not.toContain(pins.java.url,);
        expect(recipe.script,).not.toContain(pins.androidSdk.url,);
        expect(recipe.script,).not.toContain('sdk install',);
        expect(recipe.script,).not.toContain('actions/runner-images',);
      },
    },),
    it({
      name: 'installs the QML runtime only when the qml need asks for it',
      fn: async () => {
        const recipe = await devToolsRecipeOf({ needs: ['qml',], root: REPO_ROOT, },);
        expect(recipe.script,).toContain('qml-qt6',);
        expect(recipe.script,).not.toContain('gcc-mingw-w64-x86-64',);
      },
    },),
    it({
      name: 'installs the Windows Rust target and its linker only when the windows-target need asks for them',
      fn: async () => {
        const recipe = await devToolsRecipeOf({ needs: ['windows-target',], root: REPO_ROOT, },);
        expect(recipe.script,).toContain('gcc-mingw-w64-x86-64',);
        expect(recipe.script,).toContain('rustup target add x86_64-pc-windows-gnu',);
        expect(recipe.script,).not.toContain('qml-qt6',);
      },
    },),
    it({
      name: 'installs the JDK only when the java need asks for it',
      fn: async () => {
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        const recipe = await devToolsRecipeOf({ needs: ['java',], root: REPO_ROOT, },);
        expect(recipe.script,).toContain(pins.java.url,);
        expect(recipe.script,).toContain(pins.java.sha256,);
        expect(recipe.script,).toContain('/opt/mvm-dev-tools/java/');
        expect(recipe.script,).not.toContain(pins.androidSdk.url,);
        expect(recipe.script,).not.toContain('sdk install',);
      },
    },),
    it({
      name: 'installs the locked Android SDK and every build-tools version it names only when the android need asks for them',
      fn: async () => {
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        const recipe = await devToolsRecipeOf({ needs: ['android',], root: REPO_ROOT, },);
        expect(recipe.script,).toContain(pins.java.url,);
        expect(recipe.script,).toContain(pins.androidSdk.url,);
        expect(recipe.script,).toContain("sdk install 'platforms/android-37.2' 'build-tools/37.0.0' 'build-tools/36.0.0' 'platform-tools'",);
        expect(recipe.script,).toContain('/opt/mvm-dev-tools/android-sdk/24.0/cmdline-tools/24.0/bin',);
        expect(recipe.script,).not.toContain('actions/runner-images',);
      },
    },),
    it({
      name: 'installs the highest NDK from GitHub\'s machine list only when the android-ndk need asks for it',
      fn: async () => {
        const recipe = await devToolsRecipeOf({ needs: ['android-ndk',], root: REPO_ROOT, },);
        expect(recipe.script,).toContain('https://api.github.com/repos/actions/runner-images/releases?per_page=50',);
        expect(recipe.script,).toContain('sdk install "ndk/$ndk_version"',);
        expect(recipe.script,).toContain("sdk install 'platforms/android-37.2'",);
        const withoutNdk = await devToolsRecipeOf({ needs: ['android',], root: REPO_ROOT, },);
        expect(withoutNdk.script,).not.toContain('actions/runner-images',);
      },
    },),
  ],
},);
