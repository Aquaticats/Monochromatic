import {
  deepStrictEqual,
  ok,
  strictEqual,
} from 'node:assert/strict';

import {
  mkdir,
  readFile,
  readlink,
  stat,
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
  EMPTY_BTF_BYTES,
  ubuntuGuestBtfLines,
  ubuntuGuestBuildLines,
} from './prepare-the-ubuntu-guest-build.ts';

/**
 Checks the kernel.org source build path against a writable and a read-only module tree.

 @example
 ```ts
 await holdsKernelOrgBuildClaims();
 ```
 */
export async function holdsKernelOrgBuildClaims(): Promise<void> {
  // The kernel.org path: source tree, shims, read-only module directory, module build and synthetic BTF.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'kernel-org-synthetic',
      readOnlyModules: true,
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
      await readlink(join(
        trees.modules,
        KERNEL_RELEASE,
        'build',
      )),
      trees.sourceDirectory,
    );
    strictEqual(
      await readlink(join(
        trees.sourceDirectory,
        'fs',
        'block_dev.c',
      )),
      '../block/bdev.c',
    );
    strictEqual(
      (await stat(join(
        trees.sourceDirectory,
        'Module.symvers',
      )))
        .size,
      0,
    );
    strictEqual(
      await readText(join(
        trees.modules,
        KERNEL_RELEASE,
        'modules.alias',
      )),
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
      [...await readFile(join(
        trees.sys,
        'kernel',
        'btf',
        'vmlinux',
      )),],
      EMPTY_BTF_BYTES,
    );
    strictEqual(
      (await readText(join(
        trees.sys,
        'kernel',
        'btf',
        'zfs',
      )))
        .trim(),
      'FAKE-ZFS-BTF',
    );
  }

  // A writable module directory is not covered by a tmpfs, and its metadata stays.
  {
    /**
     Scenario that fixes what this case's trees and stand-ins answer.
     */
    const scenario: Scenario = {
      ...BASE_SCENARIO,
      name: 'kernel-org-writable',
      readOnlyModules: false,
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
     Answer the phase shell gave this case.
     */
    const result = await runShell({
      trees,
      scenario,
      body: ubuntuGuestBuildLines(buildOptions(trees,),),
    });
    strictEqual(
      result.status,
      0,
      result.err,
    );
    ok(
      !(await readText(trees.calls,))
        .includes(`mount --types tmpfs tmpfs ${trees.modules}/${KERNEL_RELEASE}`),
      'a writable module directory is not mounted over',
    );
    strictEqual(
      await readText(join(
        trees.modules,
        KERNEL_RELEASE,
        'modules.alias',
      )),
      'alias metadata\n',
    );
    strictEqual(
      await readlink(join(
        trees.modules,
        KERNEL_RELEASE,
        'build',
      )),
      trees.sourceDirectory,
    );
  }
}
