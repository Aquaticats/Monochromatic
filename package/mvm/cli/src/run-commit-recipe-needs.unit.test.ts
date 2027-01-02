/**
 Unit tests for the qml, windows-target, java, android and android-ndk need
 words as the run-commit preparation applies them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';

import {
  readToolchainPins,
  runCommitNeedsOf,
  runCommitPreparationScriptOf,
} from '../dist/final/node/index.mjs';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

await describe({
  name: 'the needs of a run-commit machine',
  children: [
    it({
      name: 'accepts the qml and windows-target need words and prepares them in the run-commit script',
      fn: async () => {
        const needs = await runCommitNeedsOf({
          addedNeeds: ['qml', 'windows-target',],
          root: REPO_ROOT,
          words: ['true',],
        },);
        expect(needs.needsQmlRuntime,).toBe(true,);
        expect(needs.needsWindowsTarget,).toBe(true,);
        expect(needs.needsToolchain,).toBe(true,);
        const { pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const lines = await runCommitPreparationScriptOf({
          needsQmlRuntime: true,
          needsWindowsTarget: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },);
        const script = lines.join('\n',);
        expect(script,).toContain('qml-qt6',);
        expect(script,).toContain('gcc-mingw-w64-x86-64',);
        expect(script,).toContain('rustup target add x86_64-pc-windows-gnu',);
      },
    },),
    it({
      name: 'accepts the desktop need word and prepares the desktop packages in the run-commit script',
      fn: async () => {
        const needs = await runCommitNeedsOf({
          addedNeeds: ['desktop',],
          root: REPO_ROOT,
          words: ['true',],
        },);
        expect(needs.needsDesktop,).toBe(true,);
        expect(needs.needsToolchain,).toBe(true,);
        const { pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const script = (await runCommitPreparationScriptOf({
          needsDesktop: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(script,).toContain('at-spi2-core',);
        expect(script,).toContain('zenity',);
      },
    },),
    it({
      name: 'installs only the JDK when the java need asks for it',
      fn: async () => {
        const needs = await runCommitNeedsOf({
          addedNeeds: ['java',],
          root: REPO_ROOT,
          words: ['true',],
        },);
        expect(needs.needsJava,).toBe(true,);
        expect(needs.needsAndroidSdk,).toBe(false,);
        expect(needs.needsToolchain,).toBe(true,);
        const { pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const script = (await runCommitPreparationScriptOf({
          needsJava: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(script,).toContain(pins.java.url,);
        expect(script,).toContain('installing Java ',);
        expect(script,).toContain("export JAVA_HOME='/opt/mvm-dev-tools/java/",);
        expect(script,).not.toContain('sdk install',);
        expect(script,).not.toContain(pins.androidSdk.url,);
      },
    },),
    it({
      name: 'prepares the Android SDK, and its NDK only when the android-ndk need asks for it',
      fn: async () => {
        const androidNeeds = await runCommitNeedsOf({
          addedNeeds: ['android',],
          root: REPO_ROOT,
          words: ['true',],
        },);
        expect(androidNeeds.needsAndroidSdk,).toBe(true,);
        expect(androidNeeds.needsAndroidNdk,).toBe(false,);
        const ndkNeeds = await runCommitNeedsOf({
          addedNeeds: ['android-ndk',],
          root: REPO_ROOT,
          words: ['true',],
        },);
        expect(ndkNeeds.needsAndroidSdk,).toBe(true,);
        expect(ndkNeeds.needsAndroidNdk,).toBe(true,);
        const { pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const androidScript = (await runCommitPreparationScriptOf({
          needsAndroidSdk: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(androidScript,).toContain(pins.java.url,);
        expect(androidScript,).toContain(pins.androidSdk.url,);
        expect(androidScript,).toContain("export ANDROID_HOME='/opt/mvm-dev-tools/android-sdk/24.0'");
        expect(androidScript,).toContain("export ANDROID_SDK_ROOT='/opt/mvm-dev-tools/android-sdk/24.0'");
        expect(androidScript,).not.toContain('actions/runner-images',);
        const ndkScript = (await runCommitPreparationScriptOf({
          needsAndroidNdk: true,
          needsAndroidSdk: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(ndkScript,).toContain('actions/runner-images/releases?per_page=50',);
        expect(ndkScript,).toContain('sdk install "ndk/$ndk_version"',);
        expect(ndkScript,).toContain('--root /opt/mvm-dev-tools/cargo-ndk cargo-ndk',);
        expect(ndkScript,).toContain('rustup target add aarch64-linux-android x86_64-linux-android',);
        expect(androidScript,).not.toContain('/opt/mvm-dev-tools/cargo-ndk',);
        expect(androidScript,).not.toContain('rustup target add aarch64-linux-android x86_64-linux-android',);
      },
    },),
    it({
      name: 'installs the repository\'s pinned tools in the recipe when --needs pinned-tools asks for them',
      fn: async () => {
        const { pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const without = (await runCommitPreparationScriptOf({
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        const withNeed = (await runCommitPreparationScriptOf({
          needsPinnedTools: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(withNeed,).toContain('chromapm.ts install --frozen-lockfile',);
        expect(without,).not.toContain('chromapm.ts install --frozen-lockfile',);
      },
    },),
  ],
},);
