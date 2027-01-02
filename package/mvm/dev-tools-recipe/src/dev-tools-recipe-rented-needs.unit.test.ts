/**
 Unit tests for the tools a rented machine needs whose packages are part of
 every image, and for the large tools that stay behind a `--needs` word.

 @module
 */

import { spawnSync, } from 'node:child_process';
import { lstat, mkdir, mkdtemp, readFile, symlink, writeFile, } from 'node:fs/promises';
import { dirname, join, } from 'node:path';
import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import { findRootCached, PNPM_WORKSPACE, } from '@monochromatic-dev/fs-path-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  devToolsPinsOf,
  devToolsRecipeOf,
  pinnedToolsLinesOf,
} from '../dist/final/node/index.mjs';
import { it, } from './fixture.test-limits.ts';

/**
 Workspace root holding the lock the recipe is generated from.
 */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/**
 cargo-binstall 1.31.0's own resolution limit, from its `binstall --help` line
 `--maximum-resolution-timeout <TIMEOUT>` with `[default: 15]`.
 */
const CARGO_BINSTALL_DEFAULT_RESOLUTION_TIMEOUT_SECONDS = 15;

/**
 cargo-binstall ways the recipe asks for: QuickInstall first, where the default
 order `binstall --help` prints is `crate-meta-data,quick-install,compile`.
 */
const CARGO_BINSTALL_WAY_ORDER_QUICK_INSTALL_FIRST = 'quick-install,crate-meta-data,compile';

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
        expect(withNeed.script,).toContain('chromapm.ts install --frozen-lockfile --compile-on-this-computer',);
        expect(withNeed.script,).toContain('BINSTALL_MAXIMUM_RESOLUTION_TIMEOUT',);
        expect(without.script,).not.toContain('chromapm.ts install --frozen-lockfile',);
      },
    },),
    it({
      name: 'gives cargo-binstall its own default resolution limit and asks QuickInstall before crate metadata',
      fn: async () => {
        const { script, } = await devToolsRecipeOf({ needs: ['pinned-tools',], root: REPO_ROOT, },);
        const installLine = script
          .split('\n',)
          .find(function isInstall(line: string,): boolean {
            return line.includes('chromapm.ts install --frozen-lockfile',);
          },);
        expect(installLine,).toBeDefined();
        expect(installLine,).toContain(`BINSTALL_MAXIMUM_RESOLUTION_TIMEOUT=${String(CARGO_BINSTALL_DEFAULT_RESOLUTION_TIMEOUT_SECONDS,)}`,);
        expect(installLine,).toContain(`BINSTALL_STRATEGIES=${CARGO_BINSTALL_WAY_ORDER_QUICK_INSTALL_FIRST}`,);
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
          .replaceAll('/usr/local/bin', join(home, 'bin',),)
          .replaceAll('/usr/bin', join(home, 'usr', 'bin',),);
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
      name: 'replaces the /usr/bin/node symlink with a file chromapm accepts as the nodejs package',
      fn: async () => {
        /**
         Throwaway home whose /usr/bin/node is a symlink to Node under /opt.
         */
        const home = await mkdtemp(join(scratchRoot(), 'mvm-pinned-tools-node-',),);
        const nodeBinary = join(home, 'opt', 'node', 'bin', 'node',);
        await mkdir(dirname(nodeBinary,), { recursive: true, },);
        await writeFile(nodeBinary, '#!/bin/sh\necho v26.15.1\n', { mode: 0o755, },);
        const usrBin = join(home, 'usr', 'bin',);
        await mkdir(usrBin, { recursive: true, },);
        const nodeLink = join(usrBin, 'node',);
        await symlink(nodeBinary, nodeLink,);
        /**
         Stand-in chromapm that refuses /usr/bin/node while it is a symlink.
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
            "  console.log('chromapm list: every tool in sync with chromapm.lock.json');",
            '  process.exit(0);',
            '}',
            "const stat = process.getBuiltinModule('node:fs').lstatSync(process.env.TEST_NODE_PATH);",
            'if (stat.isSymbolicLink()) {',
            "  console.error('chromapm install: node failed: /usr/bin/node is a symlink outside /usr');",
            '  process.exit(1);',
            '}',
            'process.exit(0);',
            '',
          ].join('\n',),
        );
        /**
         Stand-in chown, which succeeds without root in the throwaway home.
         */
        const fakeChown = join(home, 'fake-bin', 'chown',);
        await mkdir(dirname(fakeChown,), { recursive: true, },);
        await writeFile(fakeChown, '#!/bin/sh\nexit 0\n', { mode: 0o755, },);
        const script = pinnedToolsLinesOf([])
          .join('\n',)
          .replaceAll('/opt/mvm-dev-tools', join(home, 'opt',),)
          .replaceAll('/usr/local/bin', join(home, 'bin',),)
          .replaceAll('/usr/bin', join(home, 'usr', 'bin',),);
        const answer = spawnSync(
          '/bin/sh',
          ['-eu', '-c', script,],
          {
            cwd: home,
            encoding: 'utf8',
            env: {
              HOME: home,
              PATH: `${dirname(fakeChown)}:${dirname(process.execPath)}:${process.env.PATH ?? ''}`,
              TEST_NODE_PATH: nodeLink,
            },
          },
        );
        expect(answer.status,).toBe(0,);
        expect((await lstat(nodeLink,)).isSymbolicLink(),).toBe(false,);
        /**
         A later chown of /opt/mvm-dev-tools to the normal account must not
         carry /usr/bin/node with it: chromapm requires the system program to
         be owned by root
         (package/chromapm/cli/src/toolchain/system_packages/linux/finding_the_package_manager.rs:98-115).
         */
        await writeFile(nodeBinary, '#!/bin/sh\necho v22.22.1\n', { mode: 0o755, },);
        /**
         What /usr/bin/node now runs.
         */
        const version = spawnSync(nodeLink, [], { encoding: 'utf8', },);
        expect(version.stdout.trim(),).toBe('v26.15.1',);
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
