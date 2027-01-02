/**
 Unit tests for the tools a rented machine needs whose packages are part of
 every image, and for the two large tools that stay behind a `--needs` word.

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
  devToolsPackagesForNeedsOf,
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
      name: 'clears the sudo caller identity from every chromapm call so chromapm stays root under /root',
      fn: async () => {
        const { script, } = await devToolsRecipeOf({ needs: ['pinned-tools',], root: REPO_ROOT, },);
        const calls = script
          .split('\n',)
          .filter(function callsChromapm(line: string,): boolean {
            return line.includes('package/monorepo-task/core-exec/src/chromapm.ts',);
          },);
        expect(calls.length,).toBeGreaterThan(0,);
        for (const line of calls) {
          expect(line,).toContain('env --unset=SUDO_UID --unset=SUDO_GID HOME=',);
          expect(line,).not.toContain('--compile-on-this-computer',);
        }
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
