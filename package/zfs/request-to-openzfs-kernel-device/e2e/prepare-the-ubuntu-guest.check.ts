// Holds the Ubuntu guest's kernel-header, OpenZFS and BTF preparation without a guest.
//
// What:  runs the two preparation phases' shell lines in `sh` against stand-in programs and temp trees, once per
//        state the recipe can meet: an Ubuntu image with its headers package and kernel BTF, Beam's image without
//        either, a module directory the image mounted read-only, a digest mismatch, a missing digest line, a
//        configuration that forbids module loading, and a repeat preparation over the synthetic BTF files.
// Why stand-ins: the phases download, mount tmpfs, build a kernel module and load it, so only a guest can show them
//        against a real kernel. What a host can hold is the decisions each line makes from the trees, programs and
//        digests it reads; the stand-ins stand for those and every claim here is about this recipe's shell, not
//        about a real kernel. The record that measured the workaround is
//        [`../doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md`](../../../../doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md).

import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readlinkSync,
  rmSync,
  statSync,
  writeFileSync,
} from 'node:fs';
import { createHash, } from 'node:crypto';
import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';
import {
  deepStrictEqual,
  ok,
  strictEqual,
} from 'node:assert/strict';

import {
  EMPTY_BTF_BYTES,
  ubuntuGuestBtfLines,
  ubuntuGuestBuildLines,
  type UbuntuGuestBuildOptions,
} from './prepare-the-ubuntu-guest-build.ts';
import {
  ubuntuGuestZfsDeviceLines,
} from './expose-the-zfs-device-to-the-delegated-account.ts';
import {
  UBUNTU_GUEST_PACKAGES,
  ubuntuGuestInstallLines,
  type UbuntuGuestInstallOptions,
} from './prepare-the-ubuntu-guest-install.ts';
import {
  useTheHomeACheckWritesUnder,
} from './fixture.the-home-a-check-writes-under.ts';

//region The fixture

/**
 The kernel release the stand-in `uname` answers with, which is Beam's image release.
 */
const KERNEL_RELEASE = '6.18.64';

/**
 The bytes the stand-in `curl` writes for a kernel tarball and for an OpenZFS tarball.
 */
const KERNEL_TARBALL_BYTES = 'kernel-tarball-bytes-for-the-check';
const OPENZFS_TARBALL_BYTES = 'openzfs-tarball-bytes-for-the-check';

/**
 The sha256 of each stand-in tarball's bytes.
 */
const KERNEL_TARBALL_SHA256 = createHash('sha256',)
  .update(KERNEL_TARBALL_BYTES,)
  .digest('hex',);
const OPENZFS_TARBALL_SHA256 = createHash('sha256',)
  .update(OPENZFS_TARBALL_BYTES,)
  .digest('hex',);

const folders = await useTheHomeACheckWritesUnder({ name: 'prepare-the-ubuntu-guest', },);

/**
 What one scenario hands its two preparation phases and its stand-in programs.
 */
interface Scenario {
  readonly name: string;
  readonly headersAvailable: boolean;
  readonly writesKernelTarball: boolean;
  readonly kernelDigestLine: boolean;
  readonly btfFile: boolean;
  readonly btfModeAlreadySynthetic: boolean;
  readonly readOnlyModules: boolean;
  readonly openZfsDigest: string;
  readonly kernelConfigExtra?: string;
}

/**
 The paths one scenario's trees and stand-ins live under.
 */
interface ScenarioTrees {
  readonly work: string;
  readonly root: string;
  readonly sys: string;
  readonly proc: string;
  readonly boot: string;
  readonly modules: string;
  readonly sourceDirectory: string;
  readonly openZfsSource: string;
  readonly openZfsPrefix: string;
  readonly fixtureRoot: string;
  readonly calls: string;
  readonly kernelTemplate: string;
  readonly openZfsTemplate: string;
}

/**
 Remove a previous run's folder, making its read-only directories writable first.
 @param path - the folder to remove
 */
function clearFolder(path: string,): void {
  spawnSync('chmod', ['--recursive', 'u+rwX', path,],);
  rmSync(path, { recursive: true, force: true, },);
}

/**
 Write one scenario's trees and the two fake source trees its stand-in `tar` unpacks.

 @param scenario - what the trees hold

 @returns the paths the phase lines and the stand-in programs read
 */
function makeTrees(scenario: Scenario,): ScenarioTrees {
  const work = join(folders.folder, scenario.name,);
  clearFolder(work,);
  const root = join(work, 'root',);
  const sys = join(work, 'sys',);
  const proc = join(work, 'proc',);
  const boot = join(work, 'boot',);
  const modules = join(work, 'lib', 'modules',);
  const sourceDirectory = join(work, 'usr', 'src', 'linux-zfs-headers',);
  const openZfsSource = join(root, 'zfs-2.4.4',);
  const openZfsPrefix = join(work, 'opt', 'openzfs-2.4.4',);
  const fixtureRoot = join(work, 'fixture',);
  const calls = join(work, 'calls.log',);
  const kernelTemplate = join(work, 'kernel-tree-template',);
  const openZfsTemplate = join(work, 'openzfs-tree-template',);
  for (const directory of [root, sys, proc, boot, modules, join(work, 'usr', 'src',), openZfsPrefix, kernelTemplate, openZfsTemplate,])
    mkdirSync(directory, { recursive: true, },);
  mkdirSync(join(modules, KERNEL_RELEASE,), { recursive: true, },);
  writeFileSync(calls, '',);
  writeFileSync(
    join(proc, 'config.gz',),
    [
      'CONFIG_MODULES=y',
      'CONFIG_DEBUG_INFO_NONE=y',
      '# CONFIG_MODVERSIONS is not set',
      '# CONFIG_MODULE_SIG_FORCE is not set',
      ...(scenario.kernelConfigExtra === undefined ? [] : [scenario.kernelConfigExtra,]),
      '',
    ].join('\n',),
  );
  writeFileSync(join(modules, KERNEL_RELEASE, 'modules.alias',), 'alias metadata\n',);
  mkdirSync(join(sys, 'kernel', 'btf',), { recursive: true, },);
  if (scenario.btfFile)
    writeFileSync(join(sys, 'kernel', 'btf', 'vmlinux',), 'REAL-VMLINUX-BTF', { encoding: 'utf8', flag: 'w', },);
  if (scenario.btfModeAlreadySynthetic)
    writeFileSync(join(root, 'zfs-kernel-btf-mode',), 'synthetic\n',);
  if (scenario.headersAvailable)
    mkdirSync(join(modules, KERNEL_RELEASE, 'build',), { recursive: true, },);
  if (scenario.readOnlyModules)
    chmodSync(join(modules, KERNEL_RELEASE,), 0o555,);

  mkdirSync(join(kernelTemplate, 'scripts',), { recursive: true, },);
  mkdirSync(join(kernelTemplate, 'fs',), { recursive: true, },);
  mkdirSync(join(kernelTemplate, 'block',), { recursive: true, },);
  mkdirSync(join(kernelTemplate, 'include', 'generated',), { recursive: true, },);
  writeFileSync(join(kernelTemplate, 'block', 'bdev.c',), 'int lookup_bdev(void) { return 0; }\n',);
  writeFileSync(join(kernelTemplate, 'include', 'generated', 'autoconf.h',), '',);
  writeFileSync(
    join(kernelTemplate, 'scripts', 'config',),
    `#!/bin/sh\nprintf 'scripts/config %s\\n' "$*" >> '${calls}'\n`,
    { mode: 0o755, },
  );
  writeFileSync(
    join(openZfsTemplate, 'configure',),
    `#!/bin/sh\nprintf 'configure %s\\n' "$*" >> '${calls}'\n`,
    { mode: 0o755, },
  );
  return { work, root, sys, proc, boot, modules, sourceDirectory, openZfsSource, openZfsPrefix, fixtureRoot, calls, kernelTemplate, openZfsTemplate, };
}

/**
 The stand-in programs the two phases start, as shell functions in the script's own shell.

 Each writes its call to {@link ScenarioTrees.calls}; `mount` stands for mounting a tmpfs, so it empties the module
 directory it covers and makes it writable, and `make install` creates the two module files the BTF lines encode.

 @param trees - the paths the stand-ins read and write

 @param scenario - what the stand-ins answer and do

 @returns shell lines defining every stand-in

 @example
 ```ts
 const standIns = standInLines({ trees, scenario });
 ```
 */
function standInLines(trees: ScenarioTrees, scenario: Scenario,): readonly string[] {
  const sumsLine = scenario.kernelDigestLine
    ? `${KERNEL_TARBALL_SHA256}  linux-${KERNEL_RELEASE}.tar.xz`
    : `0000000000000000000000000000000000000000000000000000000000000000  linux-6.17.0.tar.xz`;
  return [
    `uname() { printf '%s\\n' '${KERNEL_RELEASE}'; }`,
    `nproc() { printf '4\\n'; }`,
    `systemctl() { printf 'systemctl %s\\n' "$*" >> '${trees.calls}'; return 0; }`,
    `timeout() { printf 'timeout %s\\n' "$*" >> '${trees.calls}'; return 0; }`,
    `apt-cache() { printf 'apt-cache %s\\n' "$*" >> '${trees.calls}'; ${scenario.headersAvailable ? "printf 'Package: linux-headers-6.18.64\\n'; return 0" : 'return 100'}; }`,
    `apt-get() { printf 'apt-get %s\\n' "$*" >> '${trees.calls}'; case "$*" in *linux-headers-*) if test '${scenario.headersAvailable ? 'yes' : 'no'}' = yes; then mkdir --parents '${trees.modules}/${KERNEL_RELEASE}/build'; return 0; fi; return 100 ;; esac; return 0; }`,
    `curl() { printf 'curl %s\\n' "$*" >> '${trees.calls}'; out=; prev=; for a in "$@"; do if test "$prev" = --output; then out=$a; fi; prev=$a; done; case "$*" in *linux-zfs.tar.xz*) printf '%s' '${scenario.writesKernelTarball ? KERNEL_TARBALL_BYTES : 'other-kernel-bytes'}' > "$out" ;; *sha256sums.asc*) printf '%s\\n' '${sumsLine}' > "$out" ;; *zfs-2.4.4.tar.gz*) printf '%s' '${OPENZFS_TARBALL_BYTES}' > "$out" ;; esac; return 0; }`,
    `tar() { file=; dir=; prev=; for a in "$@"; do if test "$prev" = --file; then file=$a; fi; if test "$prev" = --directory; then dir=$a; fi; prev=$a; done; printf 'tar %s\\n' "$*" >> '${trees.calls}'; case "$file" in *zfs-2.4.4*) mkdir --parents "$dir/zfs-2.4.4"; cp --archive '${trees.openZfsTemplate}/.' "$dir/zfs-2.4.4/" ;; *linux-zfs.tar.xz*) cp --archive '${trees.kernelTemplate}/.' "$dir/" ;; esac; }`,
    `zcat() { cat "$1"; }`,
    `make() { printf 'make cwd=%s %s\\n' "$PWD" "$*" >> '${trees.calls}'; case "$*" in *install*) if test "$PWD" = '${trees.openZfsSource}'; then mkdir --parents '${trees.modules}/${KERNEL_RELEASE}/extra'; printf 'FAKE-SPL-KO\\n' > '${trees.modules}/${KERNEL_RELEASE}/extra/spl.ko'; printf 'FAKE-ZFS-KO\\n' > '${trees.modules}/${KERNEL_RELEASE}/extra/zfs.ko'; fi ;; esac; return 0; }`,
    `depmod() { printf 'depmod %s\\n' "$*" >> '${trees.calls}'; return 0; }`,
    `mountpoint() { printf 'mountpoint %s\\n' "$*" >> '${trees.calls}'; return 1; }`,
    `mount() { printf 'mount %s\\n' "$*" >> '${trees.calls}'; for last in "$@"; do :; done; if test -d "$last"; then chmod --recursive u+w "$last" 2>/dev/null || true; fi; if test "$last" = '${trees.modules}/${KERNEL_RELEASE}'; then rm --recursive --force "$last"/* 2>/dev/null || true; fi; return 0; }`,
    `pahole() { printf 'pahole %s\\n' "$*" >> '${trees.calls}'; for a in "$@"; do case "$a" in --btf_encode_detached=*) out=\${a#--btf_encode_detached=}; printf 'FAKE-ZFS-BTF\\n' > "$out" ;; esac; done; return 0; }`,
  ];
}

/**
 Run one generated phase script with the scenario's stand-ins.

 @param trees - the scenario's trees

 @param scenario - the scenario's settings

 @param body - the shell lines the phase under test makes

 @returns the exit status and both output streams
 */
function runShell(trees: ScenarioTrees, scenario: Scenario, body: readonly string[],): {
  readonly status: number;
  readonly out: string;
  readonly err: string;
} {
  const script = [
    ...standInLines(trees, scenario,),
    ...body,
  ].join('\n',);
  const result = spawnSync('sh', ['-ec', script,], {
    encoding: 'utf8',
    env: {
      ...process.env,
      HOME: folders.home,
      TMPDIR: folders.temporary,
      TMP: folders.temporary,
      XDG_CACHE_HOME: join(folders.folder, 'cache',),
      XDG_CONFIG_HOME: join(folders.folder, 'config',),
      XDG_DATA_HOME: join(folders.folder, 'data',),
      XDG_RUNTIME_DIR: folders.runtime,
      XDG_STATE_HOME: join(folders.folder, 'state',),
      PATH: process.env.PATH ?? '',
    },
    timeout: 60_000,
  },);
  return { status: result.status ?? -1, out: result.stdout, err: result.stderr, };
}

/**
 The install phase's options for one scenario.
 @param trees - the scenario's trees
 @returns the options the install phase takes
 */
function installOptions(trees: ScenarioTrees, scenario: Scenario,): UbuntuGuestInstallOptions {
  return {
    packages: UBUNTU_GUEST_PACKAGES,
    openZfsTarballUrl: 'https://example.invalid/zfs-2.4.4.tar.gz',
    openZfsTarballSha256: scenario.openZfsDigest,
    openZfsTarballPath: join(trees.root, 'zfs-2.4.4.tar.gz',),
    expectedKernelRelease: KERNEL_RELEASE,
    fixtureRoot: trees.fixtureRoot,
    prepareLog: join(trees.root, 'zfs-prepare.log',),
    rootDirectory: trees.root,
    modulesDirectory: trees.modules,
    sysDirectory: trees.sys,
    downloadRetries: 2,
    downloadTimeoutSeconds: 300,
  };
}

/**
 The build phase's options for one scenario.
 @param trees - the scenario's trees
 * @returns the options the build phase takes
 */
function buildOptions(trees: ScenarioTrees,): UbuntuGuestBuildOptions {
  return {
    openZfsPrefix: trees.openZfsPrefix,
    openZfsSource: trees.openZfsSource,
    rootDirectory: trees.root,
    sysDirectory: trees.sys,
    procDirectory: trees.proc,
    bootDirectory: trees.boot,
    modulesDirectory: trees.modules,
    sourceDirectory: trees.sourceDirectory,
    kernelSourceSite: 'https://example.invalid/kernel',
    kernelDownloadRetries: 2,
    kernelDownloadTimeoutSeconds: 300,
    buildLog: join(trees.root, 'zfs-build.log',),
  };
}

/**
 The BTF phase's options for one scenario.
 * @param trees - the scenario's trees
 * @returns the options the BTF phase takes
 */
function btfOptions(trees: ScenarioTrees,): {
  readonly rootDirectory: string;
  readonly sysDirectory: string;
  readonly modulesDirectory: string;
  readonly buildLog: string;
} {
  return {
    rootDirectory: trees.root,
    sysDirectory: trees.sys,
    modulesDirectory: trees.modules,
    buildLog: join(trees.root, 'zfs-build.log',),
  };
}

/**
 Read one file's text.
 * @param path - the file to read
 * @returns its text
 */
function readText(path: string,): string {
  return readFileSync(path, 'utf8',);
}

//endregion The fixture

//region The claims

/**
 One base scenario the cases change one field of.
 */
const BASE_SCENARIO: Scenario = {
  name: 'base',
  headersAvailable: false,
  writesKernelTarball: true,
  kernelDigestLine: true,
  btfFile: false,
  btfModeAlreadySynthetic: false,
  readOnlyModules: false,
  openZfsDigest: OPENZFS_TARBALL_SHA256,
};

// The packages include the three the first Beam run found missing.
for (const packageName of ['bc', 'kmod', 'xz-utils',])
  ok(UBUNTU_GUEST_PACKAGES.includes(packageName,), `the guest's package list names ${packageName}`,);

// Ubuntu headers install: the guest's archive carries the package and the kernel exposes BTF.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'ubuntu-headers', headersAvailable: true, btfFile: true, };
  const trees = makeTrees(scenario,);
  const result = runShell(trees, scenario, ubuntuGuestInstallLines(installOptions(trees, scenario,),),);
  strictEqual(result.status, 0, result.err,);
  strictEqual(readText(join(trees.root, 'zfs-kernel-headers-source',)).trim(), 'ubuntu',);
  strictEqual(readText(join(trees.root, 'zfs-kernel-btf-mode',)).trim(), 'real',);
  ok(readText(trees.calls,).includes('apt-get'), 'apt-get was called',);
  ok(readText(trees.calls,).includes('linux-headers-6.18.64'), 'the Ubuntu headers package was asked for',);
  ok(existsSync(join(trees.fixtureRoot,)), 'the fixture root was made',);
  ok(existsSync(join(trees.openZfsSource, 'configure',)), 'the OpenZFS tree was extracted',);
}

// Beam's image: no Ubuntu headers package and no kernel BTF.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'beam-fallback', };
  const trees = makeTrees(scenario,);
  const result = runShell(trees, scenario, ubuntuGuestInstallLines(installOptions(trees, scenario,),),);
  strictEqual(result.status, 0, result.err,);
  strictEqual(readText(join(trees.root, 'zfs-kernel-headers-source',)).trim(), 'kernel.org',);
  strictEqual(readText(join(trees.root, 'zfs-kernel-btf-mode',)).trim(), 'synthetic',);
  ok(
    !readText(trees.calls,)
      .split('\n',)
      .some(function asksForHeaders(line: string,): boolean {
        return line.startsWith('apt-get ',) && line.includes('linux-headers-',);
      },),
    'no Ubuntu headers package was asked for',
  );
  ok(readText(trees.calls,).includes('apt-cache show'), 'apt-cache was asked whether the headers package exists',);
}

// A repeat preparation keeps the synthetic mode even though /sys/kernel/btf/vmlinux now exists.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'repeat-synthetic', btfModeAlreadySynthetic: true, };
  const trees = makeTrees(scenario,);
  writeFileSync(join(trees.sys, 'kernel', 'btf', 'vmlinux',), 'SYNTHETIC-BASE', {});
  const result = runShell(trees, scenario, ubuntuGuestInstallLines(installOptions(trees, scenario,),),);
  strictEqual(result.status, 0, result.err,);
  strictEqual(readText(join(trees.root, 'zfs-kernel-btf-mode',)).trim(), 'synthetic',);
}

// A wrong OpenZFS digest stops before extraction.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'openzfs-digest', openZfsDigest: '0'.repeat(64,), };
  const trees = makeTrees(scenario,);
  const result = runShell(trees, scenario, ubuntuGuestInstallLines(installOptions(trees, scenario,),),);
  ok(result.status !== 0, 'a wrong OpenZFS digest must stop the install phase',);
  ok(!readText(trees.calls,).includes('tar '), 'nothing was extracted after the failed digest check',);
  ok(!existsSync(trees.openZfsSource,), 'no OpenZFS source tree exists',);
}

// The kernel.org path: source tree, shims, read-only module directory, module build and synthetic BTF.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'kernel-org-synthetic', readOnlyModules: true, };
  const trees = makeTrees(scenario,);
  writeFileSync(join(trees.root, 'zfs-kernel-headers-source',), 'kernel.org\n',);
  writeFileSync(join(trees.root, 'zfs-kernel-btf-mode',), 'synthetic\n',);
  mkdirSync(trees.openZfsSource, { recursive: true, },);
  writeFileSync(
    join(trees.openZfsSource, 'configure',),
    `#!/bin/sh\nprintf 'configure %s\\n' "$*" >> '${trees.calls}'\n`,
    { mode: 0o755, },
  );
  const build = [
    ...ubuntuGuestBuildLines(buildOptions(trees,),),
    ...ubuntuGuestBtfLines(btfOptions(trees,),),
  ];
  const result = runShell(trees, scenario, build,);
  strictEqual(result.status, 0, result.err,);
  const calls = readText(trees.calls,);
  ok(calls.includes(`https://example.invalid/kernel/v6.x/linux-${KERNEL_RELEASE}.tar.xz`), 'the running release tarball was fetched',);
  ok(calls.includes('https://example.invalid/kernel/v6.x/sha256sums.asc'), 'the release digest list was fetched',);
  ok(calls.includes('scripts/config --enable DEBUG_INFO_DWARF4'), 'DWARF4 was selected for the module build',);
  ok(calls.includes('scripts/config --disable DEBUG_INFO_BTF'), 'the kernel BTF build was disabled',);
  ok(calls.includes(`mount --types tmpfs tmpfs ${trees.modules}/${KERNEL_RELEASE}`), 'a writable tmpfs covered the read-only module directory',);
  ok(calls.includes(`mount --types tmpfs tmpfs ${trees.sys}/kernel`), 'a writable tmpfs covered /sys/kernel',);
  ok(calls.includes('KBUILD_MODPOST_WARN=1'), 'OpenZFS was built with modpost warnings tolerated',);
  strictEqual(readlinkSync(join(trees.modules, KERNEL_RELEASE, 'build',)), trees.sourceDirectory,);
  strictEqual(readlinkSync(join(trees.sourceDirectory, 'fs', 'block_dev.c',)), '../block/bdev.c',);
  strictEqual(statSync(join(trees.sourceDirectory, 'Module.symvers',)).size, 0,);
  strictEqual(readText(join(trees.modules, KERNEL_RELEASE, 'modules.alias',)), 'alias metadata\n',);
  ok(calls.includes(`configure --prefix=${trees.openZfsPrefix} --with-linux=${trees.modules}/${KERNEL_RELEASE}/build`), 'configure used the build link',);
  ok(calls.includes(`pahole --btf_base ${trees.root}/zfs-empty.btf --btf_encode_detached=${trees.root}/zfs.btf ${trees.modules}/${KERNEL_RELEASE}/extra/zfs.ko`), 'pahole encoded the installed module against the empty base',);
  deepStrictEqual([...readFileSync(join(trees.sys, 'kernel', 'btf', 'vmlinux',)),], EMPTY_BTF_BYTES,);
  strictEqual(readText(join(trees.sys, 'kernel', 'btf', 'zfs',)).trim(), 'FAKE-ZFS-BTF',);
}

// A writable module directory is not covered by a tmpfs, and its metadata stays.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'kernel-org-writable', readOnlyModules: false, };
  const trees = makeTrees(scenario,);
  writeFileSync(join(trees.root, 'zfs-kernel-headers-source',), 'kernel.org\n',);
  writeFileSync(join(trees.root, 'zfs-kernel-btf-mode',), 'synthetic\n',);
  mkdirSync(trees.openZfsSource, { recursive: true, },);
  writeFileSync(
    join(trees.openZfsSource, 'configure',),
    `#!/bin/sh\nprintf 'configure %s\\n' "$*" >> '${trees.calls}'\n`,
    { mode: 0o755, },
  );
  const result = runShell(trees, scenario, ubuntuGuestBuildLines(buildOptions(trees,),),);
  strictEqual(result.status, 0, result.err,);
  ok(!readText(trees.calls,).includes(`mount --types tmpfs tmpfs ${trees.modules}/${KERNEL_RELEASE}`), 'a writable module directory is not mounted over',);
  strictEqual(readText(join(trees.modules, KERNEL_RELEASE, 'modules.alias',)), 'alias metadata\n',);
  strictEqual(readlinkSync(join(trees.modules, KERNEL_RELEASE, 'build',)), trees.sourceDirectory,);
}

// Ubuntu headers with kernel BTF: the module is built with the kernel's BTF copy and no synthetic files.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'ubuntu-real-btf', headersAvailable: true, btfFile: true, };
  const trees = makeTrees(scenario,);
  writeFileSync(join(trees.root, 'zfs-kernel-headers-source',), 'ubuntu\n',);
  writeFileSync(join(trees.root, 'zfs-kernel-btf-mode',), 'real\n',);
  mkdirSync(trees.openZfsSource, { recursive: true, },);
  writeFileSync(
    join(trees.openZfsSource, 'configure',),
    `#!/bin/sh\nprintf 'configure %s\\n' "$*" >> '${trees.calls}'\n`,
    { mode: 0o755, },
  );
  const build = [
    ...ubuntuGuestBuildLines(buildOptions(trees,),),
    ...ubuntuGuestBtfLines(btfOptions(trees,),),
  ];
  const result = runShell(trees, scenario, build,);
  strictEqual(result.status, 0, result.err,);
  const calls = readText(trees.calls,);
  ok(!calls.includes('v6.x/linux-'), 'no kernel.org source was fetched',);
  ok(!calls.includes('pahole'), 'no detached BTF was encoded',);
  ok(!calls.includes('mount --types tmpfs'), 'no tmpfs was mounted',);
  strictEqual(readText(join(trees.modules, KERNEL_RELEASE, 'build', 'vmlinux',)), 'REAL-VMLINUX-BTF',);
  ok(calls.includes(`configure --prefix=${trees.openZfsPrefix} --with-linux=${trees.modules}/${KERNEL_RELEASE}/build`), 'configure used the Ubuntu headers build link',);
  ok(!calls.includes('KBUILD_MODPOST_WARN'), 'the Ubuntu module build needs no modpost warning override',);
}

// A digest list without the running release stops before extraction.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'missing-digest-line', kernelDigestLine: false, };
  const trees = makeTrees(scenario,);
  writeFileSync(join(trees.root, 'zfs-kernel-headers-source',), 'kernel.org\n',);
  writeFileSync(join(trees.root, 'zfs-kernel-btf-mode',), 'synthetic\n',);
  const result = runShell(trees, scenario, ubuntuGuestBuildLines(buildOptions(trees,),),);
  ok(result.status !== 0, 'a digest list without the release must stop the build phase',);
  ok(result.err.includes(`names no linux-${KERNEL_RELEASE}.tar.xz`), 'the refusal names the missing digest line',);
  ok(!readText(trees.calls,).includes('tar '), 'nothing was extracted without a digest line for the release',);
}

// A kernel tarball whose bytes do not match the release's digest stops before extraction.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'kernel-digest-mismatch', writesKernelTarball: false, };
  const trees = makeTrees(scenario,);
  writeFileSync(join(trees.root, 'zfs-kernel-headers-source',), 'kernel.org\n',);
  writeFileSync(join(trees.root, 'zfs-kernel-btf-mode',), 'synthetic\n',);
  const result = runShell(trees, scenario, ubuntuGuestBuildLines(buildOptions(trees,),),);
  ok(result.status !== 0, 'a kernel tarball with another digest must stop the build phase',);
  ok(!readText(trees.calls,).includes('tar '), 'nothing was extracted after the failed kernel digest check',);
}

// A kernel built with CONFIG_MODVERSIONS stops before any config edit or build.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'modversions',
    kernelConfigExtra: 'CONFIG_MODVERSIONS=y',
  };
  const trees = makeTrees(scenario,);
  writeFileSync(join(trees.root, 'zfs-kernel-headers-source',), 'kernel.org\n',);
  writeFileSync(join(trees.root, 'zfs-kernel-btf-mode',), 'synthetic\n',);
  const result = runShell(trees, scenario, ubuntuGuestBuildLines(buildOptions(trees,),),);
  ok(result.status !== 0, 'CONFIG_MODVERSIONS=y must stop the build phase',);
  ok(result.err.includes('CONFIG_MODVERSIONS=y'), 'the refusal names CONFIG_MODVERSIONS=y',);
  ok(!readText(trees.calls,).includes('scripts/config'), 'no config edit ran for that kernel',);
}

// The ZFS device the module loaded gets the udev rule's mode, and a missing device refuses.
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'zfs-device-mode', };
  const trees = makeTrees(scenario,);
  const device = join(trees.work, 'dev', 'zfs',);
  mkdirSync(join(trees.work, 'dev',), { recursive: true, },);
  writeFileSync(device, '', { mode: 0o600, },);
  chmodSync(device, 0o600,);
  const result = runShell(trees, scenario, ubuntuGuestZfsDeviceLines({ devicePath: device, },),);
  strictEqual(result.status, 0, result.err,);
  strictEqual(statSync(device,).mode & 0o777, 0o666,);
}
{
  const scenario: Scenario = { ...BASE_SCENARIO, name: 'zfs-device-missing', };
  const trees = makeTrees(scenario,);
  const result = runShell(trees, scenario, ubuntuGuestZfsDeviceLines({ devicePath: join(trees.work, 'dev', 'zfs',), },),);
  ok(result.status !== 0, 'a missing ZFS device must stop the preparation',);
  ok(result.err.includes('is not there after loading the module'), 'the refusal says the device is missing',);
}

//endregion The claims

console.log(`the Ubuntu guest preparation holds its stand-in claims; the work folder is ${folders.folder}`,);
