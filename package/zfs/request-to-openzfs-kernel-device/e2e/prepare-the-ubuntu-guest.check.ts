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
  lstatSync,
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
  ZED_DISKS_READ_SHA256,
  ZED_DISKS_READ_URL,
  ZED_PROFILE_SHA256,
  ZED_PROFILE_URL,
  ZED_CONTROL_WITHOUT_ORIGIN_SNAPSHOT_RULES,
  applyZedControl,
  fillZedLocalRules,
  installZedProfileLines,
  refuseZedDenialsLines,
  zedLocalRulesTemplate,
} from './apparmor-zed-profile.ts';
import {
  UBUNTU_GUEST_PACKAGES,
  ubuntuGuestInstallLines,
} from './prepare-the-ubuntu-guest-install.ts';
import {
  guestRustAccountEnvironmentLines,
  guestRustInstallScript,
  NEXTEST_VERSION,
  RUST_TOOLCHAIN,
} from './fixture.rust-tools-for-guest-builds.ts';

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
for (const packageName of [
  'apparmor-utils',
  'bc',
  'kmod',
  'xz-utils',
])
  ok(
    UBUNTU_GUEST_PACKAGES.includes(packageName,),
    `the guest's package list names ${packageName}`,
  );

// Ubuntu headers install: the guest's archive carries the package and the kernel exposes BTF.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'ubuntu-headers',
    headersAvailable: true,
    btfFile: true,
  };
  const trees = makeTrees(scenario,);
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestInstallLines(installOptions(trees, scenario,),),
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  strictEqual(
    readText(join(trees.root, 'zfs-kernel-headers-source',)).trim(),
    'ubuntu',
  );
  strictEqual(
    readText(join(trees.root, 'zfs-kernel-btf-mode',)).trim(),
    'real',
  );
  ok(
    readText(trees.calls,).includes('apt-get'),
    'apt-get was called',
  );
  ok(
    readText(trees.calls,).includes('linux-headers-6.18.64'),
    'the Ubuntu headers package was asked for',
  );
  ok(
    existsSync(join(trees.fixtureRoot,)),
    'the fixture root was made',
  );
  ok(
    existsSync(join(trees.openZfsSource, 'configure',)),
    'the OpenZFS tree was extracted',
  );
}

// Beam's image: no Ubuntu headers package and no kernel BTF.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'beam-fallback',
  };
  const trees = makeTrees(scenario,);
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestInstallLines(installOptions(trees, scenario,),),
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  strictEqual(
    readText(join(trees.root, 'zfs-kernel-headers-source',)).trim(),
    'kernel.org',
  );
  strictEqual(
    readText(join(trees.root, 'zfs-kernel-btf-mode',)).trim(),
    'synthetic',
  );
  ok(
    !readText(trees.calls,)
      .split('\n',)
      .some(function asksForHeaders(line: string,): boolean {
        return line.startsWith('apt-get ',) && line.includes('linux-headers-',);
      },),
    'no Ubuntu headers package was asked for',
  );
  ok(
    readText(trees.calls,).includes('apt-cache show'),
    'apt-cache was asked whether the headers package exists',
  );
}

// A repeat preparation keeps the synthetic mode even though /sys/kernel/btf/vmlinux now exists.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'repeat-synthetic',
    btfModeAlreadySynthetic: true,
  };
  const trees = makeTrees(scenario,);
  writeFileSync(
    join(trees.sys, 'kernel', 'btf', 'vmlinux',),
    'SYNTHETIC-BASE',
    {}
  );
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestInstallLines(installOptions(trees, scenario,),),
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  strictEqual(
    readText(join(trees.root, 'zfs-kernel-btf-mode',)).trim(),
    'synthetic',
  );
}

// A wrong OpenZFS digest stops before extraction.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'openzfs-digest',
    openZfsDigest: '0'.repeat(64,),
  };
  const trees = makeTrees(scenario,);
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestInstallLines(installOptions(trees, scenario,),),
  );
  ok(
    result.status !== 0,
    'a wrong OpenZFS digest must stop the install phase',
  );
  ok(
    !readText(trees.calls,).includes('tar '),
    'nothing was extracted after the failed digest check',
  );
  ok(
    !existsSync(trees.openZfsSource,),
    'no OpenZFS source tree exists',
  );
}

// The kernel.org path: source tree, shims, read-only module directory, module build and synthetic BTF.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'kernel-org-synthetic',
    readOnlyModules: true,
  };
  const trees = makeTrees(scenario,);
  writeFileSync(
    join(trees.root, 'zfs-kernel-headers-source',),
    'kernel.org\n',
  );
  writeFileSync(
    join(trees.root, 'zfs-kernel-btf-mode',),
    'synthetic\n',
  );
  mkdirSync(
    trees.openZfsSource,
    { recursive: true, },
  );
  writeFileSync(
    join(
      trees.openZfsSource,
      'configure',
    ),
    `#!/bin/sh\nprintf 'configure %s\\n' "$*" >> '${trees.calls}'\n`,
    { mode: 0o755, },
  );
  const build = [
    ...ubuntuGuestBuildLines(buildOptions(trees,),),
    ...ubuntuGuestBtfLines(btfOptions(trees,),),
  ];
  const result = await runShell(
    trees,
    scenario,
    build,
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  const calls = readText(trees.calls,);
  ok(
    calls.includes(`https://example.invalid/kernel/v6.x/linux-${KERNEL_RELEASE}.tar.xz`),
    'the running release tarball was fetched',
  );
  ok(
    calls.includes('https://example.invalid/kernel/v6.x/sha256sums.asc'),
    'the release digest list was fetched',
  );
  ok(
    calls.includes('scripts/config --enable DEBUG_INFO_DWARF4'),
    'DWARF4 was selected for the module build',
  );
  ok(
    calls.includes('scripts/config --disable DEBUG_INFO_BTF'),
    'the kernel BTF build was disabled',
  );
  ok(
    calls.includes(`mount --types tmpfs tmpfs ${trees.modules}/${KERNEL_RELEASE}`),
    'a writable tmpfs covered the read-only module directory',
  );
  ok(
    calls.includes(`mount --types tmpfs tmpfs ${trees.sys}/kernel`),
    'a writable tmpfs covered /sys/kernel',
  );
  ok(
    calls.includes('KBUILD_MODPOST_WARN=1'),
    'OpenZFS was built with modpost warnings tolerated',
  );
  strictEqual(
    readlinkSync(join(trees.modules, KERNEL_RELEASE, 'build',)),
    trees.sourceDirectory,
  );
  strictEqual(
    readlinkSync(join(trees.sourceDirectory, 'fs', 'block_dev.c',)),
    '../block/bdev.c',
  );
  strictEqual(
    statSync(join(trees.sourceDirectory, 'Module.symvers',)).size,
    0,
  );
  strictEqual(
    readText(join(trees.modules, KERNEL_RELEASE, 'modules.alias',)),
    'alias metadata\n',
  );
  ok(
    calls.includes(`configure --prefix=${trees.openZfsPrefix} --with-linux=${trees.modules}/${KERNEL_RELEASE}/build`),
    'configure used the build link',
  );
  ok(
    calls.includes(`pahole --btf_base ${trees.root}/zfs-empty.btf --btf_encode_detached=${trees.root}/zfs.btf ${trees.modules}/${KERNEL_RELEASE}/extra/zfs.ko`),
    'pahole encoded the installed module against the empty base',
  );
  deepStrictEqual(
    [...readFileSync(join(trees.sys, 'kernel', 'btf', 'vmlinux',)),],
    EMPTY_BTF_BYTES,
  );
  strictEqual(
    readText(join(trees.sys, 'kernel', 'btf', 'zfs',)).trim(),
    'FAKE-ZFS-BTF',
  );
}

// A writable module directory is not covered by a tmpfs, and its metadata stays.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'kernel-org-writable',
    readOnlyModules: false,
  };
  const trees = makeTrees(scenario,);
  writeFileSync(
    join(trees.root, 'zfs-kernel-headers-source',),
    'kernel.org\n',
  );
  writeFileSync(
    join(trees.root, 'zfs-kernel-btf-mode',),
    'synthetic\n',
  );
  mkdirSync(
    trees.openZfsSource,
    { recursive: true, },
  );
  writeFileSync(
    join(
      trees.openZfsSource,
      'configure',
    ),
    `#!/bin/sh\nprintf 'configure %s\\n' "$*" >> '${trees.calls}'\n`,
    { mode: 0o755, },
  );
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestBuildLines(buildOptions(trees,),),
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  ok(
    !readText(trees.calls,).includes(`mount --types tmpfs tmpfs ${trees.modules}/${KERNEL_RELEASE}`),
    'a writable module directory is not mounted over',
  );
  strictEqual(
    readText(join(trees.modules, KERNEL_RELEASE, 'modules.alias',)),
    'alias metadata\n',
  );
  strictEqual(
    readlinkSync(join(trees.modules, KERNEL_RELEASE, 'build',)),
    trees.sourceDirectory,
  );
}

// Ubuntu headers with kernel BTF: the module is built with the kernel's BTF copy and no synthetic files.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'ubuntu-real-btf',
    headersAvailable: true,
    btfFile: true,
  };
  const trees = makeTrees(scenario,);
  writeFileSync(
    join(trees.root, 'zfs-kernel-headers-source',),
    'ubuntu\n',
  );
  writeFileSync(
    join(trees.root, 'zfs-kernel-btf-mode',),
    'real\n',
  );
  mkdirSync(
    trees.openZfsSource,
    { recursive: true, },
  );
  writeFileSync(
    join(
      trees.openZfsSource,
      'configure',
    ),
    `#!/bin/sh\nprintf 'configure %s\\n' "$*" >> '${trees.calls}'\n`,
    { mode: 0o755, },
  );
  const build = [
    ...ubuntuGuestBuildLines(buildOptions(trees,),),
    ...ubuntuGuestBtfLines(btfOptions(trees,),),
  ];
  const result = await runShell(
    trees,
    scenario,
    build,
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  const calls = readText(trees.calls,);
  ok(
    !calls.includes('v6.x/linux-'),
    'no kernel.org source was fetched',
  );
  ok(
    !calls.includes('pahole'),
    'no detached BTF was encoded',
  );
  ok(
    !calls.includes('mount --types tmpfs'),
    'no tmpfs was mounted',
  );
  strictEqual(
    readText(join(trees.modules, KERNEL_RELEASE, 'build', 'vmlinux',)),
    'REAL-VMLINUX-BTF',
  );
  ok(
    calls.includes(`configure --prefix=${trees.openZfsPrefix} --with-linux=${trees.modules}/${KERNEL_RELEASE}/build`),
    'configure used the Ubuntu headers build link',
  );
  ok(
    !calls.includes('KBUILD_MODPOST_WARN'),
    'the Ubuntu module build needs no modpost warning override',
  );
}

// A digest list without the running release stops before extraction.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'missing-digest-line',
    kernelDigestLine: false,
  };
  const trees = makeTrees(scenario,);
  writeFileSync(
    join(trees.root, 'zfs-kernel-headers-source',),
    'kernel.org\n',
  );
  writeFileSync(
    join(trees.root, 'zfs-kernel-btf-mode',),
    'synthetic\n',
  );
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestBuildLines(buildOptions(trees,),),
  );
  ok(
    result.status !== 0,
    'a digest list without the release must stop the build phase',
  );
  ok(
    result.err.includes(`names no linux-${KERNEL_RELEASE}.tar.xz`),
    'the refusal names the missing digest line',
  );
  ok(
    !readText(trees.calls,).includes('tar '),
    'nothing was extracted without a digest line for the release',
  );
}

// A kernel tarball whose bytes do not match the release's digest stops before extraction.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'kernel-digest-mismatch',
    writesKernelTarball: false,
  };
  const trees = makeTrees(scenario,);
  writeFileSync(
    join(trees.root, 'zfs-kernel-headers-source',),
    'kernel.org\n',
  );
  writeFileSync(
    join(trees.root, 'zfs-kernel-btf-mode',),
    'synthetic\n',
  );
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestBuildLines(buildOptions(trees,),),
  );
  ok(
    result.status !== 0,
    'a kernel tarball with another digest must stop the build phase',
  );
  ok(
    !readText(trees.calls,).includes('tar '),
    'nothing was extracted after the failed kernel digest check',
  );
}

// A kernel built with CONFIG_MODVERSIONS stops before any config edit or build.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'modversions',
    kernelConfigExtra: 'CONFIG_MODVERSIONS=y',
  };
  const trees = makeTrees(scenario,);
  writeFileSync(
    join(trees.root, 'zfs-kernel-headers-source',),
    'kernel.org\n',
  );
  writeFileSync(
    join(trees.root, 'zfs-kernel-btf-mode',),
    'synthetic\n',
  );
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestBuildLines(buildOptions(trees,),),
  );
  ok(
    result.status !== 0,
    'CONFIG_MODVERSIONS=y must stop the build phase',
  );
  ok(
    result.err.includes('CONFIG_MODVERSIONS=y'),
    'the refusal names CONFIG_MODVERSIONS=y',
  );
  ok(
    !readText(trees.calls,).includes('scripts/config'),
    'no config edit ran for that kernel',
  );
}

// The ZFS device the module loaded gets the udev rule's mode, and a missing device refuses.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'zfs-device-mode',
  };
  const trees = makeTrees(scenario,);
  const device = join(
    trees.work,
    'dev',
    'zfs',
  );
  mkdirSync(
    join(trees.work, 'dev',),
    { recursive: true, },
  );
  writeFileSync(
    device,
    '',
    { mode: 0o600, },
  );
  chmodSync(
    device,
    0o600,
  );
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestZfsDeviceLines({ devicePath: device, },),
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  strictEqual(
    statSync(device,).mode & 0o777,
    0o666,
  );
}
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'zfs-device-missing',
  };
  const trees = makeTrees(scenario,);
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestZfsDeviceLines({ devicePath: join(trees.work, 'dev', 'zfs',), },),
  );
  ok(
    result.status !== 0,
    'a missing ZFS device must stop the preparation',
  );
  ok(
    result.err.includes('is not there after loading the module'),
    'the refusal says the device is missing',
  );
}

/**
 Write a valid dev-tools marker with the given release lines.

 @param trees - the scenario's trees

 @param releases - each tool key and release value
 */
function writeDevToolsManifest(
  trees: { readonly devToolsRoot: string; },
  releases: Record<string, string>,
): void {
  writeFileSync(
    join(
      trees.devToolsRoot,
      'manifest',
    ),
    `${[
      `digest=${'a'.repeat(32,)}`,
      ...Object.entries(releases,).map(function line(entry: [string, string],): string {
        return `${entry[0]}=${entry[1]}`;
      },),
      'packages=acl bc',
    ].join('\n',)  }\n`,
  );
}

/**
 Write stand-in image toolchain and nextest files under the scenario's dev-tools root.

 @param trees - the scenario's trees

 @return the image toolchain bin folder
 */
function writeDevToolsImageFiles(trees: {
  readonly devToolsRoot: string;
  readonly calls: string
},): string {
  const toolchainBin = join(
    trees.devToolsRoot,
    'rustup',
    'toolchains',
    `${RUST_TOOLCHAIN}-x86_64-unknown-linux-gnu`,
    'bin',
  );
  mkdirSync(
    toolchainBin,
    { recursive: true, },
  );
  for (const tool of [
    'cargo',
    'rustc',
    'rustdoc',
    'rustfmt',
    'cargo-clippy',
    'cargo-fmt',
    'clippy-driver',
  ]) {
    writeFileSync(
      join(
        toolchainBin,
        tool,
      ),
      `#!/bin/sh\nprintf '%s\\n' "$*" >> '${trees.calls}'\nif test -n "$CARGO_HOME"; then : > "$CARGO_HOME/build-touch"; fi\n`,
      { mode: 0o755, },
    );
  }
  mkdirSync(
    join(trees.devToolsRoot, 'cargo-nextest',),
    { recursive: true, },
  );
  writeFileSync(
    join(
      trees.devToolsRoot,
      'cargo-nextest',
      'cargo-nextest',
    ),
    '#!/bin/sh\nprintf \'cargo-nextest %s\\n\' "$*"\nexit 0\n',
    { mode: 0o755, },
  );
  mkdirSync(
    join(trees.devToolsRoot, 'rustup-cargo', 'bin',),
    { recursive: true, },
  );
  writeFileSync(
    join(
      trees.devToolsRoot,
      'rustup-cargo',
      'bin',
      'rustup',
    ),
    '#!/bin/sh\nprintf \'rustup %s\\n\' "$*"\nexit 0\n',
    { mode: 0o755, },
  );
  return toolchainBin;
}

// The image's packages: dpkg reports every package installed, so no apt-get install runs.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'image-packages-installed',
    dpkgInstalled: true,
  };
  const trees = makeTrees(scenario,);
  writeDevToolsManifest(
    trees,
    { node: '26.15.1', },
  );
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestInstallLines(installOptions(trees, scenario,),),
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  const calls = readText(trees.calls,);
  ok(
    calls.includes('apt-get --option Acquire::Retries=2 update'),
    'apt-get update still runs for the headers archive',
  );
  ok(
    !calls.split('\n',)
      .some(function installs(line: string,): boolean {
      return line.startsWith('apt-get ',) && line.includes('--yes install');
    },),
    'no package install runs when dpkg reports every package installed',
  );
  ok(
    result.out.includes('zfs prepare: dev tools: found node=26.15.1'),
    'the log names the marker it found',
  );
  ok(
    result.out.includes('used from image: packages'),
    'the log names the packages used from the image',
  );
  ok(
    result.out.includes('installed: none'),
    'the log names nothing installed',
  );
}

// One missing package is the only one apt-get installs.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'image-packages-one-missing',
    dpkgInstalled: true,
    dpkgMissing: ['xz-utils',],
  };
  const trees = makeTrees(scenario,);
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestInstallLines(installOptions(trees, scenario,),),
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  const installLines = readText(trees.calls,)
    .split('\n',)
    .filter(function installs(line: string,): boolean {
      return line.startsWith('apt-get ',) && line.includes('--yes install');
    },);
  strictEqual(
    installLines.length,
    1,
    installLines.join('\n',),
  );
  const firstInstallLine = installLines.at(0,) ?? '';
  ok(
    firstInstallLine.includes('xz-utils'),
    'the missing package is installed',
  );
  ok(
    !firstInstallLine.includes('build-essential'),
    'an installed package is not installed again',
  );
}

// An image that brings the kernel's headers and no build tools still gets the build tools.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'image-headers-and-no-packages',
    dpkgHeadersInstalled: true,
  };
  const trees = makeTrees(scenario,);
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestInstallLines(installOptions(trees, scenario,),),
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  const installLines = readText(trees.calls,)
    .split('\n',)
    .filter(function installs(line: string,): boolean {
      return line.startsWith('apt-get ',) && line.includes('--yes install');
    },);
  strictEqual(
    installLines.length,
    1,
    installLines.join('\n',),
  );
  const onlyInstallLine = installLines.at(0,) ?? '';
  ok(
    onlyInstallLine.includes('build-essential'),
    'the missing build tools are installed',
  );
  ok(
    !onlyInstallLine.includes('linux-headers-'),
    'the headers the image brings are not installed again',
  );
}

// Without a marker and with missing packages, the package list is installed as before.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'no-marker-packages-installed',
  };
  const trees = makeTrees(scenario,);
  const result = await runShell(
    trees,
    scenario,
    ubuntuGuestInstallLines(installOptions(trees, scenario,),),
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  const installLines = readText(trees.calls,)
    .split('\n',)
    .filter(function installs(line: string,): boolean {
      return line.startsWith('apt-get ',) && line.includes('--yes install');
    },);
  ok(
    installLines.some(function names(line: string,): boolean {
    return line.includes('build-essential') && line.includes('xz-utils');
  },),
    'without a marker the missing packages are installed',
  );
  ok(
    result.out.includes('installed: packages='),
    'the log names the packages it installed',
  );
}

// Matching image Rust and nextest releases: link the shared toolchain and install nothing.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'rust-image-marker',
  };
  const trees = makeTrees(scenario,);
  writeDevToolsManifest(
    trees,
    { rust: RUST_TOOLCHAIN, 'cargo-nextest': NEXTEST_VERSION, },
  );
  const toolchainBin = writeDevToolsImageFiles(trees,);
  const result = await runShell(
    trees,
    scenario,
    [guestRustInstallScript({
      retries: 2,
      downloadTimeoutSeconds: 300,
      devToolsRoot: trees.devToolsRoot,
      rootDirectory: trees.root,
    },)],
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  const calls = readText(trees.calls,);
  ok(
    !calls.includes('curl '),
    'no installer download runs',
  );
  ok(
    !calls.includes('tar '),
    'no archive extraction runs',
  );
  strictEqual(
    readlinkSync(join(trees.root, '.cargo', 'bin', 'cargo',)),
    join(toolchainBin, 'cargo',),
  );
  strictEqual(
    readlinkSync(join(trees.root, '.cargo', 'bin', 'cargo-nextest',)),
    join(trees.devToolsRoot, 'cargo-nextest', 'cargo-nextest',),
  );
  strictEqual(
    readlinkSync(join(trees.root, '.cargo', 'bin', 'rustup',)),
    join(trees.devToolsRoot, 'rustup-cargo', 'bin', 'rustup',),
  );
  ok(
    !existsSync(join(trees.root, '.rustup',)),
    'no account Rust home is needed for the shared toolchain',
  );
  ok(
    result.out.includes(`used from image: rust cargo-nextest`),
    'the log names the image toolchain and nextest',
  );
  ok(
    result.out.includes('installed: none'),
    'the log names nothing installed',
  );
}

// A marker naming another Rust release must install the wanted toolchain.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'rust-image-marker-other-release',
    acceptAnyChecksum: true,
  };
  const trees = makeTrees(scenario,);
  writeDevToolsManifest(
    trees,
    { rust: '9.9.9', 'cargo-nextest': '0.0.0', },
  );
  writeDevToolsImageFiles(trees,);
  const result = await runShell(
    trees,
    scenario,
    [guestRustInstallScript({
      retries: 2,
      downloadTimeoutSeconds: 300,
      devToolsRoot: trees.devToolsRoot,
      rootDirectory: trees.root,
    },)],
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  const calls = readText(trees.calls,);
  ok(
    calls.includes('/root/rustup-init'),
    'another Rust release installs rustup',
  );
  ok(
    calls.includes('cargo-nextest-0.9.152'),
    'another nextest release downloads its archive',
  );
  ok(
    !lstatSync(join(trees.root, '.cargo', 'bin', 'cargo',)).isSymbolicLink(),
    'the installed cargo is the job\'s own file',
  );
  ok(
    result.out.includes('installed: rust cargo-nextest'),
    'the log names what it installed',
  );
}

// Without a marker the Rust tools install as before.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'rust-no-marker',
    acceptAnyChecksum: true,
  };
  const trees = makeTrees(scenario,);
  const result = await runShell(
    trees,
    scenario,
    [guestRustInstallScript({
      retries: 2,
      downloadTimeoutSeconds: 300,
      devToolsRoot: trees.devToolsRoot,
      rootDirectory: trees.root,
    },)],
  );
  strictEqual(
    result.status,
    0,
    result.err,
  );
  ok(
    readText(trees.calls,).includes('/root/rustup-init'),
    'without a marker rustup installs',
  );
  ok(
    result.out.includes('installed: rust cargo-nextest'),
    'without a marker both tools are recorded installed',
  );
}

// Root and the ubuntu account both build with the shared image toolchain and own Cargo folders.
{
  const scenario: Scenario = {
    ...BASE_SCENARIO,
    name: 'rust-image-both-accounts',
  };
  const trees = makeTrees(scenario,);
  writeDevToolsManifest(
    trees,
    { rust: RUST_TOOLCHAIN, 'cargo-nextest': NEXTEST_VERSION, },
  );
  const toolchainBin = writeDevToolsImageFiles(trees,);
  for (const accountHome of [
    trees.root,
    join(trees.work, 'home', 'ubuntu',),
  ]) {
    const result = await runShell(
      trees,
      scenario,
      [
      ...guestRustAccountEnvironmentLines({ accountHome, devToolsRoot: trees.devToolsRoot, },),
      `printf 'rustup_home=%s\\n' "$account_rustup_home"`,
      `CARGO_HOME=${accountHome}/.cargo RUSTUP_HOME=$account_rustup_home ${accountHome}/.cargo/bin/cargo build`,
      `CARGO_HOME=${accountHome}/.cargo RUSTUP_HOME=$account_rustup_home ${accountHome}/.cargo/bin/cargo nextest --version`,
    ],
    );
    strictEqual(
      result.status,
      0,
      result.err,
    );
    ok(
      result.out.includes(`rustup_home=${trees.devToolsRoot}/rustup`),
      `the shared toolchain is used for ${accountHome}`,
    );
    strictEqual(
      readlinkSync(join(accountHome, '.cargo', 'bin', 'cargo',)),
      join(toolchainBin, 'cargo',),
    );
    ok(
      existsSync(join(accountHome, '.cargo', 'build-touch',)),
      `cargo wrote only ${accountHome}'s Cargo folder`,
    );
    ok(
      !existsSync(join(trees.devToolsRoot, 'build-touch',)),
      'the image folder is not written',
    );
  }
}


// The zed profile comes from the apparmor.d project at a pinned release with its checksum, filled with the guest's paths.
{
  const rules = fillZedLocalRules({
    rules: zedLocalRulesTemplate(),
    checkoutPath: '/home/zfs-step-10-fixture/monochromatic-git-checkout',
    accountHome: '/root',
  },);
  ok(
    !rules.includes('__CHECKOUT_PATH__'),
    'the checkout placeholder is filled',
  );
  ok(
    !rules.includes('__ACCOUNT_HOME__'),
    'the account placeholder is filled',
  );
  ok(
    rules.includes('/home/zfs-step-10-fixture/monochromatic-git-checkout/.claude/worktrees/'),
    'the checkout path is the guest one',
  );
  ok(
    rules.includes('/root/.cache/monochromatic-git-policy-cli-staging-'),
    'the account home is the guest one',
  );
  ok(
    rules.includes('@{run}/git-worktree-clone-mount-sweeps/origin-snapshots/{,**} rwlk,'),
    'origin snapshots folder is allowed',
  );
  ok(
    rules.includes('@{run}/git-worktree-origin-snapshot-mount-results/{,**} rwlk,'),
    'origin snapshot results folder is allowed',
  );
  ok(
    rules.includes('mount -> @{run}/git-worktree-clone-mount-sweeps/origin-snapshots/**,'),
    'origin snapshot mounts are allowed',
  );
  ok(
    rules.includes('umount @{run}/git-worktree-clone-mount-sweeps/origin-snapshots/**,'),
    'origin snapshot unmounts are allowed',
  );
  const lines = installZedProfileLines(rules,);
  const joined = lines.join('\n',);
  ok(
    joined.includes(ZED_PROFILE_URL),
    'the profile is fetched from the pinned apparmor.d release',
  );
  ok(
    joined.includes(ZED_PROFILE_SHA256),
    'the profile checksum is beside its address',
  );
  ok(
    joined.includes(ZED_DISKS_READ_URL),
    'the abstraction the profile includes is fetched too',
  );
  ok(
    joined.includes(ZED_DISKS_READ_SHA256),
    'the abstraction checksum is checked',
  );
  ok(
    joined.includes('apparmor_parser --replace --skip-cache /etc/apparmor.d/zed'),
    'the profile is loaded',
  );
  ok(
    joined.includes('dmesg --clear'),
    'the kernel log is cleared at the suite start',
  );
  const check = refuseZedDenialsLines()
    .join('\n',);
  ok(
    check.includes('apparmor="DENIED".*profile="zed"'),
    'the check reads only zed refusals',
  );
  ok(
    check.includes('AppArmor refused'),
    'a refusal is printed in words',
  );
  ok(
    !check.includes('--since'),
    'the check does not read from a fixed date',
  );
  const minus = applyZedControl(
    rules,
    ZED_CONTROL_WITHOUT_ORIGIN_SNAPSHOT_RULES,
  );
  ok(
    !minus.includes('git-worktree-clone-mount-sweeps/origin-snapshots/{,**} rwlk,'),
    'the control takes the origin snapshots folder line out',
  );
  ok(
    !minus.includes('git-worktree-origin-snapshot-mount-results/{,**} rwlk,'),
    'the control takes the results folder line out',
  );
  ok(
    minus.includes('mount -> @{run}/git-worktree-clone-mount-sweeps/origin-snapshots/**,'),
    'the control keeps the mount line',
  );
  strictEqual(
    rules.trim(),
    applyZedControl(rules, 'other',).trim(),
    'no control leaves the rules unchanged',
  );
}

//endregion The claims

console.log(`the Ubuntu guest preparation holds its stand-in claims; the work folder is ${folders.folder}`,);
