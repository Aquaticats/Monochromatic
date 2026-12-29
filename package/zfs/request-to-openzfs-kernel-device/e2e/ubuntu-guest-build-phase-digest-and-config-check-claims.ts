import {
  ok,
  strictEqual,
} from 'node:assert/strict';

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';

import { join, } from 'node:path';

import { runShell, } from './fixture.prepare-the-ubuntu-guest-check-stand-ins.ts';

import {
  BASE_SCENARIO,
  KERNEL_RELEASE,
  type Scenario,
  btfOptions,
  buildOptions,
  makeTrees,
  readText,
} from './fixture.prepare-the-ubuntu-guest-check-trees.ts';

import {
  ubuntuGuestBtfLines,
  ubuntuGuestBuildLines,
} from './prepare-the-ubuntu-guest-build.ts';

/**
 Checks the Ubuntu headers build, the digest refusals and the module-version configuration refusal.

 @example
 ```ts
 await holdsDigestAndConfigClaims();
 ```
 */
export async function holdsDigestAndConfigClaims(): Promise<void> {
  // Ubuntu headers with kernel BTF: the module is built with the kernel's BTF copy and no synthetic files.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'ubuntu-real-btf',
      headersAvailable: true,
      btfFile: true,
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    await writeFile(
      join(
        trees.root,
        'zfs-kernel-headers-source',
      ),
      'ubuntu\n',
    );
    await writeFile(
      join(
        trees.root,
        'zfs-kernel-btf-mode',
      ),
      'real\n',
    );
    await mkdir(
      trees.openZfsSource,
      { recursive: true, },
    );
    await writeFile(
      join(
        trees.openZfsSource,
        'configure',
      ),
      `#!/bin/sh\nprintf 'configure %s\\n' "$*" >> '${trees.calls}'\n`,
      { mode: 0o755, },
    );
    /**
     Build and BTF shell lines this case runs.
     */
    const build = [
      ...ubuntuGuestBuildLines(buildOptions(trees,),),
      ...ubuntuGuestBtfLines(btfOptions(trees,),),
    ];
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: build,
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
      await readText(join(
        trees.modules,
        KERNEL_RELEASE,
        'build',
        'vmlinux',
      )),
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
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'missing-digest-line',
      kernelDigestLine: false,
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    await writeFile(
      join(
        trees.root,
        'zfs-kernel-headers-source',
      ),
      'kernel.org\n',
    );
    await writeFile(
      join(
        trees.root,
        'zfs-kernel-btf-mode',
      ),
      'synthetic\n',
    );
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestBuildLines(buildOptions(trees,),),
    });
    ok(
      result.status !== 0,
      'a digest list without the release must stop the build phase',
    );
    ok(
      result.err
        .includes(`names no linux-${KERNEL_RELEASE}.tar.xz`),
      'the refusal names the missing digest line',
    );
    ok(
      !(await readText(trees.calls,))
        .includes('tar '),
      'nothing was extracted without a digest line for the release',
    );
  }

  // A kernel tarball whose bytes do not match the release's digest stops before extraction.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'kernel-digest-mismatch',
      writesKernelTarball: false,
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    await writeFile(
      join(
        trees.root,
        'zfs-kernel-headers-source',
      ),
      'kernel.org\n',
    );
    await writeFile(
      join(
        trees.root,
        'zfs-kernel-btf-mode',
      ),
      'synthetic\n',
    );
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestBuildLines(buildOptions(trees,),),
    });
    ok(
      result.status !== 0,
      'a kernel tarball with another digest must stop the build phase',
    );
    ok(
      !(await readText(trees.calls,))
        .includes('tar '),
      'nothing was extracted after the failed kernel digest check',
    );
  }

  // A kernel built with CONFIG_MODVERSIONS stops before any config edit or build.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'modversions',
      kernelConfigExtra: 'CONFIG_MODVERSIONS=y',
    };
    /**
     Trees this case writes and reads back.
     */
    const trees = await makeTrees(scenario,);
    await writeFile(
      join(
        trees.root,
        'zfs-kernel-headers-source',
      ),
      'kernel.org\n',
    );
    await writeFile(
      join(
        trees.root,
        'zfs-kernel-btf-mode',
      ),
      'synthetic\n',
    );
    /**
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestBuildLines(buildOptions(trees,),),
    });
    ok(
      result.status !== 0,
      'CONFIG_MODVERSIONS=y must stop the build phase',
    );
    ok(
      result.err
        .includes('CONFIG_MODVERSIONS=y'),
      'the refusal names CONFIG_MODVERSIONS=y',
    );
    ok(
      !(await readText(trees.calls,))
        .includes('scripts/config'),
      'no config edit ran for that kernel',
    );
  }
}
