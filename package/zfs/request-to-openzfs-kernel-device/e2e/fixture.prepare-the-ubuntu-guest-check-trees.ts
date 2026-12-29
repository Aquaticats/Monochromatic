/**
 The journey a stand-in check of the Ubuntu guest preparation's trees and options walks.

 The paths, stand-in tarball bytes, digests and trees live here so the check's stand-in programs and its cases read
 one fixture, never a second copy of a path.
 */

import {
  chmod,
  mkdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { createHash, } from 'node:crypto';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { join, } from 'node:path';

import type {
  UbuntuGuestBuildOptions,
  UbuntuGuestInstallOptions,
} from './fixture.prepare-the-ubuntu-guest-options.ts';
import {
  type TheHomeACheckWritesUnder,
  useTheHomeACheckWritesUnder,
} from './fixture.the-home-a-check-writes-under.ts';

// This module's name matches the test-import rule's fixture glob, and its source modules are the guest recipe itself,
// not a package artifact a test should reach: this crate ships only Rust, and has no JavaScript build to import.
// The rule's documented out-of-scope form is the dynamic import (doc/planning/oxlint-test-import-eventual-artifact.md).
/**
 The packages the guest install step installs, from the recipe module the check exercises.
 */
const { UBUNTU_GUEST_PACKAGES, }: { readonly UBUNTU_GUEST_PACKAGES: readonly string[] } = await import('./prepare-the-ubuntu-guest-install.ts');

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
 The scenario every case starts from before it changes the state it tests.
 */
export const BASE_SCENARIO: Scenario = {
  name: 'base',
  headersAvailable: false,
  writesKernelTarball: true,
  kernelDigestLine: true,
  btfFile: false,
  btfModeAlreadySynthetic: false,
  readOnlyModules: false,
  openZfsDigest: OPENZFS_TARBALL_SHA256,
};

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

 @example
 ```ts
 await clearFolder('/a/check/folder');
 ```
 */
async function clearFolder(path: string,): Promise<void> {
  /**
   The chmod child that restores write permission across the old tree.
   */
  const child = spawn(
    'chmod',
    [
      '--recursive',
      'u+rwX',
      path,
    ],
  );
  await once(
    child,
    'close',
  );
  await rm(
    path,
    {
      recursive: true,
      force: true,
    },
  );
}

/**
 Write one scenario's trees and the two fake source trees its stand-in `tar` unpacks.

 @param scenario - what the trees hold

 @returns the paths the phase lines and the stand-in programs read

 @example
 ```ts
 const trees = await makeTrees(scenario);
 ```
 */
export async function makeTrees(scenario: Scenario,): Promise<ScenarioTrees> {
  /**
   The folder this scenario's own trees live in.
   */
  const work = join(
    folders.folder,
    scenario.name,
  );
  await clearFolder(work,);
  /**
   The scenario's guest root directory.
   */
  const root = join(
    work,
    'root',
  );
  /**
   The stand-in sysfs tree read by the phases.
   */
  const sys = join(
    work,
    'sys',
  );
  /**
   The stand-in procfs tree read by the phases.
   */
  const proc = join(
    work,
    'proc',
  );
  /**
   The stand-in boot tree read by the phases.
   */
  const boot = join(
    work,
    'boot',
  );
  /**
   The stand-in kernel modules tree.
   */
  const modules = join(
    work,
    'lib',
    'modules',
  );
  /**
   Where the extracted kernel source tree stands.
   */
  const sourceDirectory = join(
    work,
    'usr',
    'src',
    'linux-zfs-headers',
  );
  /**
   Where the OpenZFS tarball extracts its source tree.
   */
  const openZfsSource = join(
    root,
    'zfs-2.4.4',
  );
  /**
   Where OpenZFS installs its userspace and modules.
   */
  const openZfsPrefix = join(
    work,
    'opt',
    'openzfs-2.4.4',
  );
  /**
   The image's dev-tools folder stood in for by this scenario.
   */
  const devToolsRoot = join(
    work,
    'opt',
    'mvm-dev-tools',
  );
  /**
   The fixture root the install phase creates for later arms.
   */
  const fixtureRoot = join(
    work,
    'fixture',
  );
  /**
   The log the stand-in programs append their calls to.
   */
  const calls = join(
    work,
    'calls.log',
  );
  /**
   The fake kernel source template the stand-in `tar` copies.
   */
  const kernelTemplate = join(
    work,
    'kernel-tree-template',
  );
  /**
   The fake OpenZFS source template the stand-in `tar` copies.
   */
  const openZfsTemplate = join(
    work,
    'openzfs-tree-template',
  );
  await Promise.all([
    root,
    sys,
    proc,
    boot,
    modules,
    join(
      work,
      'usr',
      'src',
    ),
    openZfsPrefix,
    devToolsRoot,
    kernelTemplate,
    openZfsTemplate,
  ]
    .map(async function makeDirectory(directory: string,): Promise<void> {
      await mkdir(
        directory,
        { recursive: true, },
      );
    },),);
  await mkdir(
    join(
      modules,
      KERNEL_RELEASE,
    ),
    { recursive: true, },
  );
  await writeFile(
    calls,
    '',
  );
  await writeFile(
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
  await writeFile(
    join(
      modules,
      KERNEL_RELEASE,
      'modules.alias',
    ),
    'alias metadata\n',
  );
  await mkdir(
    join(
      sys,
      'kernel',
      'btf',
    ),
    { recursive: true, },
  );
  if (scenario.btfFile)
    await writeFile(
      join(
        sys,
        'kernel',
        'btf',
        'vmlinux',
      ),
      'REAL-VMLINUX-BTF',
      {
        encoding: 'utf8',
        flag: 'w',
      },
    );
  if (scenario.btfModeAlreadySynthetic)
    await writeFile(
      join(
        root,
        'zfs-kernel-btf-mode',
      ),
      'synthetic\n',
    );
  if (scenario.headersAvailable)
    await mkdir(
      join(
        modules,
        KERNEL_RELEASE,
        'build',
      ),
      { recursive: true, },
    );
  if (scenario.readOnlyModules)
    await chmod(
      join(
        modules,
        KERNEL_RELEASE,
      ),
      0o555,
    );

  await mkdir(
    join(
      kernelTemplate,
      'scripts',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      kernelTemplate,
      'fs',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      kernelTemplate,
      'block',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      kernelTemplate,
      'include',
      'generated',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      kernelTemplate,
      'block',
      'bdev.c',
    ),
    'int lookup_bdev(void) { return 0; }\n',
  );
  await writeFile(
    join(
      kernelTemplate,
      'include',
      'generated',
      'autoconf.h',
    ),
    '',
  );
  await writeFile(
    join(
      kernelTemplate,
      'scripts',
      'config',
    ),
    `#!/bin/sh\nprintf 'scripts/config %s\\n' "$*" >> '${calls}'\n`,
    { mode: 0o755, },
  );
  await writeFile(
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

 @example
 ```ts
 const options = installOptions({ trees, scenario });
 ```
 */
export function installOptions(
  {
    trees,
    scenario,
  }: {
    readonly trees: ScenarioTrees;
    readonly scenario: Scenario;
  },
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

 @example
 ```ts
 const options = buildOptions(trees);
 ```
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

 @example
 ```ts
 const options = btfOptions(trees);
 ```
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

 @example
 ```ts
 const text = await readText('/a/check/calls.log');
 ```
 */
export async function readText(path: string,): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}
