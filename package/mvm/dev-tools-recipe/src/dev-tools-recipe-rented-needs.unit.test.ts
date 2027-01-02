/**
 Unit tests for the tools a rented machine needs whose packages are part of
 every image, and for the large tools that stay behind a `--needs` word.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  devToolsPinsOf,
  devToolsRecipeOf,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 The two files of the check runners whose `apt:` needs the images must bring.
 */
const RUNNER_NEED_FILES: readonly string[] = [
  'package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-runner-needs.data.ts',
  'package/monorepo-task/core-exec/src/ci-push-checks-tested-package-runner-needs.data.ts',
];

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
      name: 'links the QML runtime where the package manager installs it into the default search path',
      fn: async () => {
        const recipe = await devToolsRecipeOf({ needs: ['qml',], root: REPO_ROOT, },);
        expect(recipe.script,).toContain('link_tool /usr/lib/qt6/bin/qml /usr/local/bin/qml',);
        expect(recipe.script,).toContain('link_tool /usr/bin/qml /usr/local/bin/qml',);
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
      name: 'installs the repository\'s pinned tools only when the pinned-tools need asks for them',
      fn: async () => {
        const without = await devToolsRecipeOf({ root: REPO_ROOT, },);
        const withNeed = await devToolsRecipeOf({ needs: ['pinned-tools',], root: REPO_ROOT, },);
        expect(withNeed.script,).toContain('chromapm.ts install --frozen-lockfile',);
        expect(withNeed.script,).toContain('BINSTALL_MAXIMUM_RESOLUTION_TIMEOUT',);
        expect(without.script,).not.toContain('chromapm.ts install --frozen-lockfile',);
      },
    },),
    it({
      name: 'installs the desktop packages only when the desktop need asks for them',
      fn: async () => {
        const without = await devToolsRecipeOf({ root: REPO_ROOT, },);
        const withDesktop = await devToolsRecipeOf({ needs: ['desktop',], root: REPO_ROOT, },);
        for (const packageName of ['at-spi2-core', 'fcitx5', 'kwin-wayland', 'mesa-vulkan-drivers', 'orca', 'qml-qt6', 'zenity',]) {
          expect(without.script,).not.toContain(packageName,);
          expect(withDesktop.script,).toContain(packageName,);
        }
      },
    },),
    it({
      name: 'installs the JDK only when the java need asks for it',
      fn: async () => {
        const pins = await devToolsPinsOf({ root: REPO_ROOT, },);
        const recipe = await devToolsRecipeOf({ needs: ['java',], root: REPO_ROOT, },);
        expect(recipe.script,).toContain(pins.java.url,);
        expect(recipe.script,).toContain(pins.java.sha256,);
        expect(recipe.script,).toContain('/opt/mvm-dev-tools/java/',);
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
        expect(recipe.script,).toContain('--disable-strategies compile,quick-install',);
        expect(recipe.script,).toContain('--root /opt/mvm-dev-tools/cargo-ndk cargo-ndk',);
        expect(recipe.script,).toContain('link_tool /opt/mvm-dev-tools/cargo-ndk/bin/cargo-ndk /usr/local/bin/cargo-ndk',);
        expect(recipe.script,).toContain('rustup target add aarch64-linux-android x86_64-linux-android',);
        const withoutNdk = await devToolsRecipeOf({ needs: ['android',], root: REPO_ROOT, },);
        expect(withoutNdk.script,).not.toContain('actions/runner-images',);
        expect(withoutNdk.script,).not.toContain('/opt/mvm-dev-tools/cargo-ndk',);
        expect(withoutNdk.script,).not.toContain('rustup target add aarch64-linux-android x86_64-linux-android',);
      },
    },),
    it({
      name: 'brings through an image every Ubuntu package the check runners name',
      fn: async () => {
        /**
         Every Ubuntu package the two runner-needs files name.
         */
        const named = new Set<string>();
        /**
         Texts of the two runner-needs files.
         */
        const texts = await Promise.all(RUNNER_NEED_FILES.map(async function readNeedsFile(path,) {
          return await readFile(
            join(REPO_ROOT, path,),
            'utf8',
          );
        },),);
        for (const text of texts) {
          for (const piece of text.split("'apt:",).slice(1,)) {
            /**
             Index of the quote ending the package name.
             */
            const end = piece.indexOf("'",);
            if (end > 0)
              named.add(piece.slice(0, end,),);
          }
        }
        /**
         The script of an image carrying every need group.
         */
        const { script, } = await devToolsRecipeOf({
          needs: ['qml', 'windows-target', 'desktop', 'pinned-tools',],
          root: REPO_ROOT,
        },);
        /**
         Named packages no image's script installs.
         */
        const missing = [...named,]
          .filter(function notBrought(packageName: string,): boolean {
            return !script.includes(packageName,);
          },)
          .toSorted();
        expect(missing,).toEqual([],);
      },
    },),
  ],
},);
