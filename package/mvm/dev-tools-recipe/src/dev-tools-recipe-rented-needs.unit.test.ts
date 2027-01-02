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
  devToolsPackagesForNeedsOf,
  devToolsRecipeOf,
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
      name: 'adds zstd to the Ubuntu packages only when the pinned-tools need asks for it',
      fn: async () => {
        expect(devToolsPackagesForNeedsOf({ needs: ['pinned-tools',], system: 'ubuntu', },),).toContain('zstd',);
        expect(devToolsPackagesForNeedsOf({ system: 'ubuntu', },),).not.toContain('zstd',);
        expect(devToolsPackagesForNeedsOf({ needs: ['pinned-tools',], system: 'cachyos', },)
          .filter(function isZstd(name,) {
            return name === 'zstd';
          },),).toHaveLength(1,);
      },
    },),
  ],
},);
