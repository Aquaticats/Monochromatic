import {
  ok,
  strictEqual,
} from 'node:assert/strict';

import {
  chmod,
  mkdir,
  stat,
  writeFile,
} from 'node:fs/promises';

import { join, } from 'node:path';

import { ubuntuGuestZfsDeviceLines, } from './expose-the-zfs-device-to-the-delegated-account.ts';

import { runShell, } from './fixture.prepare-the-ubuntu-guest-check-stand-ins.ts';

import {
  BASE_SCENARIO,
  type Scenario,
  installOptions,
  makeTrees,
  readText,
} from './fixture.prepare-the-ubuntu-guest-check-trees.ts';

import { pathExists, } from './fixture.the-check-fixture-removes-its-folders.ts';

import { ubuntuGuestInstallLines, } from './prepare-the-ubuntu-guest-install.ts';

/**
 Hex digits in one SHA-256 digest.
 */
const SHA256_HEX_DIGITS = 64;

/**
 Mode of the stand-in device file the missing-device case writes.
 */
const DEVICE_FILE_MODE = 0o600;

/**
 Mask that keeps the permission bits of the stand-in device's mode.
 */
const DEVICE_PERMISSION_MASK = 0o777;

/**
 Mode the OpenZFS udev rule gives `/dev/zfs`.
 */
const ZFS_DEVICE_MODE = 0o666;

/**
 Checks the install phase and ZFS device lines against every state the guest tree can be in.

 @example
 ```ts
 await holdsInstallPhaseClaims();
 ```
 */
export async function holdsInstallPhaseClaims(): Promise<void> {
  // Ubuntu headers install: the guest's archive carries the package and the kernel exposes BTF.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'ubuntu-headers',
      headersAvailable: true,
      btfFile: true,
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestInstallLines(installOptions({
        trees,
        scenario,
      }),),
    });
    strictEqual(
      result.status,
      0,
      result.err,
    );
    strictEqual(
      (await readText(join(
        trees.root,
        'zfs-kernel-headers-source',
      )))
        .trim(),
      'ubuntu',
    );
    strictEqual(
      (await readText(join(
        trees.root,
        'zfs-kernel-btf-mode',
      )))
        .trim(),
      'real',
    );
    ok(
      (await readText(trees.calls,))
        .includes('apt-get'),
      'apt-get was called',
    );
    ok(
      (await readText(trees.calls,))
        .includes('linux-headers-6.18.64'),
      'the Ubuntu headers package was asked for',
    );
    ok(
      await pathExists(join(trees.fixtureRoot,)),
      'the fixture root was made',
    );
    ok(
      await pathExists(join(
        trees.openZfsSource,
        'configure',
      )),
      'the OpenZFS tree was extracted',
    );
  }

  // Beam's image: no Ubuntu headers package and no kernel BTF.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'beam-fallback',
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestInstallLines(installOptions({
        trees,
        scenario,
      }),),
    });
    strictEqual(
      result.status,
      0,
      result.err,
    );
    strictEqual(
      (await readText(join(
        trees.root,
        'zfs-kernel-headers-source',
      )))
        .trim(),
      'kernel.org',
    );
    strictEqual(
      (await readText(join(
        trees.root,
        'zfs-kernel-btf-mode',
      )))
        .trim(),
      'synthetic',
    );
    ok(
      !(await readText(trees.calls,))
        .split('\n',)
        .some(function asksForHeaders(line: string,): boolean {
          return line.startsWith('apt-get ',) && line.includes('linux-headers-',);
        },),
      'no Ubuntu headers package was asked for',
    );
    ok(
      (await readText(trees.calls,))
        .includes('apt-cache show'),
      'apt-cache was asked whether the headers package exists',
    );
  }

  // A repeat preparation keeps the synthetic mode even though /sys/kernel/btf/vmlinux now exists.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'repeat-synthetic',
      btfModeAlreadySynthetic: true,
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    await writeFile(
      join(
        trees.sys,
        'kernel',
        'btf',
        'vmlinux',
      ),
      'SYNTHETIC-BASE',
      {}
    );
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestInstallLines(installOptions({
        trees,
        scenario,
      }),),
    });
    strictEqual(
      result.status,
      0,
      result.err,
    );
    strictEqual(
      (await readText(join(
        trees.root,
        'zfs-kernel-btf-mode',
      )))
        .trim(),
      'synthetic',
    );
  }

  // A wrong OpenZFS digest stops before extraction.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'openzfs-digest',
      openZfsDigest: '0'.repeat(SHA256_HEX_DIGITS,),
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestInstallLines(installOptions({
        trees,
        scenario,
      }),),
    });
    ok(
      result.status !== 0,
      'a wrong OpenZFS digest must stop the install phase',
    );
    ok(
      !(await readText(trees.calls,))
        .includes('tar '),
      'nothing was extracted after the failed digest check',
    );
    ok(
      !await pathExists(trees.openZfsSource,),
      'no OpenZFS source tree exists',
    );
  }
  // The ZFS device the module loaded gets the udev rule's mode, and a missing device refuses.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'zfs-device-mode',
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    /**
     The guest path where this case asks the ZFS device to appear.
     */
    const device = join(
      trees.work,
      'dev',
      'zfs',
    );
    await mkdir(
      join(
        trees.work,
        'dev',
      ),
      { recursive: true, },
    );
    await writeFile(
      device,
      '',
      { mode: DEVICE_FILE_MODE, },
    );
    await chmod(
      device,
      DEVICE_FILE_MODE,
    );
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestZfsDeviceLines({ devicePath: device, },),
    });
    strictEqual(
      result.status,
      0,
      result.err,
    );
    strictEqual(
      (await stat(device,))
        .mode
        & DEVICE_PERMISSION_MASK,
      ZFS_DEVICE_MODE,
    );
  }
  // The device the module loaded refuses the preparation when it is missing.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'zfs-device-missing',
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestZfsDeviceLines({ devicePath: join(
        trees.work,
        'dev',
        'zfs',
      ), },),
    });
    ok(
      result.status !== 0,
      'a missing ZFS device must stop the preparation',
    );
    ok(
      result.err
        .includes('is not there after loading the module'),
      'the refusal says the device is missing',
    );
  }

}
