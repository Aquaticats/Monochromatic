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
  statSync,
  writeFileSync,
} from 'node:fs';
import { join, } from 'node:path';
import {
  deepStrictEqual,
  ok,
  strictEqual,
} from 'node:assert/strict';

import {
  ubuntuGuestZfsDeviceLines,
} from './expose-the-zfs-device-to-the-delegated-account.ts';
import {
  btfOptions,
  buildOptions,
  folders,
  installOptions,
  KERNEL_RELEASE,
  makeTrees,
  OPENZFS_TARBALL_BYTES,
  OPENZFS_TARBALL_SHA256,
  readText,
  type Scenario,
} from './fixture.prepare-the-ubuntu-guest-check-trees.ts';
import {
  EMPTY_BTF_BYTES,
  ubuntuGuestBtfLines,
  ubuntuGuestBuildLines,
} from './prepare-the-ubuntu-guest-build.ts';
import { runShell, } from './fixture.prepare-the-ubuntu-guest-check-stand-ins.ts';
import {
  UBUNTU_GUEST_PACKAGES,
  ubuntuGuestInstallLines,
} from './prepare-the-ubuntu-guest-install.ts';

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
