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

import {
  devToolsRecipeOf,
  readToolchainPins,
  runCommitNeedsOf,
  runCommitPreparationScriptOf,
} from '../dist/final/node/index.mjs';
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
      name: 'leaves the QML runtime and the Windows target out of an image with no need for them',
      fn: async () => {
        const recipe = await devToolsRecipeOf({ root: REPO_ROOT, },);
        expect(recipe.script,).not.toContain('qml-qt6',);
        expect(recipe.script,).not.toContain('gcc-mingw-w64-x86-64',);
        expect(recipe.script,).not.toContain('rustup target add x86_64-pc-windows-gnu',);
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
        const { androidDigest, pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const lines = await runCommitPreparationScriptOf({
          androidDigest,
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
        const { androidDigest, javaDigest, pins, } = await readToolchainPins({ root: REPO_ROOT, },);
        const script = (await runCommitPreparationScriptOf({
          androidDigest,
          javaDigest,
          needsJava: true,
          needsWorkspace: false,
          pins,
          root: REPO_ROOT,
        },)).join('\n',);
        expect(script,).toContain('prepared-java',);
        expect(script,).toContain('installing Java ',);
        expect(script,).not.toContain('sdk install',);
      },
    },),
  ],
},);
