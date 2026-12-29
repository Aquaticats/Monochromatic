/**
 The journey a stand-in check of the Ubuntu guest preparation's trees and options walks.

 The paths, stand-in tarball bytes, digests and trees live here so the check's stand-in programs and its cases read
 one fixture, never a second copy of a path.
 */

import {
  chmodSync,
  mkdirSync,
  readFileSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { createHash, } from 'node:crypto';
import { spawnSync, } from 'node:child_process';
import { join, } from 'node:path';

import type {
  UbuntuGuestBuildOptions,
} from './prepare-the-ubuntu-guest-build.ts';
import {
  UBUNTU_GUEST_PACKAGES,
  type UbuntuGuestInstallOptions,
} from './prepare-the-ubuntu-guest-install.ts';
import {
  type TheHomeACheckWritesUnder,
  useTheHomeACheckWritesUnder,
} from './fixture.the-home-a-check-writes-under.ts';

/**
 The kernel release the stand-in `uname` answers with, which is Beam's image release.
 */
export const KERNEL_RELEASE = '6.18.64';

/**
 The bytes the stand-in `curl` writes for a kernel tarball.
 */
export const KERNEL_TARBALL_BYTES = 'kernel-tarball-bytes-for-the-check';

/**
 The bytes the stand-in `curl` writes for an OpenZFS tarball.
 */
export const OPENZFS_TARBALL_BYTES = 'openzfs-tarball-bytes-for-the-check';

/**
 The sha256 of the stand-in kernel tarball's bytes.
 */
export const KERNEL_TARBALL_SHA256: string = createHash('sha256',)
  .update(KERNEL_TARBALL_BYTES,)
  .digest('hex',);

/**
 The sha256 of the stand-in OpenZFS tarball's bytes.
 */
export const OPENZFS_TARBALL_SHA256: string = createHash('sha256',)
  .update(OPENZFS_TARBALL_BYTES,)
  .digest('hex',);

/**
 The check's own home and folders.
 */
export const folders: TheHomeACheckWritesUnder = await useTheHomeACheckWritesUnder({ name: 'prepare-the-ubuntu-guest', },);

/**
 What one scenario hands its two preparation phases and its stand-in programs.
 */
export type Scenario = {
  readonly name: string;
  readonly headersAvailable: boolean;
  readonly writesKernelTarball: boolean;
  readonly kernelDigestLine: boolean;
  readonly btfFile: boolean;
  readonly btfModeAlreadySynthetic: boolean;
  readonly readOnlyModules: boolean;
  readonly openZfsDigest: string;
  readonly kernelConfigExtra?: string;
  readonly dpkgInstalled?: boolean;
  readonly dpkgMissing?: readonly string[];
  readonly dpkgHeadersInstalled?: boolean;
  readonly acceptAnyChecksum?: boolean;
};

/**
 The paths one scenario's trees and stand-ins live under.
 */
export type ScenarioTrees = {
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
  readonly devToolsRoot: string;
};

/**
 Remove a previous run's folder, making its read-only directories writable first.

 @param path - the folder to remove
 */
function clearFolder(path: string,): void {
  spawnSync(
    'chmod',
    ['--recursive', 'u+rwX', path,],
  );
  rmSync(
    path,
    { recursive: true, force: true, },
  );
}

/**
 Write one scenario's trees and the two fake source trees its stand-in `tar` unpacks.

 @param scenario - what the trees hold

 @returns the paths the phase lines and the stand-in programs read
 */
export function makeTrees(scenario: Scenario,): ScenarioTrees {
  const work = join(
    folders.folder,
    scenario.name,
  );
  clearFolder(work,);
  const root = join(
    work,
    'root',
  );
  const sys = join(
    work,
    'sys',
  );
  const proc = join(
    work,
    'proc',
  );
  const boot = join(
    work,
    'boot',
  );
  const modules = join(
    work,
    'lib',
    'modules',
  );
  const sourceDirectory = join(
    work,
    'usr',
    'src',
    'linux-zfs-headers',
  );
  const openZfsSource = join(
    root,
    'zfs-2.4.4',
  );
  const openZfsPrefix = join(
    work,
    'opt',
    'openzfs-2.4.4',
  );
  const devToolsRoot = join(
    work,
    'opt',
    'mvm-dev-tools',
  );
  const fixtureRoot = join(
    work,
    'fixture',
  );
  const calls = join(
    work,
    'calls.log',
  );
  const kernelTemplate = join(
    work,
    'kernel-tree-template',
  );
  const openZfsTemplate = join(
    work,
    'openzfs-tree-template',
  );
  for (const directory of [
    root,
    sys,
    proc,
    boot,
    modules,
    join(work, 'usr', 'src',),
    openZfsPrefix,
    devToolsRoot,
    kernelTemplate,
    openZfsTemplate,
  ])
    mkdirSync(
      directory,
      { recursive: true, },
    );
  mkdirSync(
    join(modules, KERNEL_RELEASE,),
    { recursive: true, },
  );
  writeFileSync(
    calls,
    '',
  );
  writeFileSync(
    join(
      proc,
      'config.gz',
    ),
    [
      'CONFIG_MODULES=y',
      'CONFIG_DEBUG_INFO_NONE=y',
      '# CONFIG_MODVERSIONS is not set',
      '# CONFIG_MODULE_SIG_FORCE is not set',
      ...(scenario.kernelConfigExtra === undefined ? [] : [scenario.kernelConfigExtra,]),
      '',
    ].join('\n',),
  );
  writeFileSync(
    join(modules, KERNEL_RELEASE, 'modules.alias',),
    'alias metadata\n',
  );
  mkdirSync(
    join(sys, 'kernel', 'btf',),
    { recursive: true, },
  );
  if (scenario.btfFile)
    writeFileSync(
      join(sys, 'kernel', 'btf', 'vmlinux',),
      'REAL-VMLINUX-BTF',
      { encoding: 'utf8', flag: 'w', },
    );
  if (scenario.btfModeAlreadySynthetic)
    writeFileSync(
      join(root, 'zfs-kernel-btf-mode',),
      'synthetic\n',
    );
  if (scenario.headersAvailable)
    mkdirSync(
      join(modules, KERNEL_RELEASE, 'build',),
      { recursive: true, },
    );
  if (scenario.readOnlyModules)
    chmodSync(
      join(modules, KERNEL_RELEASE,),
      0o555,
    );

  mkdirSync(
    join(kernelTemplate, 'scripts',),
    { recursive: true, },
  );
  mkdirSync(
    join(kernelTemplate, 'fs',),
    { recursive: true, },
  );
  mkdirSync(
    join(kernelTemplate, 'block',),
    { recursive: true, },
  );
  mkdirSync(
    join(kernelTemplate, 'include', 'generated',),
    { recursive: true, },
  );
  writeFileSync(
    join(kernelTemplate, 'block', 'bdev.c',),
    'int lookup_bdev(void) { return 0; }\n',
  );
  writeFileSync(
    join(kernelTemplate, 'include', 'generated', 'autoconf.h',),
    '',
  );
  writeFileSync(
    join(
      kernelTemplate,
      'scripts',
      'config',
    ),
    `#!/bin/sh\nprintf 'scripts/config %s\\n' "$*" >> '${calls}'\n`,
    { mode: 0o755, },
  );
  writeFileSync(
    join(
      openZfsTemplate,
      'configure',
    ),
    `#!/bin/sh\nprintf 'configure %s\\n' "$*" >> '${calls}'\n`,
    { mode: 0o755, },
  );
  return {
    work,
    root,
    sys,
    proc,
    boot,
    modules,
    sourceDirectory,
    openZfsSource,
    openZfsPrefix,
    fixtureRoot,
    calls,
    kernelTemplate,
    openZfsTemplate,
    devToolsRoot,
  };
}

/**
 The install phase's options for one scenario.

 @param trees - the scenario's trees

 @param scenario - the scenario's settings

 @returns the options the install phase takes
 */
export function installOptions(
  trees: ScenarioTrees,
  scenario: Scenario,
): UbuntuGuestInstallOptions {
  return {
    packages: UBUNTU_GUEST_PACKAGES,
    openZfsTarballUrl: 'https://example.invalid/zfs-2.4.4.tar.gz',
    openZfsTarballSha256: scenario.openZfsDigest,
    openZfsTarballPath: join(
      trees.root,
      'zfs-2.4.4.tar.gz',
    ),
    expectedKernelRelease: KERNEL_RELEASE,
    fixtureRoot: trees.fixtureRoot,
    prepareLog: join(
      trees.root,
      'zfs-prepare.log',
    ),
    rootDirectory: trees.root,
    modulesDirectory: trees.modules,
    sysDirectory: trees.sys,
    downloadRetries: 2,
    downloadTimeoutSeconds: 300,
    devToolsRoot: trees.devToolsRoot,
  };
}

/**
 The build phase's options for one scenario.

 @param trees - the scenario's trees

 @returns the options the build phase takes
 */
export function buildOptions(trees: ScenarioTrees,): UbuntuGuestBuildOptions {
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
    buildLog: join(
      trees.root,
      'zfs-build.log',
    ),
  };
}

/**
 The BTF phase's options for one scenario.

 @param trees - the scenario's trees

 @returns the options the BTF phase takes
 */
export function btfOptions(trees: ScenarioTrees,): {
  readonly rootDirectory: string;
  readonly sysDirectory: string;
  readonly modulesDirectory: string;
  readonly buildLog: string;
} {
  return {
    rootDirectory: trees.root,
    sysDirectory: trees.sys,
    modulesDirectory: trees.modules,
    buildLog: join(
      trees.root,
      'zfs-build.log',
    ),
  };
}

/**
 Read one file's text.

 @param path - the file to read

 @returns its text
 */
export function readText(path: string,): string {
  return readFileSync(
    path,
    'utf8',
  );
}
