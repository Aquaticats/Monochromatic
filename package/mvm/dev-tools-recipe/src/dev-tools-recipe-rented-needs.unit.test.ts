/**
 Unit tests for the tools a rented machine needs whose packages are part of
 every image, and for the two large tools that stay behind a `--needs` word.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { mkdir, mkdtemp, readFile, writeFile, } from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  devToolsPackagesForNeedsOf,
  devToolsRecipeOf,
  pinnedToolsLinesOf,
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
        expect(withNeed.script,).toContain('chromapm.ts install --frozen-lockfile --compile-on-this-computer',);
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
          expect(line,).toContain('env --unset=SUDO_UID --unset=SUDO_GID --unset=SUDO_USER HOME=',);
        }
      },
    },),
    it({
      name: 'ends the setup with the tool and its reason when a pinned tool is missing',
      fn: async () => {
        /**
         Throwaway home the pinned-tools lines run in.
         */
        const home = await mkdtemp(join(scratchRoot(), 'mvm-pinned-tools-missing-',),);
        /**
         Stand-in chromapm the recipe lines call. The failure text is the format
         string of the distribution install row at
         package/chromapm/cli/src/toolchain/system_packages/distribution_installs.rs:258.
         */
        const chromapmScript = join(home, 'package', 'monorepo-task', 'core-exec', 'src', 'chromapm.ts',);
        await mkdir(dirname(chromapmScript,), { recursive: true, },);
        await writeFile(
          chromapmScript,
          [
            "const args = process.argv.slice(2);",
            "if (args[0] === 'bin') {",
            "  console.log((process.env.HOME ?? '') + '/.local/share/monochromatic-dev/toolchain/bin');",
            '  process.exit(0);',
            '}',
            "if (args[0] === 'list') {",
            "  console.log('drift   node  locked=26.15.1  observed=(absent)');",
            '  process.exit(1);',
            '}',
            "console.error('chromapm install: node failed: the distribution package nodejs was installed but /usr/bin does not hold node from that package, so no archive was installed');",
            'process.exit(1);',
            '',
          ].join('\n',),
        );
        /**
         Recipe lines pointed at the throwaway home.
         */
        const script = pinnedToolsLinesOf([])
          .join('\n',)
          .replaceAll('/opt/mvm-dev-tools', join(home, 'opt',),)
          .replaceAll('/usr/local/bin', join(home, 'bin',),);
        const answer = spawnSync(
          '/bin/sh',
          ['-eu', '-c', script,],
          {
            cwd: home,
            encoding: 'utf8',
            env: {
              HOME: home,
              PATH: `${dirname(process.execPath)}:${process.env.PATH ?? ''}`,
            },
          },
        );
        expect(answer.status,).toBe(1,);
        expect(answer.stderr,).toContain('node failed',);
        expect(answer.stderr,).toContain('does not hold node from that package',);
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
