import {
  ok,
  strictEqual,
} from 'node:assert/strict';

import { join, } from 'node:path';

import { runShell, } from './fixture.prepare-the-ubuntu-guest-check-stand-ins.ts';

import {
  BASE_SCENARIO,
  type Scenario,
  installOptions,
  makeTrees,
  readText,
} from './fixture.prepare-the-ubuntu-guest-check-trees.ts';

import { writeDevToolsManifest, } from './fixture.prepare-the-ubuntu-guest-dev-tools-check-trees.ts';

import {
  UBUNTU_GUEST_PACKAGES,
  ubuntuGuestInstallLines,
} from './prepare-the-ubuntu-guest-install.ts';

/**
 Checks that the package list names its tools and that installs follow dpkg state.

 @example
 ```ts
 await holdsPackageClaims();
 ```
 */
export async function holdsPackageClaims(): Promise<void> {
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

  // The image's packages: dpkg reports every package installed, so no apt-get install runs.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'image-packages-installed',
      dpkgInstalled: true,
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    await writeDevToolsManifest({
      trees,
      releases: { node: '26.15.1', },
    });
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
    /**
     Calls the stand-in programs logged for this case.
     */
    const calls = await readText(trees.calls,);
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
      result.out
        .includes('zfs prepare: dev tools: found node=26.15.1'),
      'the log names the marker it found',
    );
    ok(
      result.out
        .includes('used from image: packages'),
      'the log names the packages used from the image',
    );
    ok(
      result.out
        .includes('installed: none'),
      'the log names nothing installed',
    );
  }

  // One missing package is the only one apt-get installs.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'image-packages-one-missing',
      dpkgInstalled: true,
      dpkgMissing: ['xz-utils',],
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
    /**
     Install lines the stand-ins logged for this case.
     */
    const installLines = (await readText(trees.calls,))
      .split('\n',)
      .filter(function installs(line: string,): boolean {
        return line.startsWith('apt-get ',) && line.includes('--yes install');
      },);
    strictEqual(
      installLines.length,
      1,
      installLines.join('\n',),
    );
    /**
     The first install line the stand-ins logged for this case.
     */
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
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'image-headers-and-no-packages',
      dpkgHeadersInstalled: true,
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
    /**
     Install lines the stand-ins logged for this case.
     */
    const installLines = (await readText(trees.calls,))
      .split('\n',)
      .filter(function installs(line: string,): boolean {
        return line.startsWith('apt-get ',) && line.includes('--yes install');
      },);
    strictEqual(
      installLines.length,
      1,
      installLines.join('\n',),
    );
    /**
     The one install line the stand-ins logged for this case.
     */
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
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'no-marker-packages-installed',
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
    /**
     Install lines the stand-ins logged for this case.
     */
    const installLines = (await readText(trees.calls,))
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
      result.out
        .includes('installed: packages='),
      'the log names the packages it installed',
    );
  }
}
